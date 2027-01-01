//! "Estudar neste dia": o que a pessoa escolhe para um dia livre (Plano 8). O efeito mostrado e o
//! lote gravado saem da mesma função, `Montagem::com_efeito`.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};

use jiff::civil::{Date, DateTime};
use serde::{Deserialize, Serialize};

use crate::banco::Erro;
use crate::fila::{self, EfeitoNaFila};
use crate::modelo::{Agendada, AssuntoId, Bloco, MateriaId, Plano, Tarefa};
use crate::motor::{self, EventoRelevante};
use crate::ontem;
use crate::operacoes::Operacao;
use crate::semana;

/// O que a pessoa pôs num bloco do dia; sem `assunto`, ela o esvaziou. O bloco que não vem fica
/// como está.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct Escolha {
    /// A posição no dia, e não a linha da grade.
    pub bloco: u8,
    pub assunto: Option<AssuntoId>,
}

/// O que a janela mostra.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct DiaLivre {
    pub dia: Date,
    /// O evento contra o qual o efeito e o `atrasada` são medidos.
    pub evento: EventoRelevante,
    pub blocos: Vec<BlocoDoDiaLivre>,
    /// Primeiro as que não terminam a tempo; só as que têm o que oferecer.
    pub materias: Vec<MateriaParaODia>,
    /// Vazio também com `ontem_sem_resposta`.
    pub efeitos: Vec<EfeitoNaFila>,
    /// As escolhas que valem mudam alguma coisa.
    pub muda: bool,
    /// Os blocos cuja escolha não vale mais e saiu da conta.
    pub cairam: Vec<u8>,
    /// Aplicar mexeria no que o "Ficou de ontem" ainda vai perguntar.
    pub ontem_sem_resposta: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct BlocoDoDiaLivre {
    pub bloco: Bloco,
    pub estado: EstadoDoBloco,
    /// Com as escolhas; mais de uma só no `Travado` (o "Ficou de ontem" as pôs ali).
    pub tarefas: Vec<ParteDoAssunto>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub enum EstadoDoBloco {
    Aberto,
    /// De hoje, e já terminou.
    JaAcabou,
    /// Tem tarefa feita ou mais de uma tarefa, ou já começou com tarefa.
    Travado,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct MateriaParaODia {
    pub materia: MateriaId,
    pub nome: String,
    /// Sem as escolhas; `None` se não termina.
    pub termina: Option<Date>,
    /// Não termina, ou só depois do evento.
    pub atrasada: bool,
    /// A próxima parte de cada assunto que ainda pode entrar no dia, na ordem da fila.
    pub assuntos: Vec<ParteDoAssunto>,
}

/// Uma parte de um assunto e o dia em que ela está.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct ParteDoAssunto {
    pub assunto: AssuntoId,
    pub nome: String,
    pub materia: MateriaId,
    pub parte: u8,
    pub partes: u8,
    /// `None` se não tem data, ou se já era deste dia.
    pub quando: Option<Date>,
}

/// Uma parte de um assunto.
type Parte = (AssuntoId, u8);

/// Cada parte e o dia em que ela está; `None` sem data.
type Datas = BTreeMap<Parte, Option<Date>>;

/// O que fica em cada bloco aberto, e o dia de onde veio; `None` também na que já era do dia.
type Postas = BTreeMap<u8, (Parte, Option<Date>)>;

fn parte_de(a: &Agendada) -> Parte {
    (a.assunto, a.parte)
}

/// `dia` é livre e recebe tarefas: de hoje até a data limite, em fase de Conteúdo, sem folga nem
/// simulado, e fora dos dias de estudo depois das trocas.
///
/// # Errors
/// `DiaPassado` ou `DiaNaoTrocavel`.
pub(crate) fn conferir(plano: &Plano, dia: Date, hoje: Date) -> Result<(), Erro> {
    if dia < hoje {
        return Err(Erro::DiaPassado(dia));
    }
    if (plano.inicio..=plano.limite).contains(&dia)
        // o banco do Plano 1 não tem blocos gravados, e o `Agendar` os exige
        && motor::tem_blocos(plano)
        && semana::em_conteudo(plano, dia)
        && motor::dia_especial(plano, dia).is_none()
        && !motor::dia_de_estudo(plano, dia)
    {
        Ok(())
    } else {
        Err(Erro::DiaNaoTrocavel(dia))
    }
}

/// O dia como está no plano, antes das escolhas.
struct Montagem<'a> {
    plano: &'a Plano,
    dia: Date,
    agora: DateTime,
    blocos: Cow<'a, [Bloco]>,
    estados: Vec<EstadoDoBloco>,
    tarefas: Vec<Tarefa>,
    /// As presas dos blocos abertos: só elas podem sair ou mudar de bloco.
    presas: Vec<Agendada>,
}

