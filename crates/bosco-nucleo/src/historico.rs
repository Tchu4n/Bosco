//! O Histórico (Plano 5): o que foi cada lote e se ele pode ser desfeito sozinho.

use std::cell::OnceCell;
use std::collections::{BTreeMap, BTreeSet};

use jiff::civil::{Date, DateTime};
use serde::Serialize;

use crate::banco::Erro;
use crate::fila;
use crate::modelo::{
    Agendada, Assunto, AssuntoId, Ate, Bloco, Conteudo, MateriaId, MudancaNaGrade, Plano, Tarefa,
    TipoDia,
};
use crate::motor;
use crate::ontem;
use crate::operacoes::{self, Autor, Operacao};

/// O que um lote fez, com os nomes da época.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub enum Acao {
    CriouPlano,
    CriouAssunto {
        nome: String,
        materia: String,
    },
    ImportouAssuntos {
        quantos: u32,
        materia: String,
    },
    ReordenouFila {
        materia: String,
    },
    EditouAssunto {
        nome: String,
    },
    MudouDeMateria {
        nome: String,
        materia: String,
    },
    ApagouAssunto {
        nome: String,
        materia: String,
    },
    Concluiu {
        nome: String,
    },
    Desmarcou {
        nome: String,
    },
    /// `materia` e `bloco` são os nomes, quando a mudança é de célula; `fase`, o da fase em
    /// "até o fim da fase".
    MudouGrade {
        mudanca: MudancaNaGrade,
        materia: Option<String>,
        bloco: Option<String>,
        fase: Option<String>,
    },
    MudouDia {
        dia: Date,
        tipo: TipoDia,
    },
    RespondeuOntem,
    PrendeuTarefa {
        nome: String,
        dia: Date,
    },
    /// O Desfazer, pelo Histórico, de um lote que não era o último.
    Desfez(Box<Acao>),
    Outra,
}

/// Por que o lote não pode ser desfeito sozinho.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub enum Impedimento {
    AssuntoMudou,
    /// O vizinho de antes saiu do lugar: não se sabe mais para onde o assunto voltaria.
    FilaMudou,
    /// `quantos` dos `de` assuntos criados já têm parte feita.
    ParteFeita {
        quantos: u32,
        de: u32,
    },
    TarefaMudou,
    DiaMudou,
    GradeMudou,
    JaPassou,
    /// Só valia para um bloco de hoje, que já começou com tarefa.
    BlocoComecou,
    JaDesfeita,
    CriouOPlano,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct LinhaDoHistorico {
    /// O número do lote; `u32` porque o specta não exporta `u64` sem perda.
    pub lote: u32,
    pub autor: Autor,
    /// O instante gravado, em UTC (RFC 3339); a tela converte para a hora do computador.
    pub quando: String,
    pub acao: Acao,
    pub impedimento: Option<Impedimento>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct Historico {
    /// Da mais nova para a mais velha.
    pub linhas: Vec<LinhaDoHistorico>,
    pub tem_mais: bool,
}

/// Um lote do registro, com a inversa de cada operação.
pub(crate) struct Gravado {
    pub lote: u64,
    pub autor: Autor,
    pub quando: String,
    pub passos: Vec<(Operacao, Operacao)>,
}

/// Uma parte de um assunto.
type Parte = (AssuntoId, u8);

impl Gravado {
    fn ops(&self) -> impl DoubleEndedIterator<Item = &Operacao> {
        self.passos.iter().map(|(op, _)| op)
    }

    /// O lote que este desfez pelo Histórico.
    fn desfez(&self) -> Option<u64> {
        self.ops().find_map(|op| match op {
            Operacao::DesfezLote(n) => Some(*n),
            _ => None,
        })
    }

    fn troca_o_plano(&self) -> bool {
        self.ops()
            .any(|op| matches!(op, Operacao::DefinirPlano { .. }))
    }

    /// Só mexe em tarefas presas (e no dia respondido).
    fn so_presas(&self) -> bool {
        self.ops().all(|op| {
            matches!(
                op,
                Operacao::Agendar(_)
                    | Operacao::Desagendar(_)
                    | Operacao::DefinirDiaResolvido(_)
                    | Operacao::DesfezLote(_)
            )
        })
    }

    /// Onde cada parte estava presa antes do lote e onde ele a deixou.
    fn presas(&self) -> BTreeMap<Parte, (Option<Agendada>, Option<Agendada>)> {
        let mut presas = BTreeMap::new();
        for op in self.ops() {
            match op {
                Operacao::Agendar(a) => {
                    presas.entry((a.assunto, a.parte)).or_insert((None, None)).1 = Some(*a);
                }
                Operacao::Desagendar(a) => {
                    let parte = presas.entry((a.assunto, a.parte));
                    parte.or_insert((Some(*a), None)).1 = None;
                }
                _ => {}
            }
        }
        presas
    }
}

/// O assunto que a operação põe ou edita.
fn assunto_da(op: &Operacao) -> Option<&Assunto> {
    match op {
        Operacao::CriarAssunto(a)
        | Operacao::InserirAssunto { assunto: a, .. }
        | Operacao::DefinirAssunto(a) => Some(a),
        _ => None,
    }
}

/// A mudança que a operação põe na grade.
fn mudanca_da(op: &Operacao) -> Option<&MudancaNaGrade> {
    match op {
        Operacao::MudarGrade(m) | Operacao::InserirMudancaNaGrade { mudanca: m, .. } => Some(m),
        _ => None,
    }
}

fn no_plano(plano: &Plano, id: AssuntoId) -> Option<&Assunto> {
    plano.filas.values().flatten().find(|a| a.id == id)
}

fn presa(plano: &Plano, parte: Parte) -> Option<Agendada> {
    let mut presas = plano.agendadas.iter();
    presas.find(|a| (a.assunto, a.parte) == parte).copied()
}

/// O que um lote fez com um assunto.
#[derive(Default)]
struct Mexida<'a> {
    /// Como o lote o deixou, se ele o pôs ou editou.
    deixou: Option<&'a Assunto>,
    /// O lote o criou, ou o trouxe de outra matéria.
    posto: bool,
    /// O lote o apagou.
    tirado: bool,
    movido: bool,
    /// Os blocos que ele tinha antes da edição.
    blocos_antes: Option<u8>,
}

