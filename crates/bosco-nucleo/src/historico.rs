//! O Histórico (Plano 5): o que foi cada lote e se ele pode ser desfeito sozinho.

use std::cell::OnceCell;
use std::collections::{BTreeMap, BTreeSet};

use jiff::civil::{Date, DateTime, Weekday};
use serde::Serialize;

use crate::banco::Erro;
use crate::datas;
use crate::fila;
use crate::horarios;
use crate::modelo::{
    Agendada, Area, Assunto, AssuntoId, Ate, AtividadeFeita, CategoriaDeSimulado,
    CategoriaDeSimuladoId, CategoriaId, Conteudo, Fase, Feita, Formato, INTERVALOS_PADRAO,
    Lembrete, LembreteId, Linha, Materia, MateriaId, MudancaNaGrade, Plano, RespostaDaRevisao,
    Simulado, SimuladoId, Tarefa, TipoDeLembrete, TipoDia,
};
use crate::motor;
use crate::ontem;
use crate::operacoes::{self, Autor, Operacao};
use crate::rotina;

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
    /// A atividade fixa marcada no Hoje; `nome` é o dela.
    FezAtividade {
        nome: String,
    },
    DesmarcouAtividade {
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
        /// Sem tipo, o dia não é de estudo: "voltou a ser dia livre".
        livre: bool,
    },
    RespondeuOntem,
    /// "Estudar neste dia", num dia livre.
    PlanejouDia {
        dia: Date,
    },
    PrendeuTarefa {
        nome: String,
        dia: Date,
    },
    CriouMateria {
        nome: String,
    },
    EditouMateria {
        nome: String,
    },
    ApagouMateria {
        nome: String,
    },
    /// Uma célula da Grade semanal, sem fim (a do Calendário é `MudouGrade`). `materia` é o nome,
    /// quando o conteúdo é uma.
    MudouRotina {
        /// O dia da semana como número ISO 8601 (1 = segunda), como em `Celula`.
        #[serde(with = "crate::modelo::dia_iso")]
        #[cfg_attr(feature = "specta", specta(type = u8))]
        dia: Weekday,
        bloco: String,
        conteudo: Conteudo,
        materia: Option<String>,
    },
    /// O mesmo conteúdo em mais de uma célula da Grade semanal, em `dias` dias da semana.
    PosNaGrade {
        conteudo: Conteudo,
        materia: Option<String>,
        dias: u32,
    },
    MudouPerfil,
    MudouNomeDoPlano,
    /// O início, a data limite ou a reta final.
    MudouDatas,
    /// Os blocos, os dias de estudo ou o tempo livre.
    MudouBlocos,
    CriouLembrete {
        texto: String,
        questao: bool,
    },
    EditouLembrete {
        texto: String,
    },
    ApagouLembrete {
        texto: String,
    },
    /// Uma vez marcada; `errou` é o "Errei de novo" da questão.
    ConcluiuLembrete {
        texto: String,
        questao: bool,
        errou: bool,
    },
    DesmarcouLembrete {
        texto: String,
    },
    CriouCategoria {
        nome: String,
    },
    EditouCategoria {
        nome: String,
    },
    /// `nome` é o do assunto.
    RespondeuRevisao {
        nome: String,
        resposta: RespostaDaRevisao,
    },
    DesmarcouRevisao {
        nome: String,
    },
    /// Os que passaram a valer; vazio se a pessoa tirou todos.
    MudouIntervalos {
        intervalos: Vec<u16>,
    },
    RegistrouSimulado {
        prova: String,
    },
    EditouSimulado {
        prova: String,
    },
    ApagouSimulado {
        prova: String,
    },
    CriouCategoriaDeSimulado {
        nome: String,
    },
    EditouCategoriaDeSimulado {
        nome: String,
    },
    ApagouCategoriaDeSimulado {
        nome: String,
    },
    /// Mais de uma categoria de simulado de uma vez: "Usar as do ENEM".
    CriouCategoriasDoEnem,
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
    MateriaMudou,
    /// A matéria criada já tem assunto, bloco ou lembrete, ou é a única que sobrou.
    MateriaEmUso,
    /// A linha é de assunto ou tarefa de matéria apagada, ou poria a apagada de volta na grade.
    MateriaApagada,
    /// O nome da matéria que voltaria já é de outra.
    NomeDeMateriaRepetido,
    PerfilMudou,
    /// O nome ou as datas do plano mudaram depois.
    PlanoMudou,
    /// Os blocos, os dias ou o tempo livre mudaram depois; ou o bloco da linha não existe mais no dia.
    BlocosMudaram,
    /// Os blocos que a linha gravou já estão valendo.
    JaValendo,
    LembreteMudou,
    /// A vez que a linha concluiu já não está marcada.
    VezDesmarcada,
    /// A matéria que o lembrete teria de volta não existe mais, e o número dela pode ser de outra.
    MateriaSaiu,
    /// Como `MateriaSaiu`, com a categoria.
    CategoriaSaiu,
    CategoriaMudou,
    /// Um lembrete tem a categoria criada, mesmo apagado.
    CategoriaEmUso,
    /// O nome da categoria que voltaria já é de outra.
    NomeDeCategoriaRepetido,
    RevisaoMudou,
    IntervalosMudaram,
    SimuladoMudou,
    CategoriaDeSimuladoMudou,
    /// A categoria criada tem registro, ou a área que sairia tem resultado, mesmo apagado.
    CategoriaDeSimuladoEmUso,
    /// O registro voltaria a uma categoria apagada.
    CategoriaDeSimuladoSaiu,
    /// O nome da categoria que voltaria já é de outra.
    NomeDeCategoriaDeSimuladoRepetido,
    /// A área que o registro teria de volta saiu da categoria, e o número dela pode ser de outra.
    AreaSaiu,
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

    /// A mudança dos blocos, do nome ou das datas do plano, com a inversa. A importação também
    /// define as rotinas, mas é `troca_o_plano`.
    fn no_plano(&self) -> Option<&(Operacao, Operacao)> {
        self.passos.iter().find(|(op, _)| muda_o_plano(op))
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

    /// Só mexe no que não muda a fila nem o dia: lembretes, simulados, as categorias deles e revisões.
    fn fora_da_fila(&self) -> bool {
        self.ops().all(|op| {
            matches!(
                op,
                Operacao::CriarCategoria(..)
                    | Operacao::DefinirCategoria(..)
                    | Operacao::RemoverCategoria(_)
                    | Operacao::CriarLembrete(..)
                    | Operacao::DefinirLembrete(..)
                    | Operacao::RemoverLembrete(_)
                    | Operacao::MarcarLembrete(_)
                    | Operacao::DesmarcarLembrete(_)
                    | Operacao::MarcarRevisao(_)
                    | Operacao::DesmarcarRevisao(_)
                    | Operacao::DefinirIntervalos(_)
                    | Operacao::CriarCategoriaDeSimulado(..)
                    | Operacao::DefinirCategoriaDeSimulado(..)
                    | Operacao::RemoverCategoriaDeSimulado(_)
                    | Operacao::CriarSimulado(..)
                    | Operacao::DefinirSimulado(..)
                    | Operacao::RemoverSimulado(_)
                    | Operacao::DesfezLote(_)
            )
        })
    }

    /// Por que desfazer o lote não mudaria nada: era de um dia que passou, ou a fila já está assim.
    fn sem_o_que_voltar(&self) -> Impedimento {
        // salvar igual, só com espaços a mais, grava uma edição que não muda nada
        let de_simulado = self.ops().find_map(|op| match op {
            Operacao::DefinirSimulado(..) => Some(Impedimento::SimuladoMudou),
            Operacao::DefinirCategoriaDeSimulado(..) => Some(Impedimento::CategoriaDeSimuladoMudou),
            _ => None,
        });
        if let Some(impedimento) = de_simulado {
            impedimento
        } else if self.so_presas() {
            Impedimento::JaPassou
        } else if self.fora_da_fila() {
            Impedimento::LembreteMudou
        } else {
            Impedimento::AssuntoMudou
        }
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

fn muda_o_plano(op: &Operacao) -> bool {
    matches!(
        op,
        Operacao::DefinirRotinas(_) | Operacao::DefinirDatas { .. }
    )
}

/// As linhas que têm bloco em algum dia.
fn linhas_com_bloco(plano: &Plano) -> BTreeSet<Linha> {
    if plano.rotinas.is_empty() {
        let quantas = motor::blocos_do_comeco(plano).len();
        return (0..=u8::MAX).take(quantas).map(Linha).collect();
    }
    let blocos = plano.rotinas.iter().flat_map(|r| &r.blocos);
    blocos.map(|b| b.linha).collect()
}

/// Um lote que mudou os blocos.
struct Epoca {
    /// A posição dele em `lotes`.
    lote: usize,
    /// Um plano só com os blocos de antes dele.
    antes: Plano,
    /// As linhas dos blocos que ele criou, se está em vigor: antes dele, o número era de outro bloco,
    /// ou de nenhum.
    criadas: BTreeSet<Linha>,
}

/// As épocas, da mais antiga à mais nova. A rotina de cada uma sai das inversas, do lote mais novo ao
/// mais velho.
fn epocas(plano: &Plano, lotes: &[Gravado], desfeitos: &BTreeSet<u64>) -> Vec<Epoca> {
    let mut epocas = Vec::new();
    let mut epoca = Plano {
        blocos: plano.blocos.clone(),
        rotinas: plano.rotinas.clone(),
        ..Plano::default()
    };
    for (i, l) in lotes.iter().enumerate().rev() {
        let muda = |op: &Operacao| {
            matches!(
                op,
                Operacao::DefinirRotinas(_) | Operacao::DefinirPlano { .. }
            )
        };
        if !l.ops().any(muda) {
            continue;
        }
        let depois = linhas_com_bloco(&epoca);
        for (_, inversa) in l.passos.iter().rev() {
            match inversa {
                Operacao::DefinirRotinas(rotinas) => epoca.rotinas.clone_from(rotinas),
                Operacao::DefinirPlano { blocos, .. } => epoca.blocos.clone_from(blocos),
                _ => {}
            }
        }
        let mut criadas = BTreeSet::new();
        if l.desfez().is_none() && !desfeitos.contains(&l.lote) {
            criadas = &depois - &linhas_com_bloco(&epoca);
        }
        epocas.push(Epoca {
            lote: i,
            antes: epoca.clone(),
            criadas,
        });
    }
    epocas.reverse();
    epocas
}

/// De que lote (posição no Histórico) veio cada área de cada categoria de simulado: o número, sozinho,
/// não diz se é a mesma área.
type Origens = BTreeMap<(CategoriaDeSimuladoId, u8), usize>;

/// As origens de logo antes de cada lote que mexe nas categorias de simulado, e as de agora. A área que
/// continua mantém a origem; a que entra num lote comum é nova; e a que um desfazer traz de volta tem a
/// que tinha antes do lote que ele desfez.
fn origens_das_areas(lotes: &[Gravado]) -> (BTreeMap<usize, Origens>, Origens) {
    let mut antes: BTreeMap<usize, Origens> = BTreeMap::new();
    let mut agora = Origens::new();
    for (i, l) in lotes.iter().enumerate() {
        let desfeito = l
            .desfez()
            .and_then(|n| lotes.iter().position(|x| x.lote == n))
            .and_then(|j| antes.get(&j).cloned());
        for op in l.ops() {
            let (id, formato) = match op {
                Operacao::CriarCategoriaDeSimulado(id, c)
                | Operacao::DefinirCategoriaDeSimulado(id, c) => (*id, Some(&c.formato)),
                Operacao::RemoverCategoriaDeSimulado(id) => (*id, None),
                _ => continue,
            };
            antes.entry(i).or_insert_with(|| agora.clone());
            agora.retain(|(categoria, area), _| {
                *categoria != id || formato.is_some_and(|f| f.tem(*area))
            });
            let areas = match formato {
                Some(Formato::Areas(areas)) => areas.iter().map(|a| a.id).collect(),
                Some(Formato::Inteira { .. }) => vec![0],
                None => vec![],
            };
            for area in areas {
                let origem = desfeito.as_ref().and_then(|o| o.get(&(id, area)));
                agora.entry((id, area)).or_insert(*origem.unwrap_or(&i));
            }
        }
    }
    (antes, agora)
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

/// A mesma mudança na grade, sem olhar as datas de "até o fim da fase": mudar as do plano as troca.
fn mesma_mudanca(x: &MudancaNaGrade, y: &MudancaNaGrade) -> bool {
    let sem_datas = |m: &MudancaNaGrade| {
        let mut m = m.clone();
        let (MudancaNaGrade::Celula { ate, .. } | MudancaNaGrade::Troca { ate, .. }) = &mut m;
        if let Ate::FimDaFase { inicio, fim } = ate {
            (*inicio, *fim) = (Date::MIN, Date::MIN);
        }
        m
    };
    sem_datas(x) == sem_datas(y)
}

/// `rotina::inicio_na_celula` de `outra` na célula que `celula` muda.
fn inicio_na_mesma(celula: &MudancaNaGrade, outra: &MudancaNaGrade) -> Option<Date> {
    let MudancaNaGrade::Celula { desde, bloco, .. } = celula else {
        return None;
    };
    rotina::inicio_na_celula(outra, (desde.weekday(), *bloco))
}

/// A matéria tem assunto, lembrete (mesmo apagado) ou bloco, também o que outra mudança cobre, ou é a
/// única do plano.
fn em_uso(plano: &Plano, id: MateriaId) -> bool {
    let dela = Conteudo::Materia(id);
    let mut celulas = plano
        .fases
        .iter()
        .filter_map(|f| f.grade.as_ref())
        .flatten();
    plano.filas.get(&id).is_some_and(|fila| !fila.is_empty())
        || celulas.any(|c| c.conteudo == dela)
        || plano
            .mudancas
            .iter()
            .any(|m| matches!(m, MudancaNaGrade::Celula { conteudo, .. } if *conteudo == dela))
        || plano.lembretes.values().any(|l| l.materia == Some(id))
        || unica(plano, id)
}

/// Os nomes são os da época, os da própria operação.
fn acao_no_simulado(l: &Gravado) -> Option<Acao> {
    let criadas = l
        .ops()
        .filter(|op| matches!(op, Operacao::CriarCategoriaDeSimulado(..)));
    if criadas.count() > 1 {
        return Some(Acao::CriouCategoriasDoEnem);
    }
    l.ops().find_map(|op| match op {
        Operacao::CriarSimulado(_, s) => Some(Acao::RegistrouSimulado {
            prova: s.prova.clone(),
        }),
        Operacao::DefinirSimulado(_, s) => {
            let prova = s.prova.clone();
            Some(if s.apagado.is_some() {
                Acao::ApagouSimulado { prova }
            } else {
                Acao::EditouSimulado { prova }
            })
        }
        Operacao::CriarCategoriaDeSimulado(_, c) => Some(Acao::CriouCategoriaDeSimulado {
            nome: c.nome.clone(),
        }),
        Operacao::DefinirCategoriaDeSimulado(_, c) => {
            let nome = c.nome.clone();
            Some(if c.apagada.is_some() {
                Acao::ApagouCategoriaDeSimulado { nome }
            } else {
                Acao::EditouCategoriaDeSimulado { nome }
            })
        }
        _ => None,
    })
}

fn categoria_do(l: &Lembrete) -> Option<CategoriaId> {
    match l.tipo {
        TipoDeLembrete::Questao => None,
        TipoDeLembrete::Tarefa { categoria, .. } => Some(categoria),
    }
}

fn unica(plano: &Plano, id: MateriaId) -> bool {
    plano.materias_ativas().all(|(m, _)| m == id)
}

/// A mudança é de uma célula, só neste dia.
fn so_no_dia(m: &MudancaNaGrade, dia: Date) -> bool {
    matches!(m, MudancaNaGrade::Celula { desde, ate: Ate::Dia(fim), .. } if (*desde, *fim) == (dia, dia))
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
    fn nova(lote: u64, plano: &Plano) -> Volta {
        Volta {
            ops: vec![Operacao::DesfezLote(lote)],
            depois: plano.clone(),
            numeros: BTreeMap::new(),
            soltas: BTreeSet::new(),
            dourado: None,
        }
    }

    /// Valida e aplica como a gravação faria. O que ela recusaria (também o dado antigo que as
    /// regras de hoje não aceitam) impede o desfazer inteiro.
    fn por(&mut self, op: Operacao) -> Result<(), Impedimento> {
        op.validar(&self.depois)
            .and_then(|()| op.aplicar(&mut self.depois))
            .map_err(|e| match op {
                _ if matches!(e, Erro::NomeDeMateriaRepetido(_)) => {
                    Impedimento::NomeDeMateriaRepetido
                }
                _ if matches!(e, Erro::BlocoInexistente(_)) => Impedimento::BlocosMudaram,
                _ if matches!(e, Erro::NomeDeCategoriaRepetido) => {
                    Impedimento::NomeDeCategoriaRepetido
                }
                _ if matches!(e, Erro::NomeDeCategoriaDeSimuladoRepetido) => {
                    Impedimento::NomeDeCategoriaDeSimuladoRepetido
                }
                _ if matches!(e, Erro::AreaEmUso) => Impedimento::CategoriaDeSimuladoEmUso,
                Operacao::DefinirRotinas(_) => Impedimento::BlocosMudaram,
                Operacao::DefinirDatas { .. } => Impedimento::PlanoMudou,
                Operacao::CriarMateria(..)
                | Operacao::DefinirMateria(..)
                | Operacao::RemoverMateria(_) => Impedimento::MateriaMudou,
                Operacao::DefinirPerfil(_) => Impedimento::PerfilMudou,
                Operacao::DefinirTipoDia { .. } => Impedimento::DiaMudou,
                Operacao::MudarGrade(_)
                | Operacao::DesfazerMudancaNaGrade(_)
                | Operacao::InserirMudancaNaGrade { .. } => Impedimento::GradeMudou,
                Operacao::InserirAssunto { .. }
                | Operacao::RemoverAssunto(_)
                | Operacao::MoverAssunto { .. }
                | Operacao::DefinirAssunto(_) => Impedimento::AssuntoMudou,
                Operacao::CriarCategoria(..)
                | Operacao::DefinirCategoria(..)
                | Operacao::RemoverCategoria(_) => Impedimento::CategoriaMudou,
                Operacao::DesmarcarLembrete(_) => Impedimento::VezDesmarcada,
                Operacao::CriarLembrete(..)
                | Operacao::DefinirLembrete(..)
                | Operacao::RemoverLembrete(_)
                | Operacao::MarcarLembrete(_) => Impedimento::LembreteMudou,
                Operacao::MarcarRevisao(_) | Operacao::DesmarcarRevisao(_) => {
                    Impedimento::RevisaoMudou
                }
                Operacao::DefinirIntervalos(_) => Impedimento::IntervalosMudaram,
                Operacao::CriarCategoriaDeSimulado(..)
                | Operacao::DefinirCategoriaDeSimulado(..)
                | Operacao::RemoverCategoriaDeSimulado(_) => Impedimento::CategoriaDeSimuladoMudou,
                Operacao::CriarSimulado(..)
                | Operacao::DefinirSimulado(..)
                | Operacao::RemoverSimulado(_) => Impedimento::SimuladoMudou,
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
    /// O mesmo, contando também a criação desfeita: o outro saiu, mas as respostas e as linhas
    /// dele ficaram com o número.
    tomados: BTreeMap<AssuntoId, usize>,
    epocas: Vec<Epoca>,
    /// `origens_das_areas`: por posição de lote, as de antes dele; e as de agora.
    areas_antes: BTreeMap<usize, Origens>,
    areas: Origens,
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
        let mut tomados = BTreeMap::new();
        for (i, l) in lotes.iter().enumerate() {
            let troca_o_plano = l.troca_o_plano();
            let mut tirados = BTreeSet::new();
            for op in l.ops() {
                match op {
                    Operacao::CriarAssunto(a) | Operacao::InserirAssunto { assunto: a, .. } => {
                        mexidos.insert(a.id, i);
                        // a troca de matéria tira e põe o mesmo assunto; a importação, outro
                        if l.desfez().is_none() && (troca_o_plano || !tirados.contains(&a.id)) {
                            tomados.insert(a.id, i);
                            if !desfeitos.contains(&l.lote) {
                                criados.insert(a.id, i);
                            }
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
        let epocas = epocas(plano, lotes, &desfeitos);
        let (areas_antes, areas) = origens_das_areas(lotes);
        Registro {
            plano,
            lotes,
            agora,
            desfeitos,
            mexidos,
            criados,
            tomados,
            epocas,
            areas_antes,
            areas,
            comecadas: OnceCell::new(),
            comecados: OnceCell::new(),
        }
    }

    fn comecadas(&self) -> &[Tarefa] {
        self.comecadas.get_or_init(|| {
            let hoje = self.agora.date();
            let blocos = motor::blocos_em(self.plano, hoje);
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
    /// da fila (menos o que está `fora_da_fila`).
    pub fn desfazer(&self, lote: u64) -> Result<Vec<Operacao>, Erro> {
        let (i, l) = self
            .lote(lote)
            .ok_or(Erro::NaoDesfaz(Impedimento::JaDesfeita))?;
        let mut volta = self.montar(i, l).map_err(Erro::NaoDesfaz)?;
        // o lembrete e a revisão não mexem na fila: nada a proteger, nem dia a responder
        if l.fora_da_fila() {
            return Ok(volta.ops);
        }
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
        // a mudança do plano se protege como quando foi feita
        if let Some(op) = volta.ops.iter().find(|op| muda_o_plano(op)) {
            let postas = if matches!(op, Operacao::DefinirRotinas(_)) {
                fila::proteger_comecados(self.plano, &mut volta.depois, self.agora)?
            } else {
                datas::proteger_hoje(self.plano, &mut volta.depois, self.agora)?
            };
            volta.ops.extend(postas);
            return Ok(());
        }
        let mut antes = self.plano.clone();
        for op in &volta.ops {
            match op {
                Operacao::MarcarFeita(_) => op.aplicar(&mut antes)?,
                Operacao::DesmarcarFeita(f) if f.tarefa.dia == hoje => op.aplicar(&mut antes)?,
                _ => {}
            }
        }
        // como em `fila::proteger`: fora disso não há bloco de hoje a segurar
        let tem_hoje = motor::tem_blocos(&antes) && (antes.inicio..=antes.limite).contains(&hoje);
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
                !self.plano.esta_feita(t)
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
                minutos: motor::minutos_em(antes, hoje, bloco),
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

    /// Os blocos como eram logo antes do lote `i`; com `i + 1`, logo depois dele.
    fn epoca(&self, i: usize) -> &Plano {
        let depois = self.epocas.iter().find(|e| e.lote >= i);
        depois.map_or(self.plano, |e| &e.antes)
    }

    /// Do lote `i` em diante, o número da linha passou a ser de outro bloco.
    fn linha_reusada(&self, linha: Linha, i: usize) -> bool {
        let mut depois = self.epocas.iter().filter(|e| e.lote >= i);
        depois.any(|e| e.criadas.contains(&linha))
    }

    /// A posição, no `dia` de `plano`, do bloco que estava em `bloco` na época `i` (`epoca`). A linha
    /// do Histórico grava só a posição, e ela muda com os blocos.
    fn posicao(&self, i: usize, plano: &Plano, dia: Date, bloco: u8) -> Result<u8, Impedimento> {
        let epoca = self.epoca(i);
        // também o bloco que nunca existiu, de dado antigo, fica como está
        if (&epoca.blocos, &epoca.rotinas) == (&plano.blocos, &plano.rotinas) {
            return Ok(bloco);
        }
        motor::linha_em(epoca, dia, bloco)
            .filter(|linha| !self.linha_reusada(*linha, i))
            .and_then(|linha| motor::posicao_em(plano, dia, linha))
            .ok_or(Impedimento::BlocosMudaram)
    }

    /// A presa da época `i`, na posição que o bloco dela tem em `plano`. A gravada sem minutos passa a
    /// guardar os que o bloco tinha, se os blocos mudaram.
    fn presa_em(&self, i: usize, plano: &Plano, a: Agendada) -> Result<Agendada, Impedimento> {
        let bloco = self.posicao(i, plano, a.dia, a.bloco)?;
        let epoca = self.epoca(i);
        let iguais = epoca.rotinas == plano.rotinas;
        let minutos = if iguais {
            a.minutos
        } else {
            motor::minutos_da_agendada(epoca, &a)
        };
        Ok(Agendada {
            bloco,
            minutos,
            ..a
        })
    }

    /// A feita que o lote `i` gravou, como `presa_em`.
    fn feita_em(&self, i: usize, f: Feita) -> Result<Feita, Impedimento> {
        let bloco = self.posicao(i + 1, self.plano, f.tarefa.dia, f.tarefa.bloco)?;
        let epoca = self.epoca(i + 1);
        let iguais = epoca.rotinas == self.plano.rotinas;
        let minutos = if iguais {
            f.minutos
        } else {
            motor::minutos_da_feita(epoca, &f)
        };
        let tarefa = Tarefa { bloco, ..f.tarefa };
        Ok(Feita { tarefa, minutos })
    }

    /// Depois do lote `i`, o número passou a ser de outro assunto.
    fn reusado(&self, id: AssuntoId, i: usize) -> bool {
        self.criados.get(&id).is_some_and(|j| *j > i)
    }

    /// As operações das linhas em vigor depois da linha do lote `i`, sem as que desfazem outra: o
    /// que a pessoa fez depois.
    fn feitas_depois(&self, i: usize) -> impl Iterator<Item = &'a Operacao> {
        self.lotes
            .iter()
            .skip(self.raiz(i) + 1)
            .filter(|l| l.desfez().is_none() && !self.desfeitos.contains(&l.lote))
            .flat_map(Gravado::ops)
    }

    /// Depois do lote `i`, a matéria saiu do plano: a que voltou com o número dela pode ser outra.
    fn materia_saiu(&self, id: MateriaId, i: usize) -> bool {
        self.saiu(&Operacao::RemoverMateria(id), i)
    }

    /// Depois do lote `i`, `remover` tirou do plano uma matéria, uma categoria, um lembrete ou um
    /// simulado.
    fn saiu(&self, remover: &Operacao, i: usize) -> bool {
        self.ops_depois_de(i).any(|op| op == remover)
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
        let mut volta = Volta::nova(l.lote, self.plano);
        // antes de olhar as matérias: as feitas e as presas do lote só acompanham os blocos
        if let Some((op, inversa)) = l.no_plano() {
            self.voltar_plano(&mut volta, i, op, inversa)?;
            self.voltar_o_apoio(&mut volta, i, l)?;
            return Ok(volta);
        }
        if self.de_materia_apagada(i, l) {
            return Err(Impedimento::MateriaApagada);
        }
        self.conferir_assuntos(i, l)?;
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
                    self.voltar_lugar(&mut volta, i, *assunto, *antes_de)?;
                }
                Operacao::DefinirAssunto(a) => {
                    volta.soltar(a.id, |x| x.parte > a.blocos)?;
                    volta.por(inversa.clone())?;
                }
                Operacao::DesmarcarFeita(f) => {
                    self.reabrir(&mut volta, i, self.feita_em(i, *f)?)?;
                }
                Operacao::MarcarFeita(f) => {
                    self.marcar(&mut volta, i, l, self.feita_em(i, *f)?)?;
                }
                Operacao::DefinirTipoDia { dia, .. } => {
                    if self.dia_pode_voltar(i, l, *dia, op)? {
                        volta.por(inversa.clone())?;
                    }
                }
                Operacao::DefinirPerfil(_) => {
                    self.conferir_perfil(i, op)?;
                    volta.por(inversa.clone())?;
                }
                Operacao::CriarMateria(id, _)
                | Operacao::DefinirMateria(id, _)
                | Operacao::RemoverMateria(id) => {
                    self.voltar_materia(&mut volta, i, *id, op, inversa)?;
                }
                Operacao::MarcarAtividade(a) | Operacao::DesmarcarAtividade(a) => {
                    self.voltar_atividade(&mut volta, i, a.clone(), inversa)?;
                }
                Operacao::DefinirPlano { .. } => return Err(Impedimento::CriouOPlano),
                Operacao::CriarCategoria(..)
                | Operacao::DefinirCategoria(..)
                | Operacao::RemoverCategoria(_)
                | Operacao::CriarLembrete(..)
                | Operacao::DefinirLembrete(..)
                | Operacao::RemoverLembrete(_)
                | Operacao::MarcarLembrete(_)
                | Operacao::DesmarcarLembrete(_) => {
                    self.voltar_nos_lembretes(&mut volta, i, op, inversa)?;
                }
                Operacao::MarcarRevisao(_)
                | Operacao::DesmarcarRevisao(_)
                | Operacao::DefinirIntervalos(_) => {
                    self.voltar_nas_revisoes(&mut volta, i, op, inversa)?;
                }
                Operacao::CriarCategoriaDeSimulado(..)
                | Operacao::DefinirCategoriaDeSimulado(..)
                | Operacao::RemoverCategoriaDeSimulado(_)
                | Operacao::CriarSimulado(..)
                | Operacao::DefinirSimulado(..)
                | Operacao::RemoverSimulado(_) => {
                    self.voltar_nos_simulados(&mut volta, i, op, inversa)?;
                }
                // os blocos e as datas já voltaram (`voltar_plano`); a grade e as presas voltam no
                // fim; o dia dourado, com a conclusão; o respondido, não
                Operacao::DefinirRotinas(_)
                | Operacao::DefinirDatas { .. }
                | Operacao::MudarGrade(_)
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
            return Err(l.sem_o_que_voltar());
        }
        Ok(volta)
    }

    /// Devolve o assunto ao lugar dele na fila, antes do vizinho de antes.
    fn voltar_lugar(
        &self,
        volta: &mut Volta,
        i: usize,
        assunto: AssuntoId,
        antes_de: Option<AssuntoId>,
    ) -> Result<(), Impedimento> {
        let materia = no_plano(&volta.depois, assunto).map(|a| a.materia);
        let antes_de = self.vizinho_no_lugar(volta, i, materia, antes_de)?;
        volta.por(Operacao::MoverAssunto { assunto, antes_de })
    }

    /// Recusada se não está como a linha a deixou; marcada, desmarcada e marcada de novo, a primeira
    /// linha vale, como na tarefa feita.
    fn voltar_atividade(
        &self,
        volta: &mut Volta,
        i: usize,
        mut a: AtividadeFeita,
        inversa: &Operacao,
    ) -> Result<(), Impedimento> {
        a.bloco = self.posicao(i + 1, self.plano, a.dia, a.bloco)?;
        volta.por(if matches!(inversa, Operacao::MarcarAtividade(_)) {
            Operacao::MarcarAtividade(a)
        } else {
            Operacao::DesmarcarAtividade(a)
        })
    }

    fn conferir_perfil(&self, i: usize, op: &Operacao) -> Result<(), Impedimento> {
        // mudado de novo para o mesmo, a escolha que vale é a de depois
        let mudou = |op: &Operacao| matches!(op, Operacao::DefinirPerfil(_));
        if *op != Operacao::DefinirPerfil(self.plano.perfil.clone())
            || self.feitas_depois(i).any(mudou)
        {
            return Err(Impedimento::PerfilMudou);
        }
        Ok(())
    }

    /// Desfaz uma resposta ou a desmarcação dela, se o assunto ainda é o mesmo, ou a mudança dos
    /// intervalos, se ninguém os mudou depois.
    fn voltar_nas_revisoes(
        &self,
        volta: &mut Volta,
        i: usize,
        op: &Operacao,
        inversa: &Operacao,
    ) -> Result<(), Impedimento> {
        match inversa {
            Operacao::MarcarRevisao(r) | Operacao::DesmarcarRevisao(r)
                if self.reusado(r.assunto, i) =>
            {
                return Err(Impedimento::RevisaoMudou);
            }
            Operacao::DefinirIntervalos(_) => self.conferir_intervalos(i, op)?,
            _ => {}
        }
        volta.por(inversa.clone())
    }

    fn conferir_intervalos(&self, i: usize, op: &Operacao) -> Result<(), Impedimento> {
        // como em `conferir_perfil`; e os de outro plano não são os que a linha mudou
        let mudou = |op: &Operacao| {
            matches!(
                op,
                Operacao::DefinirIntervalos(_) | Operacao::DefinirPlano { .. }
            )
        };
        if *op != Operacao::DefinirIntervalos(self.plano.intervalos.clone())
            || self.feitas_depois(i).any(mudou)
        {
            return Err(Impedimento::IntervalosMudaram);
        }
        Ok(())
    }

    /// Desfaz a mudança dos blocos, do nome ou das datas do plano, se ninguém a mudou depois e se ela
    /// não mexe no que já aconteceu.
    fn voltar_plano(
        &self,
        volta: &mut Volta,
        i: usize,
        op: &Operacao,
        inversa: &Operacao,
    ) -> Result<(), Impedimento> {
        let hoje = self.agora.date();
        let mudou = |blocos: bool| {
            self.feitas_depois(i).any(|op| match op {
                Operacao::DefinirPlano { .. } => true,
                Operacao::DefinirRotinas(_) => blocos,
                Operacao::DefinirDatas { .. } => !blocos,
                _ => false,
            })
        };
        let ops = match inversa {
            Operacao::DefinirRotinas(rotinas) => {
                if *op != Operacao::DefinirRotinas(self.plano.rotinas.clone()) || mudou(true) {
                    return Err(Impedimento::BlocosMudaram);
                }
                let mexe = horarios::mudam_desde(self.plano, rotinas);
                if mexe.is_some_and(|dia| dia <= hoje) {
                    return Err(Impedimento::JaValendo);
                }
                // só os nomes: nada muda de lugar
                let mexe = mexe.unwrap_or(Date::MAX);
                horarios::levar(self.plano, rotinas.clone(), mexe, self.agora)
                    .map_err(|_| Impedimento::BlocosMudaram)?
            }
            Operacao::DefinirDatas {
                nome,
                inicio,
                limite,
                fases,
                ate,
            } => {
                let deixou = matches!(op, Operacao::DefinirDatas { nome, inicio, limite, fases, .. }
                    if (nome, *inicio, *limite, fases)
                        == (&self.plano.nome, self.plano.inicio, self.plano.limite, &self.plano.fases));
                if !deixou || mudou(false) {
                    return Err(Impedimento::PlanoMudou);
                }
                if self.datas_passaram(*inicio, *limite, fases) {
                    return Err(Impedimento::JaPassou);
                }
                let definir = Operacao::DefinirDatas {
                    nome: nome.clone(),
                    inicio: *inicio,
                    limite: *limite,
                    fases: fases.clone(),
                    ate: self.ate_de_antes(i, fases, ate)?,
                };
                if (*inicio, *limite, fases)
                    == (self.plano.inicio, self.plano.limite, &self.plano.fases)
                {
                    vec![definir]
                } else {
                    datas::com_o_que_sai(self.plano, definir, hoje)
                        .map_err(|_| Impedimento::GradeMudou)?
                }
            }
            _ => return Ok(()),
        };
        ops.into_iter().try_for_each(|op| volta.por(op))
    }

    /// As datas de antes de uma mudança não podem voltar: uma delas já passou, ou o plano ou a reta
    /// final já começou. Só o nome volta sempre.
    fn datas_passaram(&self, inicio: Date, limite: Date, fases: &[Fase]) -> bool {
        let (p, hoje) = (self.plano, self.agora.date());
        if (inicio, limite, fases) == (p.inicio, p.limite, &p.fases[..]) {
            return false;
        }
        // as fases até hoje, e até onde foram
        let comecadas = |fases: &[Fase]| -> Vec<Fase> {
            let fases = fases.iter().filter(|f| f.inicio <= hoje).cloned();
            fases
                .map(|f| Fase {
                    fim: f.fim.min(hoje),
                    ..f
                })
                .collect()
        };
        limite.min(p.limite) < hoje
            || (inicio != p.inicio && (p.inicio <= hoje || inicio < hoje))
            || (p.inicio <= hoje && comecadas(fases) != comecadas(&p.fases))
    }

    /// O `ate` das mudanças na grade que a mudança de datas do lote `i` trocou, como era antes dela,
    /// na posição que cada uma tem agora na lista.
    ///
    /// # Errors
    /// `GradeMudou` se outra mudança segue uma fase que não existe nas `fases` de antes: não se sabe
    /// que fase ela seguiria.
    fn ate_de_antes(
        &self,
        i: usize,
        fases: &[Fase],
        ate: &[(u32, Ate)],
    ) -> Result<Vec<(u32, Ate)>, Impedimento> {
        let onde = self.posicoes_na_grade(i)?;
        let volta: Vec<(u32, Ate)> = ate
            .iter()
            .filter_map(|(posicao, ate)| {
                let agora = onde.get(usize::try_from(*posicao).ok()?)?;
                Some(((*agora)?, ate.clone()))
            })
            .collect();
        let segue = |ate: &Ate, fases: &[Fase]| matches!(ate, Ate::FimDaFase { inicio, .. } if fases.iter().any(|f| f.inicio == *inicio));
        let perdida = (0..).zip(&self.plano.mudancas).any(|(k, m)| {
            let (MudancaNaGrade::Celula { ate, .. } | MudancaNaGrade::Troca { ate, .. }) = m;
            !volta.iter().any(|(j, _)| *j == k)
                && segue(ate, &self.plano.fases)
                && !segue(ate, fases)
        });
        if perdida {
            return Err(Impedimento::GradeMudou);
        }
        Ok(volta)
    }

    /// Para cada mudança na grade que existia quando o lote `i` mudou as datas, a posição dela agora
    /// (`None`: saiu). As operações só dizem a mudança, e a posição anda quando outras entram ou saem:
    /// desfaz a lista, da última operação até aquela.
    fn posicoes_na_grade(&self, i: usize) -> Result<Vec<Option<u32>>, Impedimento> {
        let mut p = Plano {
            mudancas: self.plano.mudancas.clone(),
            ..Plano::default()
        };
        let mut onde: Vec<Option<u32>> = (0..).map(Some).take(p.mudancas.len()).collect();
        let lotes = self.lotes.iter().enumerate().skip(i).rev();
        let passos = lotes.flat_map(|(j, l)| l.passos.iter().rev().map(move |passo| (j, passo)));
        for (j, (op, inversa)) in passos {
            if j == i && matches!(op, Operacao::DefinirDatas { .. }) {
                break;
            }
            let sai = match inversa {
                Operacao::DesfazerMudancaNaGrade(m) => p.mudancas.iter().rposition(|x| x == m),
                _ => None,
            };
            if !matches!(
                inversa,
                Operacao::DesfazerMudancaNaGrade(_)
                    | Operacao::MudarGrade(_)
                    | Operacao::InserirMudancaNaGrade { .. }
                    | Operacao::DefinirDatas { .. }
            ) {
                continue;
            }
            inversa
                .aplicar(&mut p)
                .map_err(|_| Impedimento::GradeMudou)?;
            if let Some(k) = sai {
                onde.remove(k);
            } else if let Some(m) = mudanca_da(inversa)
                // a que entra é sempre a última igual
                && let Some(k) = p.mudancas.iter().rposition(|x| x == m)
            {
                onde.insert(k, None);
            }
        }
        Ok(onde)
    }

    /// O que a mudança dos blocos ou das datas levou junto: os dias de folga e de simulado e as presas
    /// que ela soltou voltam, e o bloco de hoje que ela segurou deixa de ser segurado (a proteção o
    /// segura de novo, se for preciso).
    fn voltar_o_apoio(&self, volta: &mut Volta, i: usize, l: &Gravado) -> Result<(), Impedimento> {
        let hoje = self.agora.date();
        for (op, inversa) in &l.passos {
            match (op, inversa) {
                (Operacao::MudarGrade(m), _)
                    if so_no_dia(m, hoje) && volta.depois.mudancas.contains(m) =>
                {
                    volta.por(Operacao::DesfazerMudancaNaGrade(m.clone()))?;
                }
                (_, Operacao::DefinirTipoDia { dia, tipo })
                    if *tipo != TipoDia::Normal
                        && motor::dia_especial(&volta.depois, *dia).is_none() =>
                {
                    volta.por(inversa.clone())?;
                }
                _ => {}
            }
        }
        self.voltar_presas(volta, i, l)?;
        self.soltar_da_folga(volta)
    }

    /// A linha é de assunto ou de tarefa de uma matéria apagada: a de antes ou a de agora, se o
    /// assunto trocou. As presas só contam na linha que é só delas; nas outras são apoio.
    fn de_materia_apagada(&self, i: usize, l: &Gravado) -> bool {
        let apagada = |id: MateriaId| {
            let materia = self.plano.materias.get(&id);
            materia.is_some_and(|m| m.apagada.is_some())
        };
        let dela = |id: AssuntoId| self.assunto(id, i).is_some_and(|a| apagada(a.materia));
        let mut ops = l.passos.iter().flat_map(|(op, inversa)| [op, inversa]);
        ops.any(|op| match op {
            Operacao::MarcarFeita(f) | Operacao::DesmarcarFeita(f) => dela(f.tarefa.assunto),
            Operacao::RemoverAssunto(id) | Operacao::MoverAssunto { assunto: id, .. } => dela(*id),
            op => assunto_da(op).is_some_and(|a| apagada(a.materia) || dela(a.id)),
        }) || self.presas_da_linha(i, l).iter().any(|parte| dela(parte.0))
    }

    /// Desfaz a criação, a edição ou a exclusão da matéria `id`, se ela continua como `op` a
    /// deixou e ninguém mexeu nela depois.
    fn voltar_materia(
        &self,
        volta: &mut Volta,
        i: usize,
        id: MateriaId,
        op: &Operacao,
        inversa: &Operacao,
    ) -> Result<(), Impedimento> {
        let deixou = match op {
            Operacao::CriarMateria(_, m) | Operacao::DefinirMateria(_, m) => Some(m),
            _ => None,
        };
        // a data não conta: apagada de novo pelo Histórico, ela tem a desse dia
        let resumo = |m: &Materia| {
            let Materia {
                nome,
                icone,
                cor,
                apagada,
            } = m.clone();
            (nome, icone, cor, apagada.is_some())
        };
        let atual = self.plano.materias.get(&id);
        // editada de novo para o mesmo, a escolha que vale é a de depois
        let mexe = |op: &Operacao| matches!(op, Operacao::CriarMateria(x, _) | Operacao::DefinirMateria(x, _) if *x == id);
        if atual.map(resumo) != deixou.map(resumo)
            || self.materia_saiu(id, i)
            || self.feitas_depois(i).any(mexe)
        {
            return Err(Impedimento::MateriaMudou);
        }
        match inversa {
            Operacao::RemoverMateria(_) if em_uso(&volta.depois, id) => {
                Err(Impedimento::MateriaEmUso)
            }
            // apaga de novo, como na Configuração: vale de hoje em diante, e as presas abertas saem
            Operacao::DefinirMateria(_, m) if m.apagada.is_some() => {
                if unica(&volta.depois, id) {
                    return Err(Impedimento::MateriaEmUso);
                }
                let apagada = Some(self.agora.date());
                volta.por(Operacao::DefinirMateria(
                    id,
                    Materia {
                        apagada,
                        ..m.clone()
                    },
                ))?;
                let feitas = motor::feitas(&volta.depois);
                let fila = volta.depois.filas.get(&id).cloned().unwrap_or_default();
                fila.iter().try_for_each(|a| {
                    volta.soltar(a.id, |x| !feitas.contains(&(x.assunto, x.parte)))
                })
            }
            _ => {
                volta.por(inversa.clone())?;
                // os blocos dela voltam, também o de hoje que já começou com outra coisa
                if atual.is_some_and(|m| m.apagada.is_some()) {
                    self.segurar_hoje(volta)?;
                }
                Ok(())
            }
        }
    }

    /// Desfaz uma operação de lembrete ou de categoria.
    fn voltar_nos_lembretes(
        &self,
        volta: &mut Volta,
        i: usize,
        op: &Operacao,
        inversa: &Operacao,
    ) -> Result<(), Impedimento> {
        match inversa {
            Operacao::CriarCategoria(id, _)
            | Operacao::DefinirCategoria(id, _)
            | Operacao::RemoverCategoria(id) => self.voltar_categoria(volta, i, *id, op, inversa),
            Operacao::CriarLembrete(id, _)
            | Operacao::DefinirLembrete(id, _)
            | Operacao::RemoverLembrete(id) => self.voltar_lembrete(volta, i, *id, op, inversa),
            // só a vez conta: o lembrete pode ter sido editado ou apagado depois
            Operacao::MarcarLembrete(f) | Operacao::DesmarcarLembrete(f)
                if self.saiu(&Operacao::RemoverLembrete(f.lembrete), i) =>
            {
                Err(Impedimento::LembreteMudou)
            }
            // refeita, a questão some: não pode ter resposta depois, nem o erro voltar depois dela
            Operacao::MarcarLembrete(f)
                if (self.plano.lembretes.get(&f.lembrete))
                    .is_some_and(|l| l.tipo == TipoDeLembrete::Questao)
                    && (self.plano.lembretes_feitos.iter())
                        .filter(|x| x.lembrete == f.lembrete)
                        .any(|x| {
                            if f.errou {
                                !x.errou && x.vez < f.vez
                            } else {
                                x.vez > f.vez
                            }
                        }) =>
            {
                Err(Impedimento::LembreteMudou)
            }
            _ => volta.por(inversa.clone()),
        }
    }

    /// Desfaz a criação ou a edição da categoria `id`, como `voltar_materia`.
    fn voltar_categoria(
        &self,
        volta: &mut Volta,
        i: usize,
        id: CategoriaId,
        op: &Operacao,
        inversa: &Operacao,
    ) -> Result<(), Impedimento> {
        let deixou = match op {
            Operacao::CriarCategoria(_, c) | Operacao::DefinirCategoria(_, c) => Some(c),
            _ => None,
        };
        let mexe = |op: &Operacao| matches!(op, Operacao::CriarCategoria(x, _) | Operacao::DefinirCategoria(x, _) if *x == id);
        if self.plano.categorias.get(&id) != deixou
            || self.saiu(&Operacao::RemoverCategoria(id), i)
            || self.feitas_depois(i).any(mexe)
        {
            return Err(Impedimento::CategoriaMudou);
        }
        let mut lembretes = volta.depois.lembretes.values();
        if matches!(inversa, Operacao::RemoverCategoria(_))
            && lembretes.any(|l| categoria_do(l) == Some(id))
        {
            return Err(Impedimento::CategoriaEmUso);
        }
        volta.por(inversa.clone())
    }

    /// Desfaz a criação, a edição ou a exclusão do lembrete `id`, se ele continua como `op` o deixou,
    /// ninguém mexeu nele depois, e a matéria e a categoria que ele teria de volta ainda são as mesmas.
    fn voltar_lembrete(
        &self,
        volta: &mut Volta,
        i: usize,
        id: LembreteId,
        op: &Operacao,
        inversa: &Operacao,
    ) -> Result<(), Impedimento> {
        let deixou = match op {
            Operacao::CriarLembrete(_, l) | Operacao::DefinirLembrete(_, l) => Some(l),
            _ => None,
        };
        // a data não conta, como em `voltar_materia`
        let resumo = |l: &Lembrete| Lembrete {
            apagado: l.apagado.map(|_| Date::MIN),
            ..l.clone()
        };
        let atual = self.plano.lembretes.get(&id);
        let mexe = |op: &Operacao| matches!(op, Operacao::CriarLembrete(x, _) | Operacao::DefinirLembrete(x, _) if *x == id);
        if atual.map(resumo) != deixou.map(resumo)
            || self.saiu(&Operacao::RemoverLembrete(id), i)
            || self.feitas_depois(i).any(mexe)
        {
            return Err(Impedimento::LembreteMudou);
        }
        let hoje = Some(self.agora.date());
        let mut novo = match (inversa, atual) {
            (Operacao::CriarLembrete(_, l) | Operacao::DefinirLembrete(_, l), _) => l.clone(),
            // a criação: fica apagado, porque com o número livre uma linha antiga alcançaria o
            // lembrete que o usasse (D16 do plano 12)
            (_, Some(l)) => Lembrete {
                apagado: hoje,
                ..l.clone()
            },
            (_, None) => return Err(Impedimento::LembreteMudou),
        };
        if novo.apagado.is_some() {
            novo.apagado = hoje;
            // também a criação que voltou por outra linha e é desfeita de novo
            let cria = |op: &Operacao| matches!(op, Operacao::CriarLembrete(x, _) if *x == id);
            let criacao = self.lotes.get(self.raiz(i));
            let mut feitos = self.plano.lembretes_feitos.iter();
            if criacao.is_some_and(|l| l.ops().any(cria)) && feitos.any(|f| f.lembrete == id) {
                return Err(Impedimento::LembreteMudou);
            }
        }
        if novo.materia.is_some_and(|m| self.materia_saiu(m, i)) {
            return Err(Impedimento::MateriaSaiu);
        }
        if categoria_do(&novo).is_some_and(|c| self.saiu(&Operacao::RemoverCategoria(c), i)) {
            return Err(Impedimento::CategoriaSaiu);
        }
        volta.por(Operacao::DefinirLembrete(id, novo))
    }

    /// Desfaz uma operação de simulado ou de categoria deles.
    fn voltar_nos_simulados(
        &self,
        volta: &mut Volta,
        i: usize,
        op: &Operacao,
        inversa: &Operacao,
    ) -> Result<(), Impedimento> {
        match inversa {
            Operacao::CriarCategoriaDeSimulado(id, _)
            | Operacao::DefinirCategoriaDeSimulado(id, _)
            | Operacao::RemoverCategoriaDeSimulado(id) => {
                self.voltar_categoria_de_simulado(volta, i, *id, op, inversa)
            }
            Operacao::CriarSimulado(id, _)
            | Operacao::DefinirSimulado(id, _)
            | Operacao::RemoverSimulado(id) => self.voltar_simulado(volta, i, *id, op, inversa),
            _ => Ok(()),
        }
    }

    /// Desfaz a criação, a edição ou a exclusão da categoria `id`, se ela continua como `op` a deixou e
    /// ninguém mexeu nela depois.
    fn voltar_categoria_de_simulado(
        &self,
        volta: &mut Volta,
        i: usize,
        id: CategoriaDeSimuladoId,
        op: &Operacao,
        inversa: &Operacao,
    ) -> Result<(), Impedimento> {
        let deixou = match op {
            Operacao::CriarCategoriaDeSimulado(_, c)
            | Operacao::DefinirCategoriaDeSimulado(_, c) => Some(c),
            _ => None,
        };
        // a data não conta, como em `voltar_materia`
        let resumo = |c: &CategoriaDeSimulado| CategoriaDeSimulado {
            apagada: c.apagada.map(|_| Date::MIN),
            ..c.clone()
        };
        let atual = self.plano.categorias_de_simulado.get(&id);
        let mexe = |op: &Operacao| matches!(op, Operacao::CriarCategoriaDeSimulado(x, _) | Operacao::DefinirCategoriaDeSimulado(x, _) if *x == id);
        if atual.map(resumo) != deixou.map(resumo)
            || self.saiu(&Operacao::RemoverCategoriaDeSimulado(id), i)
            || self.feitas_depois(i).any(mexe)
        {
            return Err(Impedimento::CategoriaDeSimuladoMudou);
        }
        let hoje = Some(self.agora.date());
        let mut nova = match (inversa, atual) {
            (
                Operacao::CriarCategoriaDeSimulado(_, c)
                | Operacao::DefinirCategoriaDeSimulado(_, c),
                _,
            ) => c.clone(),
            // a criação: fica apagada, com o número, como em `voltar_lembrete`
            (_, Some(c)) => CategoriaDeSimulado {
                apagada: hoje,
                ..c.clone()
            },
            (_, None) => return Err(Impedimento::CategoriaDeSimuladoMudou),
        };
        // a área que este desfazer mudaria ou tiraria é a que o lote deixou, e não outra com o número dela
        let areas_de = |c: &CategoriaDeSimulado| match &c.formato {
            Formato::Areas(areas) => areas.clone(),
            Formato::Inteira { .. } => vec![],
        };
        let novas = areas_de(&nova);
        let depois = self.areas_antes.range(i + 1..).next();
        let depois = depois.map_or(&self.areas, |(_, areas)| areas);
        let outra = |a: &Area| depois.get(&(id, a.id)) != self.areas.get(&(id, a.id));
        if atual.is_some_and(|c| areas_de(c).iter().any(|a| !novas.contains(a) && outra(a))) {
            return Err(Impedimento::CategoriaDeSimuladoMudou);
        }
        if nova.apagada.is_some() {
            nova.apagada = hoje;
            // também a criação que voltou por outra linha e é desfeita de novo
            let cria =
                |op: &Operacao| matches!(op, Operacao::CriarCategoriaDeSimulado(x, _) if *x == id);
            let criacao = self.lotes.get(self.raiz(i));
            let mut simulados = volta.depois.simulados.values();
            if criacao.is_some_and(|l| l.ops().any(cria)) && simulados.any(|s| s.categoria == id) {
                return Err(Impedimento::CategoriaDeSimuladoEmUso);
            }
        }
        volta.por(Operacao::DefinirCategoriaDeSimulado(id, nova))
    }

    /// Como `voltar_lembrete`, com o registro `id`: a categoria que ele teria de volta não foi apagada,
    /// e as áreas ainda são as mesmas.
    fn voltar_simulado(
        &self,
        volta: &mut Volta,
        i: usize,
        id: SimuladoId,
        op: &Operacao,
        inversa: &Operacao,
    ) -> Result<(), Impedimento> {
        let deixou = match op {
            Operacao::CriarSimulado(_, s) | Operacao::DefinirSimulado(_, s) => Some(s),
            _ => None,
        };
        let resumo = |s: &Simulado| Simulado {
            apagado: s.apagado.map(|_| Date::MIN),
            ..s.clone()
        };
        let atual = self.plano.simulados.get(&id);
        let mexe = |op: &Operacao| matches!(op, Operacao::CriarSimulado(x, _) | Operacao::DefinirSimulado(x, _) if *x == id);
        if atual.map(resumo) != deixou.map(resumo)
            || self.saiu(&Operacao::RemoverSimulado(id), i)
            || self.feitas_depois(i).any(mexe)
        {
            return Err(Impedimento::SimuladoMudou);
        }
        let hoje = Some(self.agora.date());
        let mut novo = match (inversa, atual) {
            (Operacao::CriarSimulado(_, s) | Operacao::DefinirSimulado(_, s), _) => s.clone(),
            (_, Some(s)) => Simulado {
                apagado: hoje,
                ..s.clone()
            },
            (_, None) => return Err(Impedimento::SimuladoMudou),
        };
        // como o próprio lote a deixa: ele pode trazê-la de volta junto
        let categoria = volta.depois.categorias_de_simulado.get(&novo.categoria);
        if novo.apagado.is_some() {
            novo.apagado = hoje;
        } else if categoria.is_none_or(|c| c.apagada.is_some()) {
            return Err(Impedimento::CategoriaDeSimuladoSaiu);
        }
        // a criação desfeita fica com os acertos de agora, e a área deles não saiu
        let volta_atras = !matches!(inversa, Operacao::RemoverSimulado(_));
        let mut areas = novo.acertos.iter().map(|a| a.area);
        if volta_atras && areas.any(|a| self.area_saiu(volta, novo.categoria, a, i)) {
            return Err(Impedimento::AreaSaiu);
        }
        volta.por(Operacao::DefinirSimulado(id, novo))
    }

    /// Depois do lote `i`, a área saiu da categoria: a que tem o número dela agora pode ser outra. A que
    /// este desfazer já trouxe de volta é a mesma.
    fn area_saiu(
        &self,
        volta: &Volta,
        categoria: CategoriaDeSimuladoId,
        area: u8,
        i: usize,
    ) -> bool {
        let origem = |areas: &Origens| areas.get(&(categoria, area)).copied();
        let antes = self.areas_antes.range(i..).next();
        let antes = antes.map_or(&self.areas, |(_, areas)| areas);
        if let Some(agora) = origem(&self.areas) {
            return origem(antes) != Some(agora);
        }
        let categoria = volta.depois.categorias_de_simulado.get(&categoria);
        !categoria.is_some_and(|c| c.formato.tem(area))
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
            let feitas = self.plano.feitas.iter().map(|f| f.tarefa);
            let dele = feitas.filter(|t| t.assunto == *id);
            let ultima = dele.map(|t| t.parte).max().unwrap_or(0);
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
    /// foi de outro.
    fn devolver(
        &self,
        volta: &mut Volta,
        i: usize,
        assunto: &Assunto,
        antes_de: Option<AssuntoId>,
    ) -> Result<(), Impedimento> {
        // a matéria que saiu e voltou (outro plano importado) não é a mesma
        if self.materia_saiu(assunto.materia, i) {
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
        let tomado = self.tomados.get(&assunto.id).is_some_and(|j| *j > i);
        if tomado || no_plano(&volta.depois, assunto.id).is_some() {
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
    fn reabrir(&self, volta: &mut Volta, i: usize, f: Feita) -> Result<(), Impedimento> {
        let t = f.tarefa;
        if self.reusado(t.assunto, i) {
            return Err(Impedimento::TarefaMudou);
        }
        volta.por(Operacao::DesmarcarFeita(f))?;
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
        feita: Feita,
    ) -> Result<(), Impedimento> {
        let t = feita.tarefa;
        let parte = (t.assunto, t.parte);
        let existe = no_plano(&volta.depois, t.assunto).is_some_and(|a| t.parte <= a.blocos);
        if !existe
            || self.reusado(t.assunto, i)
            || motor::feitas(&volta.depois).contains(&parte)
            || presa(&volta.depois, parte).is_some_and(|a| a.dia != t.dia)
        {
            return Err(Impedimento::TarefaMudou);
        }
        volta.por(Operacao::MarcarFeita(feita))?;
        let era_dourado = l
            .ops()
            .any(|op| *op == Operacao::DesmarcarDiaCompleto(t.dia));
        // outra tarefa do dia reaberta depois: ele já não está completo. A que o mesmo lote marca de
        // novo só foi com o bloco dela para outra posição (`horarios`)
        let marca = |l: &Gravado, x: &Tarefa| {
            l.ops().any(|op| {
                matches!(op, Operacao::MarcarFeita(y)
                    if (y.tarefa.dia, y.tarefa.assunto, y.tarefa.parte) == (x.dia, x.assunto, x.parte))
            })
        };
        let mut depois = self.lotes.iter().skip(i + 1);
        let outra_aberta = depois.any(|l| {
            !self.desfeitos.contains(&l.lote)
                && l.ops().any(|op| {
                    matches!(op, Operacao::DesmarcarFeita(x)
                        if x.tarefa.dia == t.dia && !marca(l, &x.tarefa))
                })
        });
        if era_dourado && !outra_aberta && !volta.depois.dias_completos.contains(&t.dia) {
            volta.dourado = Some(t.dia);
        }
        Ok(())
    }

    /// O tipo de `dia`, que `op` definiu, pode voltar; `false` se o dia já passou e fica como
    /// está (só um dos dois de uma troca).
    fn dia_pode_voltar(
        &self,
        i: usize,
        l: &Gravado,
        dia: Date,
        op: &Operacao,
    ) -> Result<bool, Impedimento> {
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
        // só o dia normal fica fora das datas: a mudança delas tira os outros
        if datas::sai(self.plano, dia, self.agora.date()) && self.datas_mudaram(i) {
            return Err(Impedimento::PlanoMudou);
        }
        if matches!(op, Operacao::DefinirTipoDia { tipo, .. } if *tipo == atual) {
            Ok(true)
        } else {
            Err(Impedimento::DiaMudou)
        }
    }

    fn datas_mudaram(&self, i: usize) -> bool {
        self.ops_depois_de(i)
            .any(|op| matches!(op, Operacao::DefinirDatas { .. }))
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
        // na volta de uma matéria apagada, a grade é só o que segurou os blocos daquele dia
        let de_materia = |op: &Operacao| matches!(op, Operacao::DefinirMateria(..));
        if mudou && saldos.is_empty() && !l.ops().any(de_materia) {
            return Err(motivo);
        }
        for (m, saldo, posicao) in saldos {
            // a mesma célula pode entrar duas vezes igual no lote, por cima de duas mais antigas
            for _ in 0..saldo.unsigned_abs() {
                self.voltar_mudanca(volta, i, m, (saldo < 0).then_some(posicao))?;
            }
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
                if fim == hoje
                    && motor::posicao_em(self.plano, hoje, *bloco)
                        .is_some_and(|b| self.blocos_comecados().contains(&b)) =>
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
            let blocos = motor::blocos_em(self.plano, hoje);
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
    /// O que volta à matéria que estava apagada fica com ela se nada entraria: a parte feita nele
    /// ainda o ocupa, ou ele não recebe assunto. Segurá-lo como Livre gastaria o tempo livre.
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
        let planejadas = motor::planejados(self.plano, hoje, &motor::presas(self.plano));
        for &bloco in self.blocos_comecados() {
            let era = conteudo(self.plano, bloco);
            let fica = conteudo(&volta.depois, bloco);
            let nada_entra = matches!(fica, Conteudo::Materia(m)
                if self.plano.materias.get(&m).is_some_and(|m| m.apagada.is_some())
                    && (!motor::recebe_assunto(&volta.depois, hoje, bloco, m)
                        || planejadas.iter().any(|((a, _), b)| *b == bloco
                            && no_plano(self.plano, *a).is_some_and(|a| a.materia == m))));
            // a tarefa da matéria que sai deixa o bloco, mesmo começado
            let saiu = matches!(era, Conteudo::Materia(m)
                if volta.depois.materias.get(&m).is_some_and(|m| m.apagada.is_some()));
            if fica != era
                && !nada_entra
                && !saiu
                && let Some(linha) = motor::linha_em(self.plano, hoje, bloco)
            {
                volta.por(Operacao::MudarGrade(MudancaNaGrade::Celula {
                    desde: hoje,
                    ate: Ate::Dia(hoje),
                    bloco: linha,
                    conteudo: era,
                }))?;
            }
        }
        Ok(())
    }

    /// O lugar da mudança `m`, da linha `raiz`, que volta para a lista: o que teria se nunca
    /// tivesse saído, porque a posição gravada anda quando outras entram ou saem. A da Grade
    /// semanal (`da_rotina`) entra como em `rotina::trocar_celula`, só que sem contar as mais
    /// novas; a do Calendário, no fim, mas antes das mais novas que ficam por cima dela.
    fn lugar(
        &self,
        lista: &[MudancaNaGrade],
        raiz: usize,
        m: &MudancaNaGrade,
        da_rotina: bool,
    ) -> usize {
        // as mudanças em vigor na ordem em que foram feitas: a linha e se é da Grade semanal. Num
        // lote que desfez outro, a inserida é a que voltou, e conta na linha dela
        let vivas: Vec<(&MudancaNaGrade, usize, bool)> = self
            .lotes
            .iter()
            .enumerate()
            .filter(|(_, l)| !self.desfeitos.contains(&l.lote))
            .flat_map(|(j, l)| l.ops().map(move |op| (j, l, op)))
            .filter_map(|(j, l, op)| match op {
                Operacao::MudarGrade(x) => Some((x, j, false)),
                Operacao::InserirMudancaNaGrade { mudanca: x, .. } if l.desfez().is_none() => {
                    Some((x, j, true))
                }
                _ => None,
            })
            .collect();
        // as iguais estão na lista na ordem das linhas delas
        let mais_nova = |k: usize, x: &MudancaNaGrade| {
            let iguais = lista.iter().take(k).filter(|y| mesma_mudanca(y, x)).count();
            let mut dela = vivas.iter().filter(|v| mesma_mudanca(v.0, x));
            dela.nth(iguais).filter(|v| v.1 > raiz)
        };
        if let (true, MudancaNaGrade::Celula { desde, .. }) = (da_rotina, m) {
            // o que começa mais tarde fica por cima: a linha pôs outra igual logo depois dele
            let por_baixo = lista.iter().enumerate().rev().find(|(k, x)| {
                inicio_na_mesma(m, x).is_some_and(|inicio| inicio <= *desde)
                    && mais_nova(*k, x).is_none()
            });
            return por_baixo.map_or(0, |(k, _)| k + 1);
        }
        // as mais novas que mexem com `m` ficam por cima. De uma linha da Grade semanal que pôs a
        // célula em mais de um ponto, basta o último que já vale quando ela e `m` começam; a troca
        // de dias fica abaixo de todos, porque leva o que está debaixo dela para o outro dia
        let mut lugar = lista.len();
        let mut entradas: BTreeMap<usize, Vec<(usize, Date)>> = BTreeMap::new();
        for (k, x) in lista.iter().enumerate() {
            match (mais_nova(k, x), m, x) {
                (Some((_, _, true)), _, _) if inicio_na_mesma(x, m).is_none() => {}
                (
                    Some((_, linha, true)),
                    MudancaNaGrade::Celula { .. },
                    MudancaNaGrade::Celula { desde, .. },
                ) => entradas.entry(*linha).or_default().push((k, *desde)),
                (Some(_), _, _) => lugar = lugar.min(k),
                (None, _, _) => {}
            }
        }
        if let MudancaNaGrade::Celula { desde, .. } = m {
            for da_linha in entradas.values() {
                let comeca = da_linha.iter().map(|e| e.1.max(*desde)).min();
                let ultima = da_linha.iter().rfind(|e| Some(e.1) <= comeca);
                lugar = lugar.min(ultima.map_or(lugar, |e| e.0));
            }
        }
        lugar
    }

    /// Tira da grade a mudança `m` da linha ou, com `posicao`, a põe de volta (`lugar`; ali, se a
    /// linha não é a que a gravou). As iguais que linhas posteriores gravaram ficam no lugar delas:
    /// as operações só alcançam a última igual, então elas saem e voltam. Na Grade semanal elas
    /// impedem: a escolha foi feita de novo, e tirar a primeira não mudaria nada.
    fn voltar_mudanca(
        &self,
        volta: &mut Volta,
        i: usize,
        m: &MudancaNaGrade,
        posicao: Option<u32>,
    ) -> Result<(), Impedimento> {
        if let MudancaNaGrade::Celula {
            conteudo: Conteudo::Materia(id),
            ..
        } = m
            && posicao.is_some()
        {
            // a matéria saiu do plano, e o número dela pode ser de outra
            if self.materia_saiu(*id, i) {
                return Err(Impedimento::MateriaMudou);
            }
            // como `rotina::mudar`, que não põe a apagada na grade
            let materia = volta.depois.materias.get(id);
            if materia.is_some_and(|m| m.apagada.is_some()) {
                return Err(Impedimento::MateriaApagada);
            }
        }
        // o número da linha dela passou para um bloco novo
        if let MudancaNaGrade::Celula { bloco, .. } = m
            && posicao.is_some()
            && self.linha_reusada(*bloco, i + 1)
        {
            return Err(Impedimento::BlocosMudaram);
        }
        let raiz = self.raiz(i);
        let gravou = self
            .lotes
            .get(raiz)
            .and_then(|l| l.ops().find(|op| mudanca_da(op) == Some(m)));
        let da_rotina = matches!(gravou, Some(Operacao::InserirMudancaNaGrade { .. }));
        let posteriores = self
            .feitas_depois(i)
            .filter(|op| mudanca_da(op) == Some(m))
            .count();
        // na Grade semanal vale a célula: a escolha feita de novo pode começar em outro dia
        let de_novo = |op: &Operacao| {
            mudanca_da(op).is_some_and(|x| {
                let conteudo = |m: &MudancaNaGrade| match m {
                    MudancaNaGrade::Celula { conteudo, .. } => Some(conteudo.clone()),
                    MudancaNaGrade::Troca { .. } => None,
                };
                inicio_na_mesma(m, x).is_some() && conteudo(m) == conteudo(x)
            })
        };
        if da_rotina && self.feitas_depois(i).any(de_novo) {
            return Err(Impedimento::GradeMudou);
        }
        let posicao = posicao.map(|p| {
            if gravou.is_none() {
                return p;
            }
            let lugar = self.lugar(&volta.depois.mudancas, raiz, m, da_rotina);
            u32::try_from(lugar).unwrap_or(u32::MAX)
        });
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

    /// As partes que a pessoa prendeu ou soltou, se a linha é só isso: sem as que a proteção
    /// prendeu ao desfazer outra linha.
    fn presas_da_linha(&self, i: usize, l: &Gravado) -> BTreeSet<Parte> {
        if !l.so_presas() {
            return BTreeSet::new();
        }
        let raiz = self.lotes.get(self.raiz(i)).unwrap_or(l);
        raiz.presas().into_keys().collect()
    }

    /// Prende e solta de volta. Se a linha é só isso, o que mudou depois impede; nas outras, a
    /// presa que mudou depois fica como está. A que voltaria a um dia que passou, ou que virou
    /// simulado ou folga, volta para a fila.
    fn voltar_presas(&self, volta: &mut Volta, i: usize, l: &Gravado) -> Result<(), Impedimento> {
        let hoje = self.agora.date();
        let presas = l.presas();
        let da_linha = self.presas_da_linha(i, l);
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
            let ativa = |id| {
                let materia = volta.depois.materias.get(&id);
                materia.is_none_or(|m| m.apagada.is_none())
            };
            let aberta = no_plano(&volta.depois, id)
                .is_some_and(|a| parte.1 <= a.blocos && ativa(a.materia))
                && !motor::feitas(&volta.depois).contains(&(id, parte.1));
            // nas posições de agora: os blocos podem ter mudado desde a linha, ou voltar com ela
            let como_deixou = deixou.map(|a| self.presa_em(i + 1, &volta.depois, a));
            let antes = antes.map(|a| self.presa_em(i, &volta.depois, a));
            let atual = presa(&volta.depois, (id, parte.1));
            let ficou = match (deixou, &como_deixou, atual) {
                (None, _, None) => true,
                // a presa sem minutos ganha os do bloco quando muda de posição
                (Some(era), Some(Ok(a)), Some(x)) => {
                    (a.dia, a.bloco) == (x.dia, x.bloco)
                        && (x.minutos == era.minutos || x.minutos == a.minutos)
                }
                _ => false,
            };
            if reusado || !aberta || !ficou {
                if propria {
                    return Err(match como_deixou {
                        Some(Err(motivo)) if !reusado && aberta => motivo,
                        _ => Impedimento::TarefaMudou,
                    });
                }
                continue;
            }
            // sem o bloco dela, a que a pessoa prendeu não tem onde voltar; a de apoio fica na fila
            let antes = match antes {
                Some(Err(motivo)) if propria => return Err(motivo),
                antes => antes.and_then(Result::ok),
            };
            if let Some(a) = atual {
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
                if self.datas_mudaram(i) && datas::sai(&volta.depois, a.dia, hoje) {
                    if propria {
                        return Err(Impedimento::PlanoMudou);
                    }
                    continue;
                }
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

    /// O nome de agora do bloco; se ele não está em nenhuma rotina, ou se a linha já é de outro, o
    /// que tinha no lote `i`.
    fn nome_do_bloco(&self, linha: Linha, i: usize) -> Option<String> {
        let atual = motor::nome_da_linha(self.plano, linha);
        atual
            .filter(|_| !self.linha_reusada(linha, i + 1))
            .or_else(|| motor::nome_da_linha(self.epoca(i + 1), linha))
    }

    /// O nome de agora da matéria de uma linha; se ela saiu, o gravado até o lote `i`.
    fn materia(&self, id: MateriaId, i: usize) -> String {
        let gravada = || {
            let passos = self.lotes.iter().take(i + 1).rev();
            passos
                .flat_map(|l| l.passos.iter().rev())
                .flat_map(|(op, inversa)| [op, inversa])
                .find_map(|op| match op {
                    Operacao::CriarMateria(x, m) | Operacao::DefinirMateria(x, m) if *x == id => {
                        Some(m)
                    }
                    _ => None,
                })
        };
        let atual = self.plano.materias.get(&id);
        atual
            .filter(|_| !self.materia_saiu(id, i))
            .or_else(gravada)
            .map_or_else(String::new, |m| m.nome.clone())
    }

    /// O nome da matéria, se o conteúdo é uma.
    fn materia_do(&self, conteudo: &Conteudo, i: usize) -> Option<String> {
        match conteudo {
            Conteudo::Materia(id) => Some(self.materia(*id, i)),
            _ => None,
        }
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

    /// O assunto de uma linha como está agora; se ele saiu, ou se o número já é de outro, o
    /// gravado.
    fn assunto(&self, id: AssuntoId, i: usize) -> Option<&Assunto> {
        no_plano(self.plano, id)
            .filter(|_| !self.reusado(id, i))
            .or_else(|| self.gravado(id, i))
    }

    fn nome(&self, id: AssuntoId, i: usize) -> String {
        self.assunto(id, i)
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
            .or_else(|| self.acao_na_rotina(i, l))
            .or_else(|| self.acao_no_dia(i, l))
            .or_else(|| self.acao_no_lembrete(i, l))
            .or_else(|| self.acao_na_revisao(i, l))
            .or_else(|| acao_no_simulado(l))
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
                    materia: self.materia(a.materia, i),
                });
            }
            [a, ..] => {
                return Some(Acao::ImportouAssuntos {
                    quantos: u32::try_from(criados.len()).unwrap_or(u32::MAX),
                    materia: self.materia(a.materia, i),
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
                materia: assunto.map_or_else(String::new, |a| self.materia(a.materia, i)),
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
                materia: self.materia(a.materia, i),
            });
        }
        l.passos.iter().find_map(|(op, inversa)| match op {
            Operacao::RemoverAssunto(_) => assunto_da(inversa).map(|a| Acao::ApagouAssunto {
                nome: a.nome.clone(),
                materia: self.materia(a.materia, i),
            }),
            _ => None,
        })
    }

    /// O que veio da Configuração. A Grade semanal grava a mudança com a posição, e o Calendário,
    /// no fim da lista (`MudarGrade`).
    fn acao_na_rotina(&self, i: usize, l: &Gravado) -> Option<Acao> {
        let celulas: Vec<(Weekday, Linha, &Conteudo)> = l
            .ops()
            .filter_map(|op| match op {
                Operacao::InserirMudancaNaGrade {
                    mudanca:
                        MudancaNaGrade::Celula {
                            desde,
                            ate: Ate::Sempre,
                            bloco,
                            conteudo,
                        },
                    ..
                } => Some((desde.weekday(), *bloco, conteudo)),
                _ => None,
            })
            .collect();
        match celulas.as_slice() {
            [] => {}
            // uma célula só, também quando ela entrou em mais de um ponto da lista
            [(dia, bloco, conteudo), outras @ ..]
                if outras.iter().all(|c| (c.0, c.1) == (*dia, *bloco)) =>
            {
                return Some(Acao::MudouRotina {
                    dia: *dia,
                    bloco: self.nome_do_bloco(*bloco, i).unwrap_or_default(),
                    conteudo: (*conteudo).clone(),
                    materia: self.materia_do(conteudo, i),
                });
            }
            [(_, _, conteudo), ..] => {
                let dias = celulas.iter().map(|c| c.0.to_monday_zero_offset());
                let dias = dias.collect::<BTreeSet<_>>().len();
                return Some(Acao::PosNaGrade {
                    conteudo: (*conteudo).clone(),
                    materia: self.materia_do(conteudo, i),
                    dias: u32::try_from(dias).unwrap_or(u32::MAX),
                });
            }
        }
        l.passos.iter().find_map(|(op, inversa)| match op {
            Operacao::CriarMateria(_, m) => Some(Acao::CriouMateria {
                nome: m.nome.clone(),
            }),
            Operacao::DefinirMateria(_, m) if m.apagada.is_some() => Some(Acao::ApagouMateria {
                nome: m.nome.clone(),
            }),
            Operacao::DefinirMateria(_, m) => Some(Acao::EditouMateria {
                nome: m.nome.clone(),
            }),
            Operacao::DefinirPerfil(_) => Some(Acao::MudouPerfil),
            // antes de `acao_no_dia`: as presas que vão no lote são apoio
            Operacao::DefinirRotinas(_) => Some(Acao::MudouBlocos),
            Operacao::DefinirDatas {
                inicio,
                limite,
                fases,
                ..
            } => {
                let datas = matches!(inversa, Operacao::DefinirDatas { inicio: i, limite: l, fases: f, .. }
                    if (i, l, f) != (inicio, limite, fases));
                Some(if datas {
                    Acao::MudouDatas
                } else {
                    Acao::MudouNomeDoPlano
                })
            }
            _ => None,
        })
    }

    fn acao_no_dia(&self, i: usize, l: &Gravado) -> Option<Acao> {
        let mut dia = None;
        let mut respondeu = None;
        let mut presa = None;
        for op in l.ops() {
            match op {
                Operacao::MarcarFeita(f) => {
                    let nome = self.nome(f.tarefa.assunto, i);
                    return Some(Acao::Concluiu { nome });
                }
                Operacao::DesmarcarFeita(f) => {
                    let nome = self.nome(f.tarefa.assunto, i);
                    return Some(Acao::Desmarcou { nome });
                }
                Operacao::MarcarAtividade(a) => {
                    let nome = a.nome.clone();
                    return Some(Acao::FezAtividade { nome });
                }
                Operacao::DesmarcarAtividade(a) => {
                    let nome = a.nome.clone();
                    return Some(Acao::DesmarcouAtividade { nome });
                }
                // a grade abre o lote da troca de dias, antes das presas e dos tipos; depois do tipo,
                // é o Livre de `fila::segurar_acabados`
                Operacao::MudarGrade(m) if dia.is_none() => return Some(self.mudou_grade(m, i)),
                Operacao::DefinirTipoDia { dia: d, tipo } if dia.is_none() => {
                    dia = Some(Acao::MudouDia {
                        dia: *d,
                        tipo: *tipo,
                        livre: !motor::dia_de_estudo(self.plano, *d),
                    });
                }
                Operacao::DefinirDiaResolvido(_) => respondeu = Some(Acao::RespondeuOntem),
                // a marca de `dia_livre::Montagem::lote`: nos outros lotes, o dia respondido vem no fim
                Operacao::Agendar(a) | Operacao::Desagendar(a) if respondeu.is_some() => {
                    return Some(Acao::PlanejouDia { dia: a.dia });
                }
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

    /// Os textos são os da época: os da própria operação ou, na vez marcada, os gravados até ali.
    fn acao_no_lembrete(&self, i: usize, l: &Gravado) -> Option<Acao> {
        l.ops().find_map(|op| match op {
            Operacao::CriarLembrete(_, l) => Some(Acao::CriouLembrete {
                texto: l.texto.clone(),
                questao: l.tipo == TipoDeLembrete::Questao,
            }),
            Operacao::DefinirLembrete(_, l) => {
                let texto = l.texto.clone();
                Some(if l.apagado.is_some() {
                    Acao::ApagouLembrete { texto }
                } else {
                    Acao::EditouLembrete { texto }
                })
            }
            Operacao::MarcarLembrete(f) => {
                let l = self.lembrete_gravado(f.lembrete, i)?;
                Some(Acao::ConcluiuLembrete {
                    texto: l.texto.clone(),
                    questao: l.tipo == TipoDeLembrete::Questao,
                    errou: f.errou,
                })
            }
            Operacao::DesmarcarLembrete(f) => {
                let texto = self.lembrete_gravado(f.lembrete, i)?.texto.clone();
                Some(Acao::DesmarcouLembrete { texto })
            }
            Operacao::CriarCategoria(_, c) => Some(Acao::CriouCategoria {
                nome: c.nome.clone(),
            }),
            Operacao::DefinirCategoria(_, c) => Some(Acao::EditouCategoria {
                nome: c.nome.clone(),
            }),
            _ => None,
        })
    }

    fn acao_na_revisao(&self, i: usize, l: &Gravado) -> Option<Acao> {
        l.ops().find_map(|op| match op {
            Operacao::MarcarRevisao(r) => Some(Acao::RespondeuRevisao {
                nome: self.nome(r.assunto, i),
                resposta: r.resposta,
            }),
            Operacao::DesmarcarRevisao(r) => Some(Acao::DesmarcouRevisao {
                nome: self.nome(r.assunto, i),
            }),
            Operacao::DefinirIntervalos(dias) => Some(Acao::MudouIntervalos {
                intervalos: dias.as_deref().unwrap_or(&INTERVALOS_PADRAO).to_vec(),
            }),
            _ => None,
        })
    }

    /// O lembrete como as operações até o lote `i` o deixaram.
    fn lembrete_gravado(&self, id: LembreteId, i: usize) -> Option<&'a Lembrete> {
        let passos = self.lotes.iter().take(i + 1).rev();
        passos
            .flat_map(|l| l.passos.iter().rev())
            .find_map(|(op, _)| match op {
                Operacao::CriarLembrete(x, l) | Operacao::DefinirLembrete(x, l) if *x == id => {
                    Some(l)
                }
                _ => None,
            })
    }

    fn mudou_grade(&self, m: &MudancaNaGrade, i: usize) -> Acao {
        let (materia, bloco) = match m {
            MudancaNaGrade::Celula {
                bloco, conteudo, ..
            } => (self.materia_do(conteudo, i), self.nome_do_bloco(*bloco, i)),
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

#[cfg(test)]
mod testes {
    use super::*;
    use crate::modelo::{Bloco, BlocoDaRotina, RotinaDoPlano};
    use jiff::civil::{date, time};

    type R = Result<(), Box<dyn std::error::Error>>;

    const SEG: Date = date(2027, 1, 4);
    const QUIMICA: Conteudo = Conteudo::Materia(MateriaId(3));

    /// Desde hoje, um bloco novo antes da Manhã: a Manhã é a posição 1, e a Tarde, a 2.
    fn plano() -> Result<Plano, Box<dyn std::error::Error>> {
        let mut p: Plano = serde_json::from_str(include_str!("../tests/fixtures/semana.json"))?;
        p.dia_resolvido = Some(date(2027, 1, 3));
        let mut blocos: Vec<BlocoDaRotina> = (0..)
            .zip(&p.blocos)
            .map(|(i, b)| BlocoDaRotina {
                linha: Linha(i),
                bloco: b.clone(),
                cortado: None,
            })
            .collect();
        let madrugada = Bloco {
            nome: "Madrugada".into(),
            inicio: time(4, 0, 0, 0),
            fim: time(5, 0, 0, 0),
        };
        blocos.insert(
            0,
            BlocoDaRotina {
                linha: Linha(3),
                bloco: madrugada,
                cortado: None,
            },
        );
        p.rotinas = vec![RotinaDoPlano {
            desde: SEG,
            blocos,
            dias_ativos: p.dias_ativos.clone(),
            tempo_livre_minutos_semana: 0,
        }];
        Ok(p)
    }

    /// Os lotes, aplicados em `p`, como o banco os gravaria.
    fn gravar(p: &mut Plano, lotes: Vec<Vec<Operacao>>) -> Result<Vec<Gravado>, Erro> {
        let mut gravados = Vec::new();
        for (lote, ops) in (1..).zip(lotes) {
            let mut passos = Vec::new();
            for op in ops {
                op.validar(p)?;
                let inversa = op.inversa(p);
                op.aplicar(p)?;
                passos.push((op, inversa));
            }
            gravados.push(Gravado {
                lote,
                autor: Autor::Pessoa,
                quando: String::new(),
                passos,
            });
        }
        Ok(gravados)
    }

    fn trocar(linha: u8, ate: Ate, conteudo: Conteudo) -> Vec<Operacao> {
        vec![Operacao::MudarGrade(MudancaNaGrade::Celula {
            desde: SEG,
            ate,
            bloco: Linha(linha),
            conteudo,
        })]
    }

    /// O último lote não conta: é o Desfazer de sempre.
    fn outro() -> Vec<Operacao> {
        vec![Operacao::DefinirPerfil(crate::modelo::Perfil {
            nome: "Ana".into(),
            aniversario: None,
        })]
    }

    /// Às 15:00, a troca só de hoje na Tarde não volta (o bloco começou), e a da Noite volta: a
    /// posição da Noite era a de um bloco que ainda não começou, e a linha da Tarde, a da Manhã.
    #[test]
    fn a_troca_de_hoje_olha_o_bloco_da_linha() -> R {
        let mut p = plano()?;
        let hoje = || Ate::Dia(SEG);
        let lotes = gravar(
            &mut p,
            vec![
                trocar(1, hoje(), QUIMICA),
                trocar(2, hoje(), QUIMICA),
                outro(),
            ],
        )?;
        let linhas = Registro::novo(&p, &lotes, SEG.at(15, 0, 0, 0)).linhas(3);
        let impedimentos: Vec<_> = linhas.iter().map(|l| l.impedimento).collect();
        assert_eq!(impedimentos, [None, None, Some(Impedimento::BlocoComecou)]);
        let nomes: Vec<Option<&str>> = linhas
            .iter()
            .map(|l| match &l.acao {
                Acao::MudouGrade { bloco, .. } => bloco.as_deref(),
                _ => None,
            })
            .collect();
        assert_eq!(nomes, [None, Some("Noite"), Some("Tarde")]);
        Ok(())
    }

    /// Desfazer a troca sem fim da Tarde, às 15:00: hoje ela fica como está, presa na linha dela.
    #[test]
    fn segura_o_bloco_de_hoje_na_linha_dele() -> R {
        let mut p = plano()?;
        let lotes = gravar(&mut p, vec![trocar(1, Ate::Sempre, QUIMICA), outro()])?;
        let ops = Registro::novo(&p, &lotes, SEG.at(15, 0, 0, 0)).desfazer(1)?;
        let so_hoje = trocar(1, Ate::Dia(SEG), QUIMICA);
        assert!(ops.contains(&so_hoje[0]), "{ops:?}");
        Ok(())
    }

    /// As presas do lote não dão nome à mudança dos blocos; hoje, ela já está valendo.
    #[test]
    fn a_mudanca_dos_blocos_que_ja_vale() -> R {
        let mut p = plano()?;
        let mut rotinas = p.rotinas.clone();
        rotinas[0].blocos.pop();
        let presa = Operacao::Agendar(Agendada {
            assunto: AssuntoId(1001),
            parte: 1,
            dia: SEG,
            bloco: 1,
            minutos: 60,
        });
        let lotes = gravar(
            &mut p,
            vec![vec![Operacao::DefinirRotinas(rotinas), presa], outro()],
        )?;
        let registro = Registro::novo(&p, &lotes, SEG.at(5, 0, 0, 0));
        let linha = &registro.linhas(2)[1];
        assert_eq!(linha.acao, Acao::MudouBlocos);
        assert_eq!(linha.impedimento, Some(Impedimento::JaValendo));
        assert!(matches!(
            registro.desfazer(1),
            Err(Erro::NaoDesfaz(Impedimento::JaValendo))
        ));
        Ok(())
    }

    /// O nome é o da linha, também o de um bloco que saiu.
    #[test]
    fn nome_do_bloco_que_saiu() -> R {
        let mut p = plano()?;
        let mut sem_noite = p.rotinas[0].clone();
        sem_noite.desde = date(2027, 1, 5);
        sem_noite.blocos.pop();
        sem_noite.blocos[0].bloco.nome = "Cedo".into();
        p.rotinas.push(sem_noite);
        let nome = |p: &Plano, linha| motor::nome_da_linha(p, Linha(linha));
        assert_eq!(nome(&p, 2).as_deref(), Some("Noite"));
        assert_eq!(nome(&p, 3).as_deref(), Some("Cedo"));
        // só nos blocos do começo do plano
        p.rotinas.remove(0);
        assert_eq!(nome(&p, 2).as_deref(), Some("Noite"));
        assert_eq!(nome(&p, 9), None);
        Ok(())
    }
}