impl<'a> Montagem<'a> {
    fn abrir(plano: &'a Plano, dia: Date, agora: DateTime) -> Result<Self, Erro> {
        conferir(plano, dia, agora.date())?;
        let blocos = motor::blocos_em(plano, dia);
        let mut tarefas = motor::encaixar(plano, agora.date()).tarefas;
        tarefas.retain(|t| t.dia == dia);
        let estado = |(i, b): (u8, &Bloco)| {
            if dia == agora.date() && b.fim <= agora.time() {
                return EstadoDoBloco::JaAcabou;
            }
            let comecou = motor::bloco_de_hoje_comecou(dia, b, agora);
            let mut nele = tarefas.iter().filter(|t| t.bloco == i);
            match (nele.next(), nele.next()) {
                (None, _) => EstadoDoBloco::Aberto,
                (Some(t), None) if !comecou && !plano.esta_feita(t) => EstadoDoBloco::Aberto,
                _ => EstadoDoBloco::Travado,
            }
        };
        let estados: Vec<_> = (0..).zip(blocos.iter()).map(estado).collect();
        let presas = plano.agendadas.iter().copied().filter(|a| {
            estados.get(usize::from(a.bloco)) == Some(&EstadoDoBloco::Aberto)
                // a de assunto que não existe mais, ou de matéria apagada, não aparece
                && tarefas.contains(&Tarefa {
                    dia: a.dia,
                    bloco: a.bloco,
                    assunto: a.assunto,
                    parte: a.parte,
                })
        });
        let presas = presas.collect();
        Ok(Montagem {
            plano,
            dia,
            agora,
            blocos,
            estados,
            tarefas,
            presas,
        })
    }

    /// Os blocos abertos de cada assunto, com as escolhas por cima do que já estava no dia.
    fn blocos_por_assunto(
        &self,
        escolhas: &[Escolha],
    ) -> Result<BTreeMap<AssuntoId, Vec<u8>>, Erro> {
        let presas = self.presas.iter().map(|a| (a.bloco, a.assunto));
        let mut nos_blocos: BTreeMap<u8, AssuntoId> = presas.collect();
        for e in escolhas {
            match self.estados.get(usize::from(e.bloco)) {
                Some(EstadoDoBloco::Aberto) => {}
                Some(EstadoDoBloco::JaAcabou) => return Err(Erro::BlocoJaAcabou(e.bloco)),
                Some(EstadoDoBloco::Travado) => return Err(Erro::EscolhaNaoVale(e.bloco)),
                None => return Err(Erro::BlocoInexistente(e.bloco)),
            }
            match e.assunto {
                Some(a) => nos_blocos.insert(e.bloco, a),
                None => nos_blocos.remove(&e.bloco),
            };
        }
        let mut por_assunto: BTreeMap<AssuntoId, Vec<u8>> = BTreeMap::new();
        for (bloco, a) in nos_blocos {
            por_assunto.entry(a).or_default().push(bloco);
        }
        Ok(por_assunto)
    }