/// Um desfazer em montagem: as operações e o plano com elas aplicadas.
struct Volta {
    ops: Vec<Operacao>,
    depois: Plano,
    /// O número novo de cada assunto apagado que não pôde voltar com o seu.
    numeros: BTreeMap<AssuntoId, AssuntoId>,
    /// As partes que a própria linha prendeu e que saem de lá: a proteção não as segura.
    soltas: BTreeSet<Parte>,
    /// O dia que volta a ser dourado; se é hoje, só sem nada aberto.
    dourado: Option<Date>,
}

impl Volta {
    /// Valida e aplica como a gravação faria. O que ela recusaria (também o dado antigo que as
    /// regras de hoje não aceitam) impede o desfazer inteiro.
    fn por(&mut self, op: Operacao) -> Result<(), Impedimento> {
        op.validar(&self.depois)
            .and_then(|()| op.aplicar(&mut self.depois))
            .map_err(|_| match op {
                Operacao::DefinirTipoDia { .. } => Impedimento::DiaMudou,
                Operacao::MudarGrade(_)
                | Operacao::DesfazerMudancaNaGrade(_)
                | Operacao::InserirMudancaNaGrade { .. } => Impedimento::GradeMudou,
                Operacao::InserirAssunto { .. }
                | Operacao::RemoverAssunto(_)
                | Operacao::MoverAssunto { .. }
                | Operacao::DefinirAssunto(_) => Impedimento::AssuntoMudou,
                _ => Impedimento::TarefaMudou,
            })?;
        self.ops.push(op);
        Ok(())
    }

    /// Solta as presas do assunto que `quais` aceita.
    fn soltar(
        &mut self,
        id: AssuntoId,
        quais: impl Fn(&Agendada) -> bool,
    ) -> Result<(), Impedimento> {
        let mut presas = self.depois.agendadas.clone();
        presas.retain(|a| a.assunto == id && quais(a));
        presas
            .into_iter()
            .try_for_each(|a| self.por(Operacao::Desagendar(a)))
    }
}

/// O Histórico inteiro (sem o que o Ctrl+Z desfez), do lote mais antigo ao mais novo, visto do
/// plano de agora.
pub(crate) struct Registro<'a> {
    plano: &'a Plano,
    lotes: &'a [Gravado],
    agora: DateTime,
    /// Os lotes desfeitos por outra linha que continua valendo.
    desfeitos: BTreeSet<u64>,
    /// O último lote (posição em `lotes`) que pôs, moveu ou tirou cada número de assunto.
    mexidos: BTreeMap<AssuntoId, usize>,
    /// O último lote em vigor que criou um assunto com cada número: antes dele, o número era de
    /// outro. O desfazer de um apagar não conta: devolve o mesmo assunto, ou usa um número que
    /// nunca existiu.
    criados: BTreeMap<AssuntoId, usize>,
    /// As tarefas de hoje nos blocos que já começaram, calculadas quando a primeira linha pede.
    comecadas: OnceCell<Vec<Tarefa>>,
    /// Os blocos delas; a feita conta também no bloco para o qual foi planejada (a Atrasada é
    /// marcada em outro).
    comecados: OnceCell<BTreeSet<u8>>,
}

impl<'a> Registro<'a> {
    pub fn novo(plano: &'a Plano, lotes: &'a [Gravado], agora: DateTime) -> Self {
        let mut desfeitos = BTreeSet::new();
        // do mais novo ao mais velho: quem desfez só conta se ele mesmo não foi desfeito
        for l in lotes.iter().rev() {
            if !desfeitos.contains(&l.lote) {
                desfeitos.extend(l.desfez());
            }
        }
        let mut mexidos = BTreeMap::new();
        let mut criados = BTreeMap::new();
        for (i, l) in lotes.iter().enumerate() {
            let em_vigor = l.desfez().is_none() && !desfeitos.contains(&l.lote);
            let troca_o_plano = l.troca_o_plano();
            let mut tirados = BTreeSet::new();
            for op in l.ops() {
                match op {
                    Operacao::CriarAssunto(a) | Operacao::InserirAssunto { assunto: a, .. } => {
                        mexidos.insert(a.id, i);
                        // a troca de matéria tira e põe o mesmo assunto; a importação, outro
                        if em_vigor && (troca_o_plano || !tirados.contains(&a.id)) {
                            criados.insert(a.id, i);
                        }
                    }
                    Operacao::RemoverAssunto(id) => {
                        mexidos.insert(*id, i);
                        tirados.insert(*id);
                    }
                    Operacao::MoverAssunto { assunto, .. } => {
                        mexidos.insert(*assunto, i);
                    }
                    _ => {}
                }
            }
        }
        Registro {
            plano,
            lotes,
            agora,
            desfeitos,
            mexidos,
            criados,
            comecadas: OnceCell::new(),
            comecados: OnceCell::new(),
        }
    }

    fn comecadas(&self) -> &[Tarefa] {
        self.comecadas.get_or_init(|| {
            let hoje = self.agora.date();
            let blocos = motor::blocos_do_plano(self.plano);
            let mut tarefas = motor::encaixar(self.plano, hoje).tarefas;
            tarefas.retain(|t| {
                blocos
                    .get(usize::from(t.bloco))
                    .is_some_and(|b| motor::bloco_de_hoje_comecou(t.dia, b, self.agora))
            });
            tarefas
        })
    }