    /// As partes do assunto que já estão no dia, por bloco.
    fn presas_de(&self, assunto: AssuntoId) -> BTreeMap<u8, Parte> {
        let presas = self.presas.iter().filter(|a| a.assunto == assunto);
        presas.map(|a| (a.bloco, parte_de(a))).collect()
    }

    /// A parte que vai em cada bloco aberto, e as que ainda podem entrar no dia. Cada assunto fica
    /// com as partes que já eram do dia e completa com as próximas, em ordem.
    fn distribuir(&self, escolhas: &[Escolha]) -> Result<(Postas, Datas), Erro> {
        let por_assunto = self.blocos_por_assunto(escolhas)?;
        let mut ficam: BTreeSet<Parte> = BTreeSet::new();
        for (a, blocos) in &por_assunto {
            let presas: BTreeSet<Parte> = self.presas_de(*a).into_values().collect();
            ficam.extend(presas.into_iter().take(blocos.len()));
        }
        let mut sobram = self.ofertas(&ficam);
        let mut postas = Postas::new();
        for (a, blocos) in por_assunto {
            let estavam = self.presas_de(a);
            // nos mesmos blocos, cada parte fica no seu, mesmo fora de ordem
            if estavam.keys().eq(&blocos) {
                postas.extend(estavam.into_iter().map(|(bloco, p)| (bloco, (p, None))));
                continue;
            }
            let do_assunto = (a, 0)..=(a, u8::MAX);
            let ja_no_dia = ficam.range(do_assunto.clone());
            let mut partes: Datas = ja_no_dia.map(|p| (*p, None)).collect();
            let faltam = blocos.len() - partes.len();
            let novas = sobram.range(do_assunto).take(faltam);
            partes.extend(novas.map(|(p, quando)| (*p, *quando)));
            if partes.len() < blocos.len() {
                return Err(Erro::EscolhaNaoVale(self.ultimo_posto(a, &blocos)));
            }
            sobram.retain(|p, _| !partes.contains_key(p));
            postas.extend(blocos.into_iter().zip(partes));
        }
        Ok((postas, sobram))
    }

    /// Dos `blocos` do assunto, o último em que a pessoa o pôs: ele sai, e não o que já estava.
    fn ultimo_posto(&self, assunto: AssuntoId, blocos: &[u8]) -> u8 {
        let estavam = self.presas_de(assunto);
        let mut do_fim = blocos.iter().rev().copied();
        // sempre há um: as partes dos que já estavam no dia não faltam
        do_fim
            .find(|b| !estavam.contains_key(b))
            .unwrap_or_default()
    }

    /// As partes que podem entrar no dia, com as presas que não `ficam` já de volta na fila: as
    /// planejadas para depois dele, ou sem data. A que saiu do dia continua, mesmo que na fila caia
    /// antes.
    fn ofertas(&self, ficam: &BTreeSet<Parte>) -> Datas {
        let saem = self.presas.iter().map(parte_de);
        let saem: BTreeSet<Parte> = saem.filter(|p| !ficam.contains(p)).collect();
        let mut base = self.plano.clone();
        base.agendadas.retain(|a| !saem.contains(&parte_de(a)));
        let tarefas = motor::encaixar(&base, self.agora.date()).tarefas;
        let dias: BTreeMap<Parte, Date> = tarefas
            .iter()
            .map(|t| ((t.assunto, t.parte), t.dia))
            .collect();
        let feitas = motor::feitas(self.plano);
        self.plano
            .materias_ativas()
            .filter_map(|(m, _)| self.plano.filas.get(&m))
            .flatten()
            .flat_map(|a| (1..=a.blocos).map(move |parte| (a.id, parte)))
            .filter(|p| !feitas.contains(p))
            .map(|p| (p, dias.get(&p).copied()))
            .filter(|(p, quando)| saem.contains(p) || quando.is_none_or(|d| d > self.dia))
            .collect()
    }

    /// As operações que deixam o dia com as `postas`; nenhuma se ele já está assim.
    fn lote(&self, postas: &Postas) -> Vec<Operacao> {
        let posta = |a: &Agendada| postas.get(&a.bloco).is_some_and(|(p, _)| *p == parte_de(a));
        let estava = |bloco: u8, parte: Parte| {
            let mut presas = self.presas.iter();
            presas.any(|a| (a.bloco, parte_de(a)) == (bloco, parte))
        };
        let saem = self.presas.iter().filter(|a| !posta(a));
        let mut do_dia: Vec<Operacao> = saem.map(|a| Operacao::Desagendar(*a)).collect();
        let entram = postas.iter().filter(|(b, (p, _))| !estava(**b, *p));
        do_dia.extend(entram.map(|(bloco, ((assunto, parte), _))| {
            Operacao::Agendar(Agendada {
                assunto: *assunto,
                parte: *parte,
                dia: self.dia,
                bloco: *bloco,
                minutos: motor::minutos_em(self.plano, self.dia, *bloco),
            })
        }));
        if do_dia.is_empty() {
            return do_dia;
        }
        // a que estava presa em outro dia sai de lá
        let de_outro_dia = self.plano.agendadas.iter().filter(|a| {
            !self.presas.contains(a) && postas.values().any(|(p, _)| *p == parte_de(a))
        });
        let mut ops: Vec<Operacao> = de_outro_dia.map(|a| Operacao::Desagendar(*a)).collect();
        // logo antes das operações do dia, mesmo sem nada a responder: é por esta ordem que o
        // Histórico distingue este lote do "Ficou de ontem" (`Registro::acao_no_dia`)
        ops.push(
            ontem::dias_sem_aberta(self.plano, self.agora)
                .unwrap_or(Operacao::DefinirDiaResolvido(self.plano.dia_resolvido)),
        );
        ops.extend(do_dia);
        ops
    }

    /// O lote com a proteção do dia em andamento, e o efeito dele.
    fn com_efeito(
        &self,
        mut ops: Vec<Operacao>,
    ) -> Result<(Vec<Operacao>, Vec<EfeitoNaFila>), Erro> {
        let assuntos = motor::assuntos(self.plano);
        let mexidas: BTreeSet<MateriaId> = ops
            .iter()
            .filter_map(|op| match op {
                Operacao::Agendar(a) | Operacao::Desagendar(a) => assuntos.get(&a.assunto),
                _ => None,
            })
            .map(|a| a.materia)
            .collect();
        let mexidas: Vec<MateriaId> = mexidas.into_iter().collect();
        // como `Banco::aplicar_montando`: cada operação valida no estado deixado pela anterior
        let mut depois = self.plano.clone();
        for op in &ops {
            op.validar(&depois)?;
            op.aplicar(&mut depois)?;
        }
        ops.extend(fila::proteger(self.plano, &mut depois, self.agora)?);
        let efeitos = fila::efeitos(self.plano, &depois, &mexidas, self.agora.date());
        Ok((ops, efeitos))
    }

    /// Os blocos do dia, com as `postas` nos abertos.
    fn com_postas(&self, postas: &Postas) -> Vec<BlocoDoDiaLivre> {
        (0..)
            .zip(self.blocos.iter().zip(&self.estados))
            .map(|(i, (bloco, estado))| BlocoDoDiaLivre {
                bloco: bloco.clone(),
                estado: *estado,
                tarefas: if *estado == EstadoDoBloco::Aberto {
                    let posta = postas.get(&i).into_iter();
                    posta.filter_map(|(p, d)| self.descrever(*p, *d)).collect()
                } else {
                    let nele = self.tarefas.iter().filter(|t| t.bloco == i);
                    nele.filter_map(|t| self.descrever((t.assunto, t.parte), None))
                        .collect()
                },
            })
            .collect()
    }