    /// As `quantas` linhas mais novas, da mais nova para a mais velha.
    pub fn linhas(&self, quantas: usize) -> Vec<LinhaDoHistorico> {
        let linhas = self.lotes.iter().enumerate().rev().take(quantas);
        linhas
            .map(|(i, l)| LinhaDoHistorico {
                // shortcut: acima de `u32::MAX` lotes as linhas repetem o número; nunca chega lá
                lote: u32::try_from(l.lote).unwrap_or(u32::MAX),
                autor: l.autor,
                quando: l.quando.clone(),
                acao: self.acao(i, l),
                // a mais nova é o Desfazer de sempre
                impedimento: if i + 1 == self.lotes.len() {
                    None
                } else {
                    self.montar(i, l).err()
                },
            })
            .collect()
    }

    /// As operações que desfazem só o lote `lote`, que não é o mais novo, já com as proteções
    /// da fila.
    pub fn desfazer(&self, lote: u64) -> Result<Vec<Operacao>, Erro> {
        let (i, l) = self
            .lote(lote)
            .ok_or(Erro::NaoDesfaz(Impedimento::JaDesfeita))?;
        let mut volta = self.montar(i, l).map_err(Erro::NaoDesfaz)?;
        // antes da proteção: o dia que passou sem nada aberto não ganha tarefa a perguntar
        if let Some(op) = ontem::dias_sem_aberta(self.plano, self.agora) {
            op.aplicar(&mut volta.depois)?;
            volta.ops.push(op);
        }
        self.proteger(&mut volta)?;
        // só agora se sabe o que ficou aberto hoje: a fila ou a grade pode ter mudado depois. O dia
        // que passou já foi completo, e a fila de agora não diz nada dele
        if let Some(dia) = volta.dourado
            && (dia < self.agora.date() || motor::hoje(&volta.depois, self.agora).tudo_feito())
        {
            volta.ops.push(Operacao::MarcarDiaCompleto(dia));
        }
        Ok(volta.ops)
    }

    /// A proteção da fila (`fila::proteger`), menos para o que a pessoa mandou voltar: a própria
    /// tarefa que volta a ficar feita, ou aberta hoje, e a que a linha tinha prendido.
    fn proteger(&self, volta: &mut Volta) -> Result<(), Erro> {
        let hoje = self.agora.date();
        let mut antes = self.plano.clone();
        for op in &volta.ops {
            match op {
                Operacao::MarcarFeita(_) => op.aplicar(&mut antes)?,
                Operacao::DesmarcarFeita(t) if t.dia == hoje => op.aplicar(&mut antes)?,
                _ => {}
            }
        }
        // como em `fila::proteger`: fora disso não há bloco de hoje a segurar
        let tem_hoje = !antes.blocos.is_empty() && (antes.inicio..=antes.limite).contains(&hoje);
        if tem_hoje && antes.feitas != self.plano.feitas {
            self.segurar_as_de_hoje(&mut antes, volta)?;
        }
        // hoje volta a ser folga ou simulado: as abertas dele são soltas, e não presas (`semana`)
        let tipo = motor::dia_especial(&volta.depois, hoje);
        let mut pronto = tipo.is_some() && tipo != motor::dia_especial(self.plano, hoje);
        while !pronto {
            let postas = fila::proteger(&antes, &mut volta.depois, self.agora)?;
            let (voltaram, outras): (Vec<_>, Vec<_>) = postas.into_iter().partition(|op| {
                matches!(op, Operacao::Agendar(a) if volta.soltas.contains(&(a.assunto, a.parte)))
            });
            for op in &voltaram {
                op.inversa(&volta.depois).aplicar(&mut volta.depois)?;
            }
            // sem a que saiu de novo, outra pode ter perdido o lugar
            pronto = voltaram.is_empty() || outras.is_empty();
            volta.ops.extend(outras);
        }
        // `fila::proteger` não viu a marca trocada nem a que saiu de novo
        let perguntas = ontem::abertas(self.plano, hoje);
        if !perguntas.is_empty() && perguntas != ontem::abertas(&volta.depois, hoje) {
            return Err(Erro::OntemSemResposta);
        }
        Ok(())
    }

    /// A marca trocada, já em `antes`, anda a fila, e `fila::proteger` não veria a diferença: põe de
    /// volta em `antes` as abertas dos blocos de hoje que já começaram, para ela as segurar, e
    /// prende nos dois planos as feitas de hoje que perderiam o bloco.
    fn segurar_as_de_hoje(&self, antes: &mut Plano, volta: &mut Volta) -> Result<(), Erro> {
        let hoje = self.agora.date();
        let planejadas = motor::planejados(self.plano, hoje, &motor::presas(self.plano));
        loop {
            let (feitas, presas) = (motor::feitas(antes), motor::presas(antes));
            let ficaram = motor::encaixar(antes, hoje).tarefas;
            let aberta = self.comecadas().iter().find(|t| {
                let parte = (t.assunto, t.parte);
                !self.plano.feitas.contains(t)
                    && !ficaram.contains(t)
                    && !feitas.contains(&parte)
                    && !presas.contains(&parte)
            });
            let sobraram = motor::planejados(antes, hoje, &presas);
            let feita = planejadas.iter().find(|(parte, bloco)| {
                sobraram.get(parte) != Some(bloco)
                    && feitas.contains(parte)
                    && !presas.contains(parte)
            });
            let ((assunto, parte), bloco) = match (aberta, feita) {
                (Some(t), _) => ((t.assunto, t.parte), t.bloco),
                (None, Some((parte, bloco))) => (*parte, *bloco),
                (None, None) => return Ok(()),
            };
            let op = Operacao::Agendar(Agendada {
                assunto,
                parte,
                dia: hoje,
                bloco,
                minutos: antes
                    .blocos
                    .get(usize::from(bloco))
                    .map_or(0, Bloco::minutos),
            });
            op.aplicar(antes)?;
            if aberta.is_none() {
                op.validar(&volta.depois)?;
                op.aplicar(&mut volta.depois)?;
                volta.ops.push(op);
            }
        }
    }

    fn lote(&self, lote: u64) -> Option<(usize, &'a Gravado)> {
        self.lotes.iter().enumerate().find(|(_, l)| l.lote == lote)
    }