    /// As matérias com o que ainda pode entrar no dia, as que não terminam a tempo primeiro.
    fn materias(&self, ofertas: &Datas) -> Vec<MateriaParaODia> {
        let hoje = self.agora.date();
        let ultimo = motor::ultimo_dia_com_assunto(self.plano, hoje);
        let terminam = fila::quando_terminam(self.plano, hoje);
        let proxima = |a: AssuntoId| {
            let (p, quando) = ofertas.range((a, 0)..=(a, u8::MAX)).next()?;
            self.descrever(*p, *quando)
        };
        let mut materias: Vec<MateriaParaODia> = self
            .plano
            .materias_ativas()
            .map(|(id, m)| {
                let termina = terminam.get(&id).copied();
                let abertos = fila::abertos(self.plano, id).into_iter();
                MateriaParaODia {
                    materia: id,
                    nome: m.nome.clone(),
                    termina,
                    atrasada: termina.is_none_or(|d| d > ultimo),
                    assuntos: abertos.filter_map(proxima).collect(),
                }
            })
            .filter(|m| !m.assuntos.is_empty())
            .collect();
        materias.sort_by_key(|m| !m.atrasada);
        materias
    }

    fn descrever(&self, (id, parte): Parte, quando: Option<Date>) -> Option<ParteDoAssunto> {
        let mut assuntos = self.plano.filas.values().flatten();
        let a = assuntos.find(|a| a.id == id)?;
        Some(ParteDoAssunto {
            assunto: id,
            nome: a.nome.clone(),
            materia: a.materia,
            parte,
            partes: a.blocos,
            quando,
        })
    }
}

/// A janela com as escolhas de agora. A escolha que não vale mais não é erro: vai para `cairam`.
///
/// # Errors
/// `DiaPassado` ou `DiaNaoTrocavel`, se o dia não abre.
pub fn ler(
    plano: &Plano,
    dia: Date,
    escolhas: &[Escolha],
    agora: DateTime,
) -> Result<DiaLivre, Erro> {
    let aberto = Montagem::abrir(plano, dia, agora)?;
    let mut valem = escolhas.to_vec();
    let mut cairam = Vec::new();
    // cada volta tira uma escolha
    let (postas, ofertas) = loop {
        match aberto.distribuir(&valem) {
            Err(Erro::BlocoInexistente(b) | Erro::BlocoJaAcabou(b) | Erro::EscolhaNaoVale(b))
                if valem.iter().any(|e| e.bloco == b) =>
            {
                valem.retain(|e| e.bloco != b);
                cairam.push(b);
            }
            outro => break outro?,
        }
    };
    let ops = aberto.lote(&postas);
    let muda = !ops.is_empty();
    let (efeitos, ontem_sem_resposta) = match aberto.com_efeito(ops) {
        Err(Erro::OntemSemResposta) => (Vec::new(), true),
        outro => (outro?.1, false),
    };
    Ok(DiaLivre {
        dia,
        evento: motor::proximo_evento(plano, agora.date()).0,
        blocos: aberto.com_postas(&postas),
        materias: aberto.materias(&ofertas),
        efeitos,
        muda,
        cairam,
        ontem_sem_resposta,
    })
}

/// O lote das escolhas e o efeito dele.
///
/// # Errors
/// Os de `ler`; `BlocoInexistente`, `BlocoJaAcabou` ou `EscolhaNaoVale`, com o bloco, na escolha
/// que não vale; `LoteVazio` se nada mudaria; `OntemSemResposta`.
pub fn mudar(
    plano: &Plano,
    dia: Date,
    escolhas: &[Escolha],
    agora: DateTime,
) -> Result<(Vec<Operacao>, Vec<EfeitoNaFila>), Erro> {
    let aberto = Montagem::abrir(plano, dia, agora)?;
    let ops = aberto.lote(&aberto.distribuir(escolhas)?.0);
    if ops.is_empty() {
        return Err(Erro::LoteVazio);
    }
    aberto.com_efeito(ops)
}