    /// A linha que o lote `i` desfez, ou a que ela desfez, até a primeira; senão, ele mesmo.
    fn raiz(&self, i: usize) -> usize {
        let desfeito = self.lotes.get(i).and_then(Gravado::desfez);
        match desfeito.and_then(|n| self.lote(n)) {
            Some((j, _)) if j < i => self.raiz(j),
            _ => i,
        }
    }

    /// Depois do lote `i`, o número passou a ser de outro assunto.
    fn reusado(&self, id: AssuntoId, i: usize) -> bool {
        self.criados.get(&id).is_some_and(|j| *j > i)
    }

    /// As operações dos lotes depois do `i` que não foram desfeitos por outra linha.
    fn ops_depois_de(&self, i: usize) -> impl Iterator<Item = &'a Operacao> {
        self.lotes
            .iter()
            .skip(i + 1)
            .filter(|l| !self.desfeitos.contains(&l.lote))
            .flat_map(Gravado::ops)
    }

    /// O desfazer do lote sozinho, sem as proteções da fila, ou por que não dá.
    fn montar(&self, i: usize, l: &Gravado) -> Result<Volta, Impedimento> {
        if self.desfeitos.contains(&l.lote) {
            return Err(Impedimento::JaDesfeita);
        }
        if l.troca_o_plano() {
            return Err(Impedimento::CriouOPlano);
        }
        self.conferir_assuntos(i, l)?;
        let mut volta = Volta {
            ops: vec![Operacao::DesfezLote(l.lote)],
            depois: self.plano.clone(),
            numeros: BTreeMap::new(),
            soltas: BTreeSet::new(),
            dourado: None,
        };
        for (op, inversa) in l.passos.iter().rev() {
            match inversa {
                Operacao::RemoverAssunto(id) => {
                    volta.soltar(*id, |_| true)?;
                    volta.por(inversa.clone())?;
                }
                // a versão 5 do banco não gravava o vizinho: no fim
                Operacao::CriarAssunto(a) => self.devolver(&mut volta, i, a, None)?,
                Operacao::InserirAssunto { assunto, antes_de } => {
                    self.devolver(&mut volta, i, assunto, *antes_de)?;
                }
                Operacao::MoverAssunto { assunto, antes_de } => {
                    let materia = no_plano(&volta.depois, *assunto).map(|a| a.materia);
                    let antes_de = self.vizinho_no_lugar(&volta, i, materia, *antes_de)?;
                    volta.por(Operacao::MoverAssunto {
                        assunto: *assunto,
                        antes_de,
                    })?;
                }
                Operacao::DefinirAssunto(a) => {
                    volta.soltar(a.id, |x| x.parte > a.blocos)?;
                    volta.por(inversa.clone())?;
                }
                Operacao::DesmarcarFeita(t) => self.reabrir(&mut volta, i, *t)?,
                Operacao::MarcarFeita(t) => self.marcar(&mut volta, i, l, *t)?,
                Operacao::DefinirTipoDia { dia, .. } => {
                    if self.dia_pode_voltar(l, *dia, op)? {
                        volta.por(inversa.clone())?;
                    }
                }
                Operacao::DefinirPlano { .. }
                | Operacao::DefinirPerfil(_)
                | Operacao::CriarMateria(..)
                | Operacao::RemoverMateria(_) => return Err(Impedimento::CriouOPlano),
                // a grade e as presas voltam no fim; o dia dourado, com a conclusão; o respondido,
                // não
                Operacao::MudarGrade(_)
                | Operacao::DesfazerMudancaNaGrade(_)
                | Operacao::InserirMudancaNaGrade { .. }
                | Operacao::Agendar(_)
                | Operacao::Desagendar(_)
                | Operacao::MarcarDiaCompleto(_)
                | Operacao::DesmarcarDiaCompleto(_)
                | Operacao::DefinirDiaResolvido(_)
                | Operacao::DesfezLote(_) => {}
            }
        }
        self.voltar_grade(&mut volta, i, l)?;
        self.voltar_presas(&mut volta, i, l)?;
        self.soltar_da_folga(&mut volta)?;
        if volta.depois == *self.plano {
            // não sobrou o que voltar: era de um dia que passou, ou a fila já está assim
            return Err(if l.so_presas() {
                Impedimento::JaPassou
            } else {
                Impedimento::AssuntoMudou
            });
        }
        Ok(volta)
    }

    /// Os assuntos que o lote pôs, moveu ou editou continuam como ele os deixou, e voltar atrás
    /// não mexe em parte feita.
    fn conferir_assuntos(&self, i: usize, l: &Gravado) -> Result<(), Impedimento> {
        let mut mexidas: BTreeMap<AssuntoId, Mexida> = BTreeMap::new();
        for (op, inversa) in &l.passos {
            match op {
                Operacao::CriarAssunto(a) | Operacao::InserirAssunto { assunto: a, .. } => {
                    let m = mexidas.entry(a.id).or_default();
                    (m.deixou, m.posto, m.tirado) = (Some(a), true, false);
                }
                Operacao::RemoverAssunto(id) => {
                    mexidas.entry(*id).or_default().tirado = true;
                }
                Operacao::MoverAssunto { assunto, .. } => {
                    mexidas.entry(*assunto).or_default().movido = true;
                }
                Operacao::DefinirAssunto(a) => {
                    let m = mexidas.entry(a.id).or_default();
                    m.deixou = Some(a);
                    m.blocos_antes = m.blocos_antes.or(assunto_da(inversa).map(|b| b.blocos));
                }
                _ => {}
            }
        }
        // o apagado sempre pode voltar, com número novo se for preciso
        mexidas.retain(|_, m| !m.tirado);
        let mut com_parte_feita = 0;
        for (id, m) in &mexidas {
            let como_deixou = no_plano(self.plano, *id).is_some_and(|a| {
                m.deixou.is_none_or(|d| {
                    (&a.nome, a.materia, a.blocos, a.tipo) == (&d.nome, d.materia, d.blocos, d.tipo)
                })
            });
            if !como_deixou || self.mexidos.get(id).is_some_and(|j| *j > i) {
                return Err(Impedimento::AssuntoMudou);
            }
            let feitas = self.plano.feitas.iter().filter(|t| t.assunto == *id);
            let ultima = feitas.map(|t| t.parte).max().unwrap_or(0);
            let trava = m.posto || m.movido || m.blocos_antes.is_some_and(|b| b < ultima);
            if ultima > 0 && trava {
                com_parte_feita += 1;
            }
        }
        if com_parte_feita > 0 {
            return Err(Impedimento::ParteFeita {
                quantos: com_parte_feita,
                de: u32::try_from(mexidas.len()).unwrap_or(u32::MAX),
            });
        }
        Ok(())
    }

    /// Põe de volta um assunto tirado: antes do vizinho de antes, e com número novo se o dele já
    /// é de outro.
    fn devolver(
        &self,
        volta: &mut Volta,
        i: usize,
        assunto: &Assunto,
        antes_de: Option<AssuntoId>,
    ) -> Result<(), Impedimento> {
        // a matéria que saiu e voltou (outro plano importado) não é a mesma
        if self
            .ops_depois_de(i)
            .any(|op| matches!(op, Operacao::RemoverMateria(m) if *m == assunto.materia))
        {
            return Err(Impedimento::AssuntoMudou);
        }
        // a troca de matéria tira e põe o mesmo assunto
        let trocou = self.lotes.get(i).is_some_and(|l| {
            l.ops().any(|op| {
                matches!(op, Operacao::CriarAssunto(a) | Operacao::InserirAssunto { assunto: a, .. }
                    if a.id == assunto.id)
            })
        });
        let mut assunto = assunto.clone();
        if self.reusado(assunto.id, i) || no_plano(&volta.depois, assunto.id).is_some() {
            // acima de todo número que já existiu, para nenhuma linha antiga o tomar por outro
            let maior = self.mexidos.keys().next_back().map_or(0, |id| id.0);
            let livre = operacoes::proximo_assunto(&volta.depois).0;
            let novo = AssuntoId(livre.max(maior.saturating_add(1)));
            volta.numeros.insert(assunto.id, novo);
            assunto.id = novo;
        }
        let materia = Some(assunto.materia);
        let antes_de = if trocou {
            self.vizinho_no_lugar(volta, i, materia, antes_de)?
        } else {
            self.vizinho(volta, i, materia, antes_de)
        };
        volta.por(Operacao::InserirAssunto { assunto, antes_de })
    }

    /// O vizinho gravado, se ainda é ele e está na fila da matéria; senão, o fim da fila.
    fn vizinho(
        &self,
        volta: &Volta,
        i: usize,
        materia: Option<MateriaId>,
        id: Option<AssuntoId>,
    ) -> Option<AssuntoId> {
        let id = id?;
        let id = match volta.numeros.get(&id) {
            Some(novo) => *novo,
            None if self.reusado(id, i) => return None,
            None => id,
        };
        no_plano(&volta.depois, id)
            .filter(|a| Some(a.materia) == materia)
            .map(|a| a.id)
    }

    /// O vizinho gravado, para o assunto que só mudou de lugar. Se ele saiu do seu depois, não se
    /// sabe mais para onde voltar: no fim da fila seria outro lugar.
    fn vizinho_no_lugar(
        &self,
        volta: &Volta,
        i: usize,
        materia: Option<MateriaId>,
        id: Option<AssuntoId>,
    ) -> Result<Option<AssuntoId>, Impedimento> {
        let vizinho = self.vizinho(volta, i, materia, id);
        let andou =
            |v| !volta.numeros.contains_key(&v) && self.mexidos.get(&v).is_some_and(|j| *j > i);
        if id.is_some_and(|v| vizinho.is_none() || andou(v)) {
            return Err(Impedimento::FilaMudou);
        }
        Ok(vizinho)
    }

    /// Desfaz uma conclusão: a tarefa volta a ficar aberta e o dia dela perde o dourado.
    fn reabrir(&self, volta: &mut Volta, i: usize, t: Tarefa) -> Result<(), Impedimento> {
        if self.reusado(t.assunto, i) {
            return Err(Impedimento::TarefaMudou);
        }
        volta.por(Operacao::DesmarcarFeita(t))?;
        if volta.depois.dias_completos.contains(&t.dia) {
            volta.por(Operacao::DesmarcarDiaCompleto(t.dia))?;
        }
        // aberta e presa a um dia que passou, nunca mais seria oferecida
        let hoje = self.agora.date();
        volta.soltar(t.assunto, |a| a.parte == t.parte && a.dia < hoje)
    }

    /// Desfaz uma desmarcação: a tarefa volta a ficar feita no dia dela.
    fn marcar(
        &self,
        volta: &mut Volta,
        i: usize,
        l: &Gravado,
        t: Tarefa,
    ) -> Result<(), Impedimento> {
        let parte = (t.assunto, t.parte);
        let existe = no_plano(&volta.depois, t.assunto).is_some_and(|a| t.parte <= a.blocos);
        if !existe
            || self.reusado(t.assunto, i)
            || motor::feitas(&volta.depois).contains(&parte)
            || presa(&volta.depois, parte).is_some_and(|a| a.dia != t.dia)
        {
            return Err(Impedimento::TarefaMudou);
        }
        volta.por(Operacao::MarcarFeita(t))?;
        let era_dourado = l
            .ops()
            .any(|op| *op == Operacao::DesmarcarDiaCompleto(t.dia));
        // outra tarefa do dia reaberta depois: ele já não está completo
        let outra_aberta = self
            .ops_depois_de(i)
            .any(|op| matches!(op, Operacao::DesmarcarFeita(x) if x.dia == t.dia));
        if era_dourado && !outra_aberta && !volta.depois.dias_completos.contains(&t.dia) {
            volta.dourado = Some(t.dia);
        }
        Ok(())
    }

    /// O tipo de `dia`, que `op` definiu, pode voltar; `false` se o dia já passou e fica como
    /// está (só um dos dois de uma troca).
    fn dia_pode_voltar(&self, l: &Gravado, dia: Date, op: &Operacao) -> Result<bool, Impedimento> {
        if dia < self.agora.date() {
            let na_troca = l
                .passos
                .iter()
                .any(|(op, inversa)| mudanca_da(op).is_some() || mudanca_da(inversa).is_some());
            return if na_troca {
                Ok(false)
            } else {
                Err(Impedimento::JaPassou)
            };
        }
        let atual = motor::dia_especial(self.plano, dia).unwrap_or(TipoDia::Normal);
        if matches!(op, Operacao::DefinirTipoDia { tipo, .. } if *tipo == atual) {
            Ok(true)
        } else {
            Err(Impedimento::DiaMudou)
        }
    }

    /// Volta a mudança que o lote gravou na grade ou tirou dela (ao desfazer outra linha). Conta
    /// o saldo: para alcançar a sua, o lote pode ter tirado e devolvido outras iguais.
    fn voltar_grade(&self, volta: &mut Volta, i: usize, l: &Gravado) -> Result<(), Impedimento> {
        let mut saldos: Vec<(&MudancaNaGrade, i32, u32)> = Vec::new();
        for (op, inversa) in &l.passos {
            let (m, soma, posicao) = match (op, inversa) {
                (
                    Operacao::MudarGrade(m) | Operacao::InserirMudancaNaGrade { mudanca: m, .. },
                    _,
                ) => (m, 1, u32::MAX),
                (
                    Operacao::DesfazerMudancaNaGrade(m),
                    Operacao::InserirMudancaNaGrade { posicao, .. },
                ) => (m, -1, *posicao),
                // a versão 5 do banco não gravava a posição: no fim
                (Operacao::DesfazerMudancaNaGrade(m), _) => (m, -1, u32::MAX),
                _ => continue,
            };
            if let Some(s) = saldos.iter_mut().find(|s| s.0 == m) {
                (s.1, s.2) = (s.1 + soma, s.2.min(posicao));
            } else {
                saldos.push((m, soma, posicao));
            }
        }
        saldos.retain(|s| s.1 != 0);
        let mudou = !saldos.is_empty();
        let mut motivo = Impedimento::JaPassou;
        saldos.retain(|s| match self.venceu(s.0) {
            Some(Impedimento::JaPassou) => false,
            Some(outro) => {
                motivo = outro;
                false
            }
            None => true,
        });
        if mudou && saldos.is_empty() {
            return Err(motivo);
        }
        for (m, saldo, posicao) in saldos {
            self.voltar_mudanca(volta, i, m, (saldo < 0).then_some(posicao))?;
        }
        if mudou {
            self.segurar_hoje(volta)?;
        }
        Ok(())
    }

    /// Por que a mudança não volta mais: o período dela passou inteiro ou, na de uma célula só de
    /// hoje, o bloco já começou com tarefa (o vazio ainda recebe, D5).
    fn venceu(&self, m: &MudancaNaGrade) -> Option<Impedimento> {
        let hoje = self.agora.date();
        let (MudancaNaGrade::Celula { ate, .. } | MudancaNaGrade::Troca { ate, .. }) = m;
        let fim = ate.ultimo_dia(self.plano)?;
        match m {
            _ if fim < hoje => Some(Impedimento::JaPassou),
            MudancaNaGrade::Celula { bloco, .. }
                if fim == hoje && self.blocos_comecados().contains(bloco) =>
            {
                Some(Impedimento::BlocoComecou)
            }
            _ => None,
        }
    }

    /// Os blocos de hoje que já começaram e tinham tarefa.
    fn blocos_comecados(&self) -> &BTreeSet<u8> {
        self.comecados.get_or_init(|| {
            let hoje = self.agora.date();
            let planejadas = motor::planejados(self.plano, hoje, &motor::presas(self.plano));
            let blocos = motor::blocos_do_plano(self.plano);
            // `planejados` não conta as presas
            let presas = self.plano.agendadas.iter().filter(|a| a.dia == hoje);
            let mut comecados: BTreeSet<u8> = planejadas.into_values().collect();
            comecados.extend(presas.map(|a| a.bloco));
            comecados.retain(|b| {
                blocos
                    .get(usize::from(*b))
                    .is_some_and(|b| motor::bloco_de_hoje_comecou(hoje, b, self.agora))
            });
            comecados.extend(self.comecadas().iter().map(|t| t.bloco));
            comecados
        })
    }

    /// O bloco de hoje que já começou e tinha tarefa fica, só hoje, com a matéria que a volta da
    /// grade trocaria: `fila::proteger` segura as tarefas dele, mas não impede outra de entrar.
    fn segurar_hoje(&self, volta: &mut Volta) -> Result<(), Impedimento> {
        let hoje = self.agora.date();
        // de folga para normal, ou o contrário, os blocos de hoje mudam mesmo
        if motor::dia_especial(&volta.depois, hoje) != motor::dia_especial(self.plano, hoje) {
            return Ok(());
        }
        let conteudo = |p: &Plano, bloco: u8| {
            let grade = motor::grade_do_dia(p, hoje);
            let mut celulas = grade.iter();
            celulas
                .find(|c| (c.dia_semana, c.bloco) == (hoje.weekday(), bloco))
                .map_or(Conteudo::Livre, |c| c.conteudo.clone())
        };
        for &bloco in self.blocos_comecados() {
            let era = conteudo(self.plano, bloco);
            if conteudo(&volta.depois, bloco) != era {
                volta.por(Operacao::MudarGrade(MudancaNaGrade::Celula {
                    desde: hoje,
                    ate: Ate::Dia(hoje),
                    bloco,
                    conteudo: era,
                }))?;
            }
        }
        Ok(())
    }

    /// Tira da grade a mudança `m` da linha ou, com `posicao`, a põe de volta ali. As iguais que
    /// linhas posteriores gravaram ficam no lugar delas: as operações só alcançam a última igual,
    /// então elas saem e voltam.
    fn voltar_mudanca(
        &self,
        volta: &mut Volta,
        i: usize,
        m: &MudancaNaGrade,
        posicao: Option<u32>,
    ) -> Result<(), Impedimento> {
        let posteriores = self
            .lotes
            .iter()
            .skip(self.raiz(i) + 1)
            .filter(|l| l.desfez().is_none() && !self.desfeitos.contains(&l.lote))
            .flat_map(Gravado::ops)
            .filter(|op| mudanca_da(op) == Some(m))
            .count();
        let mut iguais: Vec<u32> = (0..)
            .zip(&volta.depois.mudancas)
            .filter_map(|(p, x)| (x == m).then_some(p))
            .collect();
        let ficam = iguais.split_off(iguais.len().saturating_sub(posteriores));
        for _ in &ficam {
            volta.por(Operacao::DesfazerMudancaNaGrade(m.clone()))?;
        }
        let inserir = |posicao| Operacao::InserirMudancaNaGrade {
            mudanca: m.clone(),
            posicao,
        };
        if let Some(p) = posicao {
            volta.por(inserir(ficam.first().map_or(p, |f| p.min(*f))))?;
        } else if iguais.is_empty() {
            return Err(Impedimento::GradeMudou);
        } else {
            volta.por(Operacao::DesfazerMudancaNaGrade(m.clone()))?;
        }
        for p in ficam {
            volta.por(inserir(if posicao.is_some() {
                p + 1
            } else {
                p.saturating_sub(1)
            }))?;
        }
        Ok(())
    }

    /// Prende e solta de volta. Se a linha é só isso, o que mudou depois impede; nas outras, a
    /// presa que mudou depois fica como está. A que voltaria a um dia que passou, ou que virou
    /// simulado ou folga, volta para a fila.
    fn voltar_presas(&self, volta: &mut Volta, i: usize, l: &Gravado) -> Result<(), Impedimento> {
        let hoje = self.agora.date();
        let presas = l.presas();
        // as que a pessoa prendeu ou soltou, sem as que a proteção prendeu ao desfazer outra linha
        let da_linha: BTreeSet<Parte> = if l.so_presas() {
            let raiz = self.lotes.get(self.raiz(i)).unwrap_or(l);
            raiz.presas().into_keys().collect()
        } else {
            BTreeSet::new()
        };
        let mut dias = presas
            .iter()
            .filter(|(parte, _)| da_linha.contains(parte))
            .filter_map(|(_, (_, deixou))| deixou.map(|a| a.dia))
            .peekable();
        if dias.peek().is_some() && dias.all(|d| d < hoje) {
            return Err(Impedimento::JaPassou);
        }
        for (parte, (antes, deixou)) in presas {
            let propria = da_linha.contains(&parte);
            let (id, reusado) = match volta.numeros.get(&parte.0) {
                Some(novo) => (*novo, false),
                None => (parte.0, self.reusado(parte.0, i)),
            };
            let aberta = no_plano(&volta.depois, id).is_some_and(|a| parte.1 <= a.blocos)
                && !motor::feitas(&volta.depois).contains(&(id, parte.1));
            if reusado || !aberta || presa(&volta.depois, (id, parte.1)) != deixou {
                if propria {
                    return Err(Impedimento::TarefaMudou);
                }
                continue;
            }
            if let Some(a) = deixou {
                // a de um dia que passou, o "Ficou de ontem" pergunta
                if a.dia < hoje && !propria {
                    continue;
                }
                volta.por(Operacao::Desagendar(a))?;
                if propria {
                    volta.soltas.insert(parte);
                }
            }
            if let Some(a) = antes
                && a.dia >= hoje
                && motor::dia_especial(&volta.depois, a.dia).is_none()
            {
                // o bloco de hoje que já começou não perde a tarefa dele nem ganha outra
                let nela = |t: &&Tarefa| (t.assunto, t.parte) == (id, parte.1);
                let lugar = (a.dia, a.bloco);
                if let Some(t) = self.comecadas().iter().find(nela) {
                    if (t.dia, t.bloco) != lugar && propria {
                        return Err(Impedimento::TarefaMudou);
                    } else if (t.dia, t.bloco) != lugar {
                        continue;
                    }
                } else if !propria && a.dia == hoje && self.blocos_comecados().contains(&a.bloco) {
                    continue;
                }
                volta.por(Operacao::Agendar(Agendada { assunto: id, ..a }))?;
            }
        }
        Ok(())
    }

    /// O dia que volta a ser folga ou simulado solta as presas abertas dele, como na Semana.
    fn soltar_da_folga(&self, volta: &mut Volta) -> Result<(), Impedimento> {
        let feitas = motor::feitas(&volta.depois);
        let mut presas = volta.depois.agendadas.clone();
        presas.retain(|a| {
            let tipo = motor::dia_especial(&volta.depois, a.dia);
            tipo.is_some()
                && tipo != motor::dia_especial(self.plano, a.dia)
                && !feitas.contains(&(a.assunto, a.parte))
        });
        presas
            .into_iter()
            .try_for_each(|a| volta.por(Operacao::Desagendar(a)))
    }

    fn materia(&self, id: MateriaId) -> String {
        let gravada = || {
            let passos = self.lotes.iter().rev().flat_map(|l| &l.passos);
            passos
                .flat_map(|(op, inversa)| [op, inversa])
                .find_map(|op| match op {
                    Operacao::CriarMateria(x, m) if *x == id => Some(m),
                    _ => None,
                })
        };
        let materia = self.plano.materias.get(&id).or_else(gravada);
        materia.map_or_else(String::new, |m| m.nome.clone())
    }

    /// O assunto como as operações até o lote `i` o deixaram.
    fn gravado(&self, id: AssuntoId, i: usize) -> Option<&'a Assunto> {
        self.lotes
            .iter()
            .take(i + 1)
            .rev()
            .flat_map(|l| l.passos.iter().rev())
            .flat_map(|(op, inversa)| [op, inversa])
            .filter_map(assunto_da)
            .find(|a| a.id == id)
    }

    /// O nome de agora do assunto de uma tarefa; se ele saiu, ou se o número já é de outro, o
    /// gravado.
    fn nome(&self, id: AssuntoId, i: usize) -> String {
        no_plano(self.plano, id)
            .filter(|_| !self.reusado(id, i))
            .or_else(|| self.gravado(id, i))
            .map_or_else(String::new, |a| a.nome.clone())
    }

    /// O que o lote fez: a primeira que casa, na ordem de `Acao`.
    fn acao(&self, i: usize, l: &Gravado) -> Acao {
        if let Some(n) = l.desfez() {
            let desfeito = self.lote(n).filter(|(j, _)| *j < i);
            return Acao::Desfez(Box::new(
                desfeito.map_or(Acao::Outra, |(j, d)| self.acao(j, d)),
            ));
        }
        if l.troca_o_plano() {
            return Acao::CriouPlano;
        }
        self.acao_na_fila(i, l)
            .or_else(|| self.acao_no_dia(i, l))
            .unwrap_or(Acao::Outra)
    }

    fn acao_na_fila(&self, i: usize, l: &Gravado) -> Option<Acao> {
        // a troca de matéria tira e põe o mesmo assunto
        let tirados: BTreeSet<AssuntoId> = l
            .ops()
            .filter_map(|op| match op {
                Operacao::RemoverAssunto(id) => Some(*id),
                _ => None,
            })
            .collect();
        let (trocados, criados): (Vec<&Assunto>, Vec<&Assunto>) = l
            .ops()
            .filter_map(|op| match op {
                Operacao::CriarAssunto(a) | Operacao::InserirAssunto { assunto: a, .. } => Some(a),
                _ => None,
            })
            .partition(|a| tirados.contains(&a.id));
        match criados.as_slice() {
            [] => {}
            [a] => {
                return Some(Acao::CriouAssunto {
                    nome: a.nome.clone(),
                    materia: self.materia(a.materia),
                });
            }
            [a, ..] => {
                return Some(Acao::ImportouAssuntos {
                    quantos: u32::try_from(criados.len()).unwrap_or(u32::MAX),
                    materia: self.materia(a.materia),
                });
            }
        }
        let movido = l.ops().find_map(|op| match op {
            Operacao::MoverAssunto { assunto, .. } => Some(*assunto),
            _ => None,
        });
        if let Some(id) = movido {
            // a matéria da época: o assunto pode ter trocado depois
            let assunto = self.gravado(id, i).or_else(|| no_plano(self.plano, id));
            return Some(Acao::ReordenouFila {
                materia: assunto.map_or_else(String::new, |a| self.materia(a.materia)),
            });
        }
        let editado = l.ops().find_map(|op| match op {
            Operacao::DefinirAssunto(a) => Some(a),
            _ => None,
        });
        if let Some(a) = editado {
            return Some(Acao::EditouAssunto {
                nome: a.nome.clone(),
            });
        }
        if let Some(a) = trocados.first() {
            return Some(Acao::MudouDeMateria {
                nome: a.nome.clone(),
                materia: self.materia(a.materia),
            });
        }
        l.passos.iter().find_map(|(op, inversa)| match op {
            Operacao::RemoverAssunto(_) => assunto_da(inversa).map(|a| Acao::ApagouAssunto {
                nome: a.nome.clone(),
                materia: self.materia(a.materia),
            }),
            _ => None,
        })
    }

    fn acao_no_dia(&self, i: usize, l: &Gravado) -> Option<Acao> {
        let mut dia = None;
        let mut respondeu = None;
        let mut presa = None;
        for op in l.ops() {
            match op {
                Operacao::MarcarFeita(t) => {
                    let nome = self.nome(t.assunto, i);
                    return Some(Acao::Concluiu { nome });
                }
                Operacao::DesmarcarFeita(t) => {
                    let nome = self.nome(t.assunto, i);
                    return Some(Acao::Desmarcou { nome });
                }
                // a grade abre o lote da troca de dias, antes das presas e dos tipos
                Operacao::MudarGrade(m) => return Some(self.mudou_grade(m)),
                Operacao::DefinirTipoDia { dia: d, tipo } if dia.is_none() => {
                    dia = Some(Acao::MudouDia {
                        dia: *d,
                        tipo: *tipo,
                    });
                }
                Operacao::DefinirDiaResolvido(_) => respondeu = Some(Acao::RespondeuOntem),
                Operacao::Agendar(a) => presa = Some(a),
                _ => {}
            }
        }
        dia.or(respondeu).or_else(|| {
            presa.map(|a| Acao::PrendeuTarefa {
                nome: self.nome(a.assunto, i),
                dia: a.dia,
            })
        })
    }

    fn mudou_grade(&self, m: &MudancaNaGrade) -> Acao {
        let (materia, bloco) = match m {
            MudancaNaGrade::Celula {
                bloco, conteudo, ..
            } => {
                let blocos = motor::blocos_do_plano(self.plano);
                let materia = match conteudo {
                    Conteudo::Materia(id) => Some(self.materia(*id)),
                    _ => None,
                };
                let bloco = blocos.get(usize::from(*bloco)).map(|b| b.nome.clone());
                (materia, bloco)
            }
            MudancaNaGrade::Troca { .. } => (None, None),
        };
        let (MudancaNaGrade::Celula { ate, .. } | MudancaNaGrade::Troca { ate, .. }) = m;
        let fase = match ate {
            Ate::FimDaFase { inicio, .. } => {
                let mut fases = self.plano.fases.iter();
                fases.find(|f| f.inicio == *inicio).map(|f| f.nome.clone())
            }
            _ => None,
        };
        Acao::MudouGrade {
            mudanca: m.clone(),
            materia,
            bloco,
            fase,
        }
    }
}
