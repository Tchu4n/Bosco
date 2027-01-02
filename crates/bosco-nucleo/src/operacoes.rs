//! Toda mudança no plano é uma operação com inversa (`docs/sistema/operacoes-desfazer-ia.md`).

use std::collections::{BTreeMap, BTreeSet};
use std::mem::discriminant;
use std::ops::RangeInclusive;

use serde::{Deserialize, Serialize};

use crate::banco::Erro;
use jiff::civil::{Date, DateTime, Weekday};

use crate::modelo::{
    Acerto, Agendada, Assunto, AssuntoId, Ate, AtividadeFeita, Bloco, Categoria,
    CategoriaDeSimulado, CategoriaDeSimuladoId, CategoriaId, Conteudo, DiaEspecial, Estado, Fase,
    Feita, Formato, Lembrete, LembreteFeito, LembreteId, Linha, Materia, MateriaId, MudancaNaGrade,
    Perfil, Plano, Repeticao, RevisaoRespondida, RotinaDoPlano, Simulado, SimuladoId, Tarefa,
    TipoAssunto, TipoDeLembrete, TipoDia,
};
use crate::modelos::{self, Modelo};
use crate::motor;
use crate::ontem;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Operacao {
    /// Só para ler, desfazer e refazer o histórico gravado até a versão 5 do banco (a fila em
    /// ordem de número). Nada novo a grava: é `InserirAssunto`.
    CriarAssunto(Assunto),
    /// Põe o assunto na fila da matéria dele, antes de `antes_de`; sem vizinho, no fim.
    InserirAssunto {
        assunto: Assunto,
        antes_de: Option<AssuntoId>,
    },
    /// A inversa de `InserirAssunto`; a dela guarda o vizinho seguinte de agora.
    RemoverAssunto(AssuntoId),
    /// Muda o assunto de lugar na fila da própria matéria; a inversa é o vizinho de antes.
    MoverAssunto {
        assunto: AssuntoId,
        antes_de: Option<AssuntoId>,
    },
    /// Troca nome, blocos e tipo do assunto com esse id, na mesma matéria; a inversa é o de antes.
    DefinirAssunto(Assunto),
    /// Recusada se a tarefa já está feita, com quaisquer minutos.
    MarcarFeita(Feita),
    /// A inversa de `MarcarFeita`. Acha a feita só pela tarefa; a inversa dela leva os minutos que
    /// estavam guardados.
    DesmarcarFeita(Feita),
    CriarMateria(MateriaId, Materia),
    /// Troca o nome, o ícone, a cor e a data em que foi apagada; a inversa é a matéria de antes.
    /// Serve para editar e para apagar.
    DefinirMateria(MateriaId, Materia),
    /// Só a inversa de `CriarMateria` e a troca de plano: apagar é `DefinirMateria`. Os assuntos
    /// da matéria ficam.
    RemoverMateria(MateriaId),
    /// Nome, datas, blocos, dias de estudo, fases (com a grade) e tempo livre do plano; a
    /// inversa é o valor de antes. Os campos que o Plano 1 não tinha leem com o padrão.
    DefinirPlano {
        #[serde(default)]
        nome: String,
        inicio: Date,
        limite: Date,
        fases: Vec<Fase>,
        #[serde(default)]
        blocos: Vec<Bloco>,
        #[serde(default, with = "crate::modelo::dias_iso")]
        dias_ativos: Vec<Weekday>,
        #[serde(default)]
        tempo_livre_minutos_semana: u16,
    },
    /// A lista inteira de `Plano::rotinas`; a inversa é a de antes.
    DefinirRotinas(Vec<RotinaDoPlano>),
    /// O nome, as datas e as fases do plano. `ate` troca o fim das mudanças da grade que seguem uma
    /// fase que mudou de início ou saiu, pela posição delas na lista. A inversa são os valores de
    /// antes, nas mesmas posições.
    DefinirDatas {
        nome: String,
        inicio: Date,
        limite: Date,
        fases: Vec<Fase>,
        ate: Vec<(u32, Ate)>,
    },
    /// Nome e aniversário da pessoa; a inversa é o perfil de antes.
    DefinirPerfil(Perfil),
    /// Prende uma parte de assunto a um dia e bloco; sai do fluxo da fila.
    Agendar(Agendada),
    /// A inversa de `Agendar`.
    Desagendar(Agendada),
    /// Dourar o dia no calendário.
    MarcarDiaCompleto(Date),
    /// A inversa de `MarcarDiaCompleto`.
    DesmarcarDiaCompleto(Date),
    /// O último dia respondido no "Ficou de ontem"; a inversa é o valor de antes.
    DefinirDiaResolvido(Option<Date>),
    /// Grava uma mudança na grade, no fim da lista (vale a última).
    MudarGrade(MudancaNaGrade),
    /// A inversa de `MudarGrade`: tira a última mudança igual.
    DesfazerMudancaNaGrade(MudancaNaGrade),
    /// A inversa de `DesfazerMudancaNaGrade`: devolve a mudança à posição que tinha na lista (no
    /// fim, se a lista encolheu). Com uma igual mais adiante, entra logo depois dela, e não em
    /// `posicao`: a inversa tira a última igual, e tiraria a outra.
    InserirMudancaNaGrade {
        mudanca: MudancaNaGrade,
        posicao: u32,
    },
    /// O tipo do dia; `Normal` tira o dia da lista. A inversa volta o tipo que o dia tinha.
    DefinirTipoDia {
        dia: Date,
        tipo: TipoDia,
    },
    MarcarAtividade(AtividadeFeita),
    /// A inversa de `MarcarAtividade`.
    DesmarcarAtividade(AtividadeFeita),
    CriarCategoria(CategoriaId, Categoria),
    /// Troca o nome e o ícone; a inversa é a categoria de antes.
    DefinirCategoria(CategoriaId, Categoria),
    /// Só a inversa de `CriarCategoria` e a troca de plano.
    RemoverCategoria(CategoriaId),
    CriarLembrete(LembreteId, Lembrete),
    /// Troca o lembrete inteiro, também a data em que foi apagado; a inversa é o de antes. Serve
    /// para editar e para apagar.
    DefinirLembrete(LembreteId, Lembrete),
    /// Só a inversa de `CriarLembrete` e a troca de plano: apagar é `DefinirLembrete`. Recusada se há
    /// vez feita dele.
    RemoverLembrete(LembreteId),
    /// Recusada se essa vez já foi marcada.
    MarcarLembrete(LembreteFeito),
    /// A inversa de `MarcarLembrete`.
    DesmarcarLembrete(LembreteFeito),
    /// Recusada se o assunto já tem resposta nesse dia, qualquer que seja.
    MarcarRevisao(RevisaoRespondida),
    /// A inversa de `MarcarRevisao`.
    DesmarcarRevisao(RevisaoRespondida),
    /// Os intervalos das revisões, em dias; `None` é o padrão. A inversa são os de antes.
    DefinirIntervalos(Option<Vec<u16>>),
    CriarCategoriaDeSimulado(CategoriaDeSimuladoId, CategoriaDeSimulado),
    /// Troca a categoria inteira, também a data em que foi apagada; a inversa é a de antes. Serve para
    /// editar e para apagar.
    DefinirCategoriaDeSimulado(CategoriaDeSimuladoId, CategoriaDeSimulado),
    /// Só a inversa de `CriarCategoriaDeSimulado` e a troca de plano: apagar é
    /// `DefinirCategoriaDeSimulado`. Recusada se há registro dela.
    RemoverCategoriaDeSimulado(CategoriaDeSimuladoId),
    CriarSimulado(SimuladoId, Simulado),
    /// Como `DefinirCategoriaDeSimulado`, com o registro, na mesma categoria.
    DefinirSimulado(SimuladoId, Simulado),
    /// Só a inversa de `CriarSimulado` e a troca de plano: apagar é `DefinirSimulado`.
    RemoverSimulado(SimuladoId),
    /// Marca que este lote desfez, pelo Histórico, o lote desse número. Não muda o plano.
    DesfezLote(u64),
}

/// Limite do nome da matéria e da atividade fixa, em caracteres (`docs/sistema/modelo-de-dados.md`).
pub(crate) const NOME_MATERIA: usize = 24;

/// Limite do nome da categoria de lembrete, em caracteres.
const NOME_CATEGORIA: usize = 24;

/// Limites do lembrete, em caracteres (D8 do plano 12).
const TEXTO_LEMBRETE: usize = 120;
const REFERENCIA: usize = 200;

/// Limites dos simulados e das categorias deles (D5 do plano 14); os dos nomes, em caracteres.
const NOME_CATEGORIA_DE_SIMULADO: usize = 40;
const NOME_AREA: usize = 24;
const AREAS: usize = 10;
pub(crate) const PROVA: usize = 60;
const QUESTOES: RangeInclusive<u16> = 1..=1000;
const MINUTOS_DO_SIMULADO: RangeInclusive<u16> = 1..=1440;
const PRIMEIRO_SIMULADO: Date = jiff::civil::date(2000, 1, 1);

/// Quantos intervalos de revisão a pessoa pode ter.
const INTERVALOS: usize = 6;

/// A maior data limite de um plano: um ano digitado errado (9999) travaria a previsão por segundos.
pub(crate) const LIMITE_MAXIMO: Date = jiff::civil::date(2150, 12, 31);

/// Limite do nome da pessoa, em caracteres.
const NOME_PESSOA: usize = 40;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub enum Autor {
    Pessoa,
    IaMcp,
}

/// Um passo do histórico: desfeito e refeito de uma vez.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lote {
    /// Ignorado na entrada: `Banco::aplicar` dá o próximo número e o devolve.
    pub id: u64,
    pub autor: Autor,
    pub operacoes: Vec<Operacao>,
}

impl Operacao {
    /// A operação que, aplicada depois desta, volta a `antes`. Se esta for recusada por
    /// `aplicar`, a inversa não é usada (o lote inteiro é recusado).
    #[must_use]
    pub fn inversa(&self, antes: &Estado) -> Operacao {
        match self {
            Operacao::CriarAssunto(a) | Operacao::InserirAssunto { assunto: a, .. } => {
                Operacao::RemoverAssunto(a.id)
            }
            Operacao::RemoverAssunto(id) => na_fila(antes, *id).map_or_else(
                || self.clone(),
                |(a, antes_de)| Operacao::InserirAssunto {
                    assunto: a.clone(),
                    antes_de,
                },
            ),
            Operacao::MoverAssunto { assunto, .. } => na_fila(antes, *assunto).map_or_else(
                || self.clone(),
                |(_, antes_de)| Operacao::MoverAssunto {
                    assunto: *assunto,
                    antes_de,
                },
            ),
            Operacao::DefinirAssunto(a) => na_fila(antes, a.id).map_or_else(
                || self.clone(),
                |(a, _)| Operacao::DefinirAssunto(a.clone()),
            ),
            Operacao::MarcarFeita(f) => Operacao::DesmarcarFeita(*f),
            Operacao::DesmarcarFeita(f) => {
                let mut feitas = antes.feitas.iter();
                let guardada = feitas.find(|x| x.tarefa == f.tarefa);
                Operacao::MarcarFeita(*guardada.unwrap_or(f))
            }
            Operacao::CriarMateria(id, _) => Operacao::RemoverMateria(*id),
            Operacao::DefinirMateria(id, _) => antes.materias.get(id).map_or_else(
                || self.clone(),
                |m| Operacao::DefinirMateria(*id, m.clone()),
            ),
            Operacao::RemoverMateria(id) => antes
                .materias
                .get(id)
                .map_or_else(|| self.clone(), |m| Operacao::CriarMateria(*id, m.clone())),
            Operacao::DefinirPlano { .. } => definir_plano_de(antes),
            Operacao::DefinirRotinas(_) => Operacao::DefinirRotinas(antes.rotinas.clone()),
            Operacao::DefinirDatas { ate, .. } => Operacao::DefinirDatas {
                nome: antes.nome.clone(),
                inicio: antes.inicio,
                limite: antes.limite,
                fases: antes.fases.clone(),
                ate: ate_de_antes(ate, antes),
            },
            Operacao::DefinirPerfil(_) => Operacao::DefinirPerfil(antes.perfil.clone()),
            Operacao::Agendar(a) => Operacao::Desagendar(*a),
            Operacao::Desagendar(a) => Operacao::Agendar(*a),
            Operacao::MarcarDiaCompleto(d) => Operacao::DesmarcarDiaCompleto(*d),
            Operacao::DesmarcarDiaCompleto(d) => Operacao::MarcarDiaCompleto(*d),
            Operacao::DefinirDiaResolvido(_) => Operacao::DefinirDiaResolvido(antes.dia_resolvido),
            Operacao::MudarGrade(m) | Operacao::InserirMudancaNaGrade { mudanca: m, .. } => {
                Operacao::DesfazerMudancaNaGrade(m.clone())
            }
            Operacao::DesfazerMudancaNaGrade(m) => {
                antes.mudancas.iter().rposition(|x| x == m).map_or_else(
                    || self.clone(),
                    |i| Operacao::InserirMudancaNaGrade {
                        mudanca: m.clone(),
                        posicao: u32::try_from(i).unwrap_or(u32::MAX),
                    },
                )
            }
            Operacao::DefinirTipoDia { dia, .. } => Operacao::DefinirTipoDia {
                dia: *dia,
                tipo: antes
                    .dias_especiais
                    .iter()
                    .find(|e| e.dia == *dia)
                    .map_or(TipoDia::Normal, |e| e.tipo),
            },
            Operacao::MarcarAtividade(a) => Operacao::DesmarcarAtividade(a.clone()),
            Operacao::DesmarcarAtividade(a) => Operacao::MarcarAtividade(a.clone()),
            Operacao::CriarCategoria(..)
            | Operacao::DefinirCategoria(..)
            | Operacao::RemoverCategoria(_)
            | Operacao::CriarLembrete(..)
            | Operacao::DefinirLembrete(..)
            | Operacao::RemoverLembrete(_)
            | Operacao::MarcarLembrete(_)
            | Operacao::DesmarcarLembrete(_) => self.inversa_de_lembrete(antes),
            Operacao::MarcarRevisao(r) => Operacao::DesmarcarRevisao(*r),
            Operacao::DesmarcarRevisao(r) => Operacao::MarcarRevisao(*r),
            Operacao::DefinirIntervalos(_) => Operacao::DefinirIntervalos(antes.intervalos.clone()),
            Operacao::CriarCategoriaDeSimulado(..)
            | Operacao::DefinirCategoriaDeSimulado(..)
            | Operacao::RemoverCategoriaDeSimulado(_)
            | Operacao::CriarSimulado(..)
            | Operacao::DefinirSimulado(..)
            | Operacao::RemoverSimulado(_) => self.inversa_de_simulado(antes),
            Operacao::DesfezLote(_) => self.clone(),
        }
    }

    /// `inversa` das operações dos lembretes e das categorias deles.
    fn inversa_de_lembrete(&self, antes: &Estado) -> Operacao {
        match self {
            Operacao::CriarCategoria(id, _) => Operacao::RemoverCategoria(*id),
            Operacao::DefinirCategoria(id, _) => antes.categorias.get(id).map_or_else(
                || self.clone(),
                |c| Operacao::DefinirCategoria(*id, c.clone()),
            ),
            Operacao::RemoverCategoria(id) => antes.categorias.get(id).map_or_else(
                || self.clone(),
                |c| Operacao::CriarCategoria(*id, c.clone()),
            ),
            Operacao::CriarLembrete(id, _) => Operacao::RemoverLembrete(*id),
            Operacao::DefinirLembrete(id, _) => antes.lembretes.get(id).map_or_else(
                || self.clone(),
                |l| Operacao::DefinirLembrete(*id, l.clone()),
            ),
            Operacao::RemoverLembrete(id) => antes
                .lembretes
                .get(id)
                .map_or_else(|| self.clone(), |l| Operacao::CriarLembrete(*id, l.clone())),
            Operacao::MarcarLembrete(f) => Operacao::DesmarcarLembrete(*f),
            Operacao::DesmarcarLembrete(f) => Operacao::MarcarLembrete(*f),
            _ => self.clone(),
        }
    }

    /// `inversa` das operações dos simulados e das categorias deles.
    fn inversa_de_simulado(&self, antes: &Estado) -> Operacao {
        let categoria = |id| antes.categorias_de_simulado.get(id).cloned();
        let simulado = |id| antes.simulados.get(id).cloned();
        match self {
            Operacao::CriarCategoriaDeSimulado(id, _) => {
                Some(Operacao::RemoverCategoriaDeSimulado(*id))
            }
            Operacao::DefinirCategoriaDeSimulado(id, _) => {
                categoria(id).map(|c| Operacao::DefinirCategoriaDeSimulado(*id, c))
            }
            Operacao::RemoverCategoriaDeSimulado(id) => {
                categoria(id).map(|c| Operacao::CriarCategoriaDeSimulado(*id, c))
            }
            Operacao::CriarSimulado(id, _) => Some(Operacao::RemoverSimulado(*id)),
            Operacao::DefinirSimulado(id, _) => {
                simulado(id).map(|s| Operacao::DefinirSimulado(*id, s))
            }
            Operacao::RemoverSimulado(id) => simulado(id).map(|s| Operacao::CriarSimulado(*id, s)),
            _ => None,
        }
        .unwrap_or_else(|| self.clone())
    }

    /// A operação como vai ser gravada: o nome da matéria sem os espaços das pontas, os textos do
    /// lembrete e da categoria também numa linha só, e os dos simulados, além disso, sem espaços
    /// repetidos, com os acertos em ordem de área. Fica fora de `aplicar`, para o histórico antigo
    /// refazer igual.
    #[must_use]
    pub(crate) fn arrumada(mut self) -> Operacao {
        let numa_linha = |t: &str| {
            let t = t.replace("\r\n", " ").replace(['\r', '\n'], " ");
            t.trim().to_owned()
        };
        match &mut self {
            Operacao::CriarMateria(_, m) | Operacao::DefinirMateria(_, m) => {
                m.nome = m.nome.trim().to_owned();
            }
            Operacao::CriarCategoria(_, c) | Operacao::DefinirCategoria(_, c) => {
                c.nome = numa_linha(&c.nome);
            }
            Operacao::CriarLembrete(_, l) | Operacao::DefinirLembrete(_, l) => {
                l.texto = numa_linha(&l.texto);
                l.referencia = numa_linha(&l.referencia);
            }
            Operacao::CriarCategoriaDeSimulado(_, c)
            | Operacao::DefinirCategoriaDeSimulado(_, c) => {
                c.nome = sem_espacos_a_mais(&c.nome);
                if let Formato::Areas(areas) = &mut c.formato {
                    for a in areas {
                        a.nome = sem_espacos_a_mais(&a.nome);
                    }
                }
            }
            Operacao::CriarSimulado(_, s) | Operacao::DefinirSimulado(_, s) => {
                s.prova = sem_espacos_a_mais(&s.prova);
                s.acertos.sort_by_key(|a| a.area);
            }
            _ => {}
        }
        self
    }

    /// As regras de entrada, só para operações novas (`Banco` chama antes de gravar um lote).
    /// Desfazer e refazer não validam: dado gravado antes de uma regra existir tem que voltar.
    ///
    /// # Errors
    /// Assunto sem nome ou com 0 blocos; nome de matéria vazio, longo ou repetido entre as ativas;
    /// nome da pessoa com mais de 40 caracteres; plano sem bloco, sem dia de estudo ou com blocos que
    /// se sobrepõem, ou com fases fora de ordem; rotinas que não valem; categoria ou lembrete que
    /// não vale (`conferir_categoria`, `conferir_lembrete`), ou marcar um lembrete que não existe;
    /// responder à revisão de um assunto que não existe, ou intervalos que não valem; simulado ou
    /// categoria de simulado que não vale (`conferir_simulado`, `conferir_categoria_de_simulado`).
    pub fn validar(&self, estado: &Estado) -> Result<(), Erro> {
        match self {
            Operacao::CriarAssunto(a)
            | Operacao::InserirAssunto { assunto: a, .. }
            | Operacao::DefinirAssunto(a) => {
                if a.nome.trim().is_empty() {
                    return Err(Erro::AssuntoSemNome);
                }
                if a.blocos == 0 {
                    return Err(Erro::AssuntoSemBlocos(a.nome.clone()));
                }
            }
            Operacao::CriarMateria(id, m) | Operacao::DefinirMateria(id, m) => {
                let nome = m.nome.trim();
                if nome.is_empty() || nome.chars().count() > NOME_MATERIA {
                    return Err(Erro::NomeDeMateriaInvalido(m.nome.clone()));
                }
                let nome = nome.to_lowercase();
                let repete = estado
                    .materias_ativas()
                    .any(|(x, outra)| x != *id && outra.nome.trim().to_lowercase() == nome);
                // o nome da apagada fica livre; e o que não mudou não se confere de novo, porque um
                // plano antigo pode ter dois que só diferem em maiúsculas
                let igual = estado.materias.get(id).is_some_and(|antes| {
                    antes.apagada.is_none() && antes.nome.trim().to_lowercase() == nome
                });
                if repete && m.apagada.is_none() && !igual {
                    return Err(Erro::NomeDeMateriaRepetido(m.nome.clone()));
                }
            }
            Operacao::CriarCategoria(id, c) | Operacao::DefinirCategoria(id, c) => {
                conferir_categoria(*id, c, estado)?;
            }
            Operacao::CriarLembrete(_, l) | Operacao::DefinirLembrete(_, l) => {
                conferir_lembrete(l, estado)?;
            }
            Operacao::MarcarLembrete(f) if !estado.lembretes.contains_key(&f.lembrete) => {
                return Err(Erro::LembreteMudou);
            }
            Operacao::MarcarRevisao(r) if na_fila(estado, r.assunto).is_none() => {
                return Err(Erro::RevisaoMudou);
            }
            Operacao::DefinirIntervalos(Some(dias)) => conferir_intervalos(dias)?,
            Operacao::CriarCategoriaDeSimulado(id, c)
            | Operacao::DefinirCategoriaDeSimulado(id, c) => {
                conferir_categoria_de_simulado(*id, c, estado)?;
            }
            Operacao::CriarSimulado(_, s) | Operacao::DefinirSimulado(_, s) => {
                conferir_simulado(s, estado)?;
            }
            Operacao::DefinirPerfil(perfil) => conferir_perfil(perfil)?,
            Operacao::DefinirRotinas(rotinas) => conferir_rotinas(rotinas)?,
            // o nome é conferido em `datas`: o do assistente pode passar do limite e continua valendo
            Operacao::DefinirDatas {
                inicio,
                limite,
                fases,
                ..
            } => {
                let blocos = motor::blocos_do_comeco(estado).len();
                conferir_fases(*inicio, *limite, fases, blocos)?;
            }
            Operacao::Agendar(a) => {
                let assunto = estado
                    .filas
                    .values()
                    .flatten()
                    .find(|x| x.id == a.assunto)
                    .ok_or(Erro::AssuntoInexistente(a.assunto))?;
                if !(1..=assunto.blocos).contains(&a.parte) {
                    return Err(Erro::ParteInexistente(*a));
                }
                if !motor::tem_blocos(estado) || motor::linha_em(estado, a.dia, a.bloco).is_none() {
                    return Err(Erro::BlocoInexistente(a.bloco));
                }
                if !(estado.inicio..=estado.limite).contains(&a.dia) {
                    return Err(Erro::DiaForaDoPlano(a.dia));
                }
            }
            Operacao::MudarGrade(m) | Operacao::InserirMudancaNaGrade { mudanca: m, .. } => {
                let inserida = matches!(self, Operacao::InserirMudancaNaGrade { .. });
                conferir_mudanca(m, inserida, estado)?;
            }
            Operacao::DefinirTipoDia { dia, .. } => conferir_dia(*dia, estado)?,
            Operacao::DefinirPlano {
                inicio,
                limite,
                fases,
                blocos,
                dias_ativos,
                ..
            } => {
                conferir_blocos(blocos, dias_ativos)?;
                conferir_fases(*inicio, *limite, fases, blocos.len())?;
            }
            _ => {}
        }
        Ok(())
    }

    /// As operações do dia a dia: agendadas, dias completos, dia resolvido, mudanças na grade,
    /// dias especiais e atividades feitas.
    fn aplicar_agenda(&self, estado: &mut Estado) -> Result<(), Erro> {
        match self {
            Operacao::Agendar(a) => {
                let i = estado.agendadas.partition_point(|x| x < a);
                // a chave é (assunto, parte): a mesma parte em outro dia ou bloco também repete
                if estado
                    .agendadas
                    .iter()
                    .any(|x| (x.assunto, x.parte) == (a.assunto, a.parte))
                {
                    return Err(Erro::AgendadaJaExiste(*a));
                }
                estado.agendadas.insert(i, *a);
            }
            Operacao::Desagendar(a) => {
                let i = estado
                    .agendadas
                    .iter()
                    .position(|x| x == a)
                    .ok_or(Erro::AgendadaInexistente(*a))?;
                estado.agendadas.remove(i);
            }
            Operacao::MarcarDiaCompleto(d) => {
                let i = estado.dias_completos.partition_point(|x| x < d);
                if estado.dias_completos.get(i) == Some(d) {
                    return Err(Erro::DiaCompletoJaExiste(*d));
                }
                estado.dias_completos.insert(i, *d);
            }
            Operacao::DesmarcarDiaCompleto(d) => {
                let i = estado
                    .dias_completos
                    .iter()
                    .position(|x| x == d)
                    .ok_or(Erro::DiaCompletoInexistente(*d))?;
                estado.dias_completos.remove(i);
            }
            Operacao::DefinirDiaResolvido(d) => estado.dia_resolvido = *d,
            Operacao::MudarGrade(m) => estado.mudancas.push(m.clone()),
            Operacao::DesfazerMudancaNaGrade(m) => {
                let i = estado
                    .mudancas
                    .iter()
                    .rposition(|x| x == m)
                    .ok_or(Erro::MudancaInexistente)?;
                estado.mudancas.remove(i);
            }
            Operacao::InserirMudancaNaGrade { mudanca, posicao } => {
                // depois da última igual: é a última igual que a inversa tira
                let minimo = estado
                    .mudancas
                    .iter()
                    .rposition(|x| x == mudanca)
                    .map_or(0, |i| i + 1);
                let i = usize::try_from(*posicao)
                    .unwrap_or(usize::MAX)
                    .clamp(minimo, estado.mudancas.len());
                estado.mudancas.insert(i, mudanca.clone());
            }
            Operacao::DefinirTipoDia { dia, tipo } => {
                let i = estado.dias_especiais.partition_point(|e| e.dia < *dia);
                let existe = estado.dias_especiais.get(i).is_some_and(|e| e.dia == *dia);
                match (existe, *tipo) {
                    (true, TipoDia::Normal) => {
                        estado.dias_especiais.remove(i);
                    }
                    (true, tipo) => estado.dias_especiais[i].tipo = tipo,
                    (false, TipoDia::Normal) => {}
                    (false, tipo) => estado
                        .dias_especiais
                        .insert(i, DiaEspecial { dia: *dia, tipo }),
                }
            }
            Operacao::MarcarAtividade(a) => {
                let mut feitas = estado.atividades_feitas.iter();
                if feitas.any(|x| (x.dia, x.bloco) == (a.dia, a.bloco)) {
                    return Err(Erro::AtividadeJaFeita);
                }
                estado.atividades_feitas.insert(a.clone());
            }
            Operacao::DesmarcarAtividade(a) => {
                let tirou = estado.atividades_feitas.remove(a);
                tirou.then_some(()).ok_or(Erro::AtividadeNaoFeita)?;
            }
            _ => {}
        }
        Ok(())
    }

    /// As operações das matérias.
    fn aplicar_materias(&self, estado: &mut Estado) -> Result<(), Erro> {
        match self {
            Operacao::CriarMateria(id, m) => {
                if estado.materias.contains_key(id) {
                    return Err(Erro::MateriaJaExiste(*id));
                }
                estado.materias.insert(*id, m.clone());
            }
            Operacao::DefinirMateria(id, m) => {
                let atual = estado.materias.get_mut(id);
                atual.ok_or(Erro::MateriaInexistente(*id))?.clone_from(m);
            }
            Operacao::RemoverMateria(id) => {
                estado
                    .materias
                    .remove(id)
                    .ok_or(Erro::MateriaInexistente(*id))?;
            }
            _ => {}
        }
        Ok(())
    }

    /// As operações dos lembretes e das categorias deles.
    fn aplicar_lembretes(&self, estado: &mut Estado) -> Result<(), Erro> {
        match self {
            Operacao::CriarCategoria(id, c) => {
                if estado.categorias.contains_key(id) {
                    return Err(Erro::CategoriaJaExiste(*id));
                }
                estado.categorias.insert(*id, c.clone());
            }
            Operacao::DefinirCategoria(id, c) => {
                let atual = estado.categorias.get_mut(id);
                atual.ok_or(Erro::CategoriaInexistente(*id))?.clone_from(c);
            }
            Operacao::RemoverCategoria(id) => {
                let tirou = estado.categorias.remove(id);
                tirou.ok_or(Erro::CategoriaInexistente(*id))?;
            }
            Operacao::CriarLembrete(id, l) => {
                if estado.lembretes.contains_key(id) {
                    return Err(Erro::LembreteJaExiste(*id));
                }
                estado.lembretes.insert(*id, l.clone());
            }
            Operacao::DefinirLembrete(id, l) => {
                let atual = estado.lembretes.get_mut(id);
                atual.ok_or(Erro::LembreteMudou)?.clone_from(l);
            }
            Operacao::RemoverLembrete(id) => {
                // a vez ficaria sem dono, e o próximo com esse número nasceria feito
                let mut feitos = estado.lembretes_feitos.iter();
                if feitos.any(|f| f.lembrete == *id) {
                    return Err(Erro::LembreteMudou);
                }
                estado.lembretes.remove(id).ok_or(Erro::LembreteMudou)?;
            }
            Operacao::MarcarLembrete(f) => {
                let mut feitos = estado.lembretes_feitos.iter();
                if feitos.any(|x| (x.lembrete, x.vez) == (f.lembrete, f.vez)) {
                    return Err(Erro::LembreteMudou);
                }
                estado.lembretes_feitos.insert(*f);
            }
            Operacao::DesmarcarLembrete(f) => {
                let tirou = estado.lembretes_feitos.remove(f);
                tirou.then_some(()).ok_or(Erro::LembreteMudou)?;
            }
            _ => {}
        }
        Ok(())
    }

    /// As operações das revisões.
    fn aplicar_revisoes(&self, estado: &mut Estado) -> Result<(), Erro> {
        match self {
            Operacao::MarcarRevisao(r) => {
                let mut respondidas = estado.revisoes.iter();
                if respondidas.any(|x| (x.assunto, x.dia) == (r.assunto, r.dia)) {
                    return Err(Erro::RevisaoMudou);
                }
                estado.revisoes.insert(*r);
            }
            Operacao::DesmarcarRevisao(r) => {
                let tirou = estado.revisoes.remove(r);
                tirou.then_some(()).ok_or(Erro::RevisaoMudou)?;
            }
            Operacao::DefinirIntervalos(dias) => estado.intervalos.clone_from(dias),
            _ => {}
        }
        Ok(())
    }

    /// As operações dos simulados e das categorias deles.
    fn aplicar_simulados(&self, estado: &mut Estado) -> Result<(), Erro> {
        let (categorias, simulados) = (&mut estado.categorias_de_simulado, &mut estado.simulados);
        match self {
            Operacao::CriarCategoriaDeSimulado(id, c) => {
                if categorias.contains_key(id) {
                    return Err(Erro::CategoriaDeSimuladoMudou);
                }
                categorias.insert(*id, c.clone());
            }
            Operacao::DefinirCategoriaDeSimulado(id, c) => {
                let atual = categorias.get_mut(id);
                atual.ok_or(Erro::CategoriaDeSimuladoMudou)?.clone_from(c);
            }
            Operacao::RemoverCategoriaDeSimulado(id) => {
                // o registro ficaria sem dona, e a próxima com esse número o herdaria
                if simulados.values().any(|s| s.categoria == *id) {
                    return Err(Erro::CategoriaDeSimuladoMudou);
                }
                let tirou = categorias.remove(id);
                tirou.ok_or(Erro::CategoriaDeSimuladoMudou)?;
            }
            Operacao::CriarSimulado(id, s) => {
                if simulados.contains_key(id) {
                    return Err(Erro::SimuladoMudou);
                }
                simulados.insert(*id, s.clone());
            }
            Operacao::DefinirSimulado(id, s) => {
                // os acertos apontam para as áreas da categoria: o registro não troca de uma para outra
                let atual = simulados.get_mut(id).filter(|x| x.categoria == s.categoria);
                atual.ok_or(Erro::SimuladoMudou)?.clone_from(s);
            }
            Operacao::RemoverSimulado(id) => {
                simulados.remove(id).ok_or(Erro::SimuladoMudou)?;
            }
            _ => {}
        }
        Ok(())
    }

    /// As operações dos assuntos: a ordem da fila é a da lista, e não a dos números.
    fn aplicar_fila(&self, estado: &mut Estado) -> Result<(), Erro> {
        match self {
            Operacao::CriarAssunto(a) | Operacao::InserirAssunto { assunto: a, .. } => {
                if na_fila(estado, a.id).is_some() {
                    return Err(Erro::AssuntoJaExiste(a.id));
                }
                let fila = estado.filas.get(&a.materia).map_or(&[][..], Vec::as_slice);
                let i = match self {
                    Operacao::InserirAssunto { antes_de, .. } => posicao(fila, *antes_de)?,
                    // o histórico antigo: em ordem de número
                    _ => fila.partition_point(|b| b.id < a.id),
                };
                estado
                    .filas
                    .entry(a.materia)
                    .or_default()
                    .insert(i, a.clone());
            }
            Operacao::RemoverAssunto(id) => {
                let materia = estado
                    .filas
                    .iter_mut()
                    .find_map(|(m, fila)| {
                        let i = fila.iter().position(|a| a.id == *id)?;
                        fila.remove(i);
                        Some((*m, fila.is_empty()))
                    })
                    .ok_or(Erro::AssuntoInexistente(*id))?;
                // fila vazia sai do mapa, senão desfazer não volta ao estado de antes
                if let (m, true) = materia {
                    estado.filas.remove(&m);
                }
            }
            Operacao::MoverAssunto { assunto, antes_de } => {
                let (fila, de) = estado
                    .filas
                    .values_mut()
                    .find_map(|fila| {
                        let i = fila.iter().position(|a| a.id == *assunto)?;
                        Some((fila, i))
                    })
                    .ok_or(Erro::AssuntoInexistente(*assunto))?;
                let para = posicao(fila, *antes_de)?;
                // para a frente, os do caminho andam um para trás, e o vizinho com eles
                if para > de {
                    fila[de..para].rotate_left(1);
                } else {
                    fila[para..=de].rotate_right(1);
                }
            }
            Operacao::DefinirAssunto(novo) => {
                let atual = estado
                    .filas
                    .get_mut(&novo.materia)
                    .and_then(|fila| fila.iter_mut().find(|a| a.id == novo.id))
                    .ok_or(Erro::AssuntoInexistente(novo.id))?;
                atual.nome.clone_from(&novo.nome);
                atual.blocos = novo.blocos;
                atual.tipo = novo.tipo;
            }
            _ => {}
        }
        Ok(())
    }

    /// Aplica no estado, ou recusa sem mudar nada. Só recusa o que deixaria o estado
    /// incoerente; as regras de entrada ficam em `validar`.
    ///
    /// As feitas ficam em ordem de tarefa, e é ela que devolve uma removida ao lugar certo ao
    /// desfazer; na fila, quem diz o lugar é o vizinho (`antes_de`).
    ///
    /// # Errors
    /// Assunto repetido ou inexistente (também o vizinho de `antes_de` que não está na fila da
    /// matéria, e `DefinirAssunto` com outra matéria); tarefa já feita ou não feita;
    /// matéria repetida ou inexistente; atividade já feita naquele bloco, ou não feita; posição de
    /// `DefinirDatas` sem mudança na grade; categoria ou lembrete repetido ou inexistente; vez de um
    /// lembrete já marcada, ou não marcada; tirar um lembrete com vez feita; revisão já respondida
    /// nesse dia, ou sem a resposta a desmarcar.
    pub fn aplicar(&self, estado: &mut Estado) -> Result<(), Erro> {
        match self {
            Operacao::CriarAssunto(_)
            | Operacao::InserirAssunto { .. }
            | Operacao::RemoverAssunto(_)
            | Operacao::MoverAssunto { .. }
            | Operacao::DefinirAssunto(_) => self.aplicar_fila(estado)?,
            Operacao::MarcarFeita(nova) => {
                if estado.esta_feita(&nova.tarefa) {
                    return Err(Erro::TarefaJaFeita(nova.tarefa));
                }
                let i = estado.feitas.partition_point(|f| f < nova);
                estado.feitas.insert(i, *nova);
            }
            Operacao::DesmarcarFeita(feita) => {
                let i = estado
                    .feitas
                    .iter()
                    .position(|f| f.tarefa == feita.tarefa)
                    .ok_or(Erro::TarefaNaoFeita(feita.tarefa))?;
                estado.feitas.remove(i);
            }
            Operacao::CriarMateria(..)
            | Operacao::DefinirMateria(..)
            | Operacao::RemoverMateria(_) => self.aplicar_materias(estado)?,
            Operacao::DefinirPlano {
                nome,
                inicio,
                limite,
                fases,
                blocos,
                dias_ativos,
                tempo_livre_minutos_semana,
            } => {
                estado.nome.clone_from(nome);
                estado.inicio = *inicio;
                estado.limite = *limite;
                estado.fases.clone_from(fases);
                estado.blocos.clone_from(blocos);
                estado.dias_ativos.clone_from(dias_ativos);
                estado.tempo_livre_minutos_semana = *tempo_livre_minutos_semana;
            }
            Operacao::DefinirRotinas(rotinas) => estado.rotinas.clone_from(rotinas),
            Operacao::DefinirDatas {
                nome,
                inicio,
                limite,
                fases,
                ate,
            } => {
                // confere todas antes de mudar: recusada, a operação não muda nada
                let quantas = estado.mudancas.len();
                if ate
                    .iter()
                    .any(|(i, _)| usize::try_from(*i).map_or(true, |i| i >= quantas))
                {
                    return Err(Erro::MudancaInexistente);
                }
                for (i, m) in (0u32..).zip(&mut estado.mudancas) {
                    let (MudancaNaGrade::Celula { ate: atual, .. }
                    | MudancaNaGrade::Troca { ate: atual, .. }) = m;
                    if let Some((_, novo)) = ate.iter().find(|(posicao, _)| *posicao == i) {
                        atual.clone_from(novo);
                    }
                }
                estado.nome.clone_from(nome);
                estado.inicio = *inicio;
                estado.limite = *limite;
                estado.fases.clone_from(fases);
            }
            Operacao::DefinirPerfil(perfil) => estado.perfil.clone_from(perfil),
            Operacao::Agendar(_)
            | Operacao::Desagendar(_)
            | Operacao::MarcarDiaCompleto(_)
            | Operacao::DesmarcarDiaCompleto(_)
            | Operacao::DefinirDiaResolvido(_)
            | Operacao::MudarGrade(_)
            | Operacao::DesfazerMudancaNaGrade(_)
            | Operacao::InserirMudancaNaGrade { .. }
            | Operacao::DefinirTipoDia { .. }
            | Operacao::MarcarAtividade(_)
            | Operacao::DesmarcarAtividade(_) => self.aplicar_agenda(estado)?,
            Operacao::CriarCategoria(..)
            | Operacao::DefinirCategoria(..)
            | Operacao::RemoverCategoria(_)
            | Operacao::CriarLembrete(..)
            | Operacao::DefinirLembrete(..)
            | Operacao::RemoverLembrete(_)
            | Operacao::MarcarLembrete(_)
            | Operacao::DesmarcarLembrete(_) => self.aplicar_lembretes(estado)?,
            Operacao::MarcarRevisao(_)
            | Operacao::DesmarcarRevisao(_)
            | Operacao::DefinirIntervalos(_) => self.aplicar_revisoes(estado)?,
            Operacao::CriarCategoriaDeSimulado(..)
            | Operacao::DefinirCategoriaDeSimulado(..)
            | Operacao::RemoverCategoriaDeSimulado(_)
            | Operacao::CriarSimulado(..)
            | Operacao::DefinirSimulado(..)
            | Operacao::RemoverSimulado(_) => self.aplicar_simulados(estado)?,
            Operacao::DesfezLote(_) => {}
        }
        Ok(())
    }
}

/// O `ate` que as mudanças na grade nas posições de `ate` têm em `antes`.
fn ate_de_antes(ate: &[(u32, Ate)], antes: &Estado) -> Vec<(u32, Ate)> {
    ate.iter()
        .filter_map(|(i, _)| {
            let m = antes.mudancas.get(usize::try_from(*i).ok()?)?;
            let (MudancaNaGrade::Celula { ate, .. } | MudancaNaGrade::Troca { ate, .. }) = m;
            Some((*i, ate.clone()))
        })
        .collect()
}

/// O assunto `id` e o vizinho seguinte na fila (`None`: é o último).
fn na_fila(estado: &Estado, id: AssuntoId) -> Option<(&Assunto, Option<AssuntoId>)> {
    estado.filas.values().find_map(|fila| {
        let i = fila.iter().position(|a| a.id == id)?;
        Some((&fila[i], fila.get(i + 1).map(|a| a.id)))
    })
}

/// A posição de `antes_de` na fila; sem vizinho, o fim.
fn posicao(fila: &[Assunto], antes_de: Option<AssuntoId>) -> Result<usize, Erro> {
    antes_de.map_or(Ok(fila.len()), |id| {
        fila.iter()
            .position(|a| a.id == id)
            .ok_or(Erro::AssuntoInexistente(id))
    })
}

fn conferir_dia(dia: Date, estado: &Estado) -> Result<(), Erro> {
    if (estado.inicio..=estado.limite).contains(&dia) {
        Ok(())
    } else {
        Err(Erro::DiaForaDoPlano(dia))
    }
}

/// A mudança aponta para o que existe: bloco e matéria da célula, `desde` dentro do plano, um
/// `Ate` que não termina antes de `desde` e que segue uma fase que começa onde diz, e dois dias
/// diferentes na troca. Quem remove matéria ou bloco reescreve as mudanças no mesmo lote.
fn conferir_mudanca(m: &MudancaNaGrade, inserida: bool, estado: &Estado) -> Result<(), Erro> {
    let (desde, ate) = match m {
        MudancaNaGrade::Celula {
            desde,
            ate,
            bloco,
            conteudo,
        } => {
            // em alguma rotina: a mudança fica guardada nos dias em que a linha não tem bloco
            let existe = if estado.rotinas.is_empty() {
                usize::from(bloco.0) < estado.blocos.len()
            } else {
                let mut blocos = estado.rotinas.iter().flat_map(|r| &r.blocos);
                blocos.any(|b| b.linha == *bloco)
            };
            if !existe {
                return Err(Erro::BlocoInexistente(bloco.0));
            }
            if let Conteudo::Materia(id) = conteudo
                && !estado.materias.contains_key(id)
            {
                return Err(Erro::MateriaInexistente(*id));
            }
            (*desde, ate)
        }
        MudancaNaGrade::Troca { desde, ate, a, b } => {
            // trocar um dia com ele mesmo não é troca: recusa como dia não trocável
            if a == b {
                return Err(Erro::DiaNaoTrocavel(*desde));
            }
            (*desde, ate)
        }
    };
    // a da Grade semanal pode vir de antes do início: ajustada antes de o plano começar
    let sem_inicio = inserida && *ate == crate::modelo::Ate::Sempre && desde < estado.inicio;
    if !sem_inicio {
        conferir_dia(desde, estado)?;
    }
    match ate {
        crate::modelo::Ate::Dia(fim) if *fim < desde => Err(Erro::DiaForaDoPlano(*fim)),
        crate::modelo::Ate::FimDaFase { inicio, .. }
            if !estado.fases.iter().any(|f| f.inicio == *inicio) =>
        {
            Err(Erro::DiaForaDoPlano(*inicio))
        }
        _ => Ok(()),
    }
}

/// Nome de 1 a 24 caracteres, diferente do das outras (sem olhar maiúsculas) e de "Questão", e um
/// dos oito ícones.
fn conferir_categoria(id: CategoriaId, c: &Categoria, estado: &Estado) -> Result<(), Erro> {
    let nome = c.nome.trim().to_lowercase();
    if !(1..=NOME_CATEGORIA).contains(&c.nome.trim().chars().count())
        || !modelos::ICONES_DE_CATEGORIA.contains(&c.icone.as_str())
    {
        return Err(Erro::NomeDeCategoriaInvalido);
    }
    let mut outras = estado.categorias.iter().filter(|(x, _)| **x != id);
    if nome == "questão" || outras.any(|(_, x)| x.nome.trim().to_lowercase() == nome) {
        return Err(Erro::NomeDeCategoriaRepetido);
    }
    Ok(())
}

/// Os textos dentro dos limites, a matéria e a categoria que existem (a matéria pode estar apagada),
/// a questão com matéria e as datas que valem. O que depende do dia de hoje não é conferido aqui.
fn conferir_lembrete(l: &Lembrete, estado: &Estado) -> Result<(), Erro> {
    if !(1..=TEXTO_LEMBRETE).contains(&l.texto.trim().chars().count()) {
        return Err(Erro::TextoDeLembreteInvalido);
    }
    if l.referencia.trim().chars().count() > REFERENCIA {
        return Err(Erro::ReferenciaLonga);
    }
    if let Some(id) = l.materia
        && !estado.materias.contains_key(&id)
    {
        return Err(Erro::MateriaInexistente(id));
    }
    match l.tipo {
        TipoDeLembrete::Questao => {
            l.materia.ok_or(Erro::LembreteSemMateria)?;
        }
        TipoDeLembrete::Tarefa {
            categoria,
            desde,
            repete,
            ate,
        } => {
            if !estado.categorias.contains_key(&categoria) {
                return Err(Erro::CategoriaInexistente(categoria));
            }
            let ate = ate.unwrap_or(desde);
            if ate < desde || ate > LIMITE_MAXIMO || (repete == Repeticao::Nao && ate != desde) {
                return Err(Erro::PrazoInvalido);
            }
        }
    }
    Ok(())
}

/// Até 6 intervalos, em ordem e sem repetir, cada um de 1 a 365 dias.
fn conferir_intervalos(dias: &[u16]) -> Result<(), Erro> {
    let em_ordem = dias.windows(2).all(|par| par[0] < par[1]);
    if dias.len() > INTERVALOS || !em_ordem || dias.iter().any(|n| !(1..=365).contains(n)) {
        return Err(Erro::IntervalosInvalidos);
    }
    Ok(())
}

/// Sem quebra de linha, nem espaço nas pontas ou repetido.
pub(crate) fn sem_espacos_a_mais(texto: &str) -> String {
    texto.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// O nome, diferente do das outras que não foram apagadas; as áreas ou o total; e, se já há registro,
/// o mesmo formato, com todas as áreas que têm resultado. Conta também o registro apagado, que pode
/// voltar.
fn conferir_categoria_de_simulado(
    id: CategoriaDeSimuladoId,
    c: &CategoriaDeSimulado,
    estado: &Estado,
) -> Result<(), Erro> {
    // como vai ser gravado, sem olhar maiúsculas
    let chave = |t: &str| sem_espacos_a_mais(t).to_lowercase();
    let cabe = |t: &str, limite| (1..=limite).contains(&sem_espacos_a_mais(t).chars().count());
    if !cabe(&c.nome, NOME_CATEGORIA_DE_SIMULADO) {
        return Err(Erro::NomeDeCategoriaDeSimuladoInvalido);
    }
    let mut outras = estado.categorias_de_simulado.iter();
    if c.apagada.is_none()
        && outras.any(|(x, o)| *x != id && o.apagada.is_none() && chave(&o.nome) == chave(&c.nome))
    {
        return Err(Erro::NomeDeCategoriaDeSimuladoRepetido);
    }
    match &c.formato {
        Formato::Areas(areas) => {
            let numeros: BTreeSet<u8> = areas.iter().map(|a| a.id).collect();
            let nomes: BTreeSet<String> = areas.iter().map(|a| chave(&a.nome)).collect();
            if !(1..=AREAS).contains(&areas.len())
                || numeros.contains(&0)
                || numeros.len() != areas.len()
                || nomes.len() != areas.len()
                || !areas.iter().all(|a| cabe(&a.nome, NOME_AREA))
            {
                return Err(Erro::AreasInvalidas);
            }
            if !areas.iter().all(|a| QUESTOES.contains(&a.questoes)) {
                return Err(Erro::QuestoesInvalidas);
            }
        }
        Formato::Inteira { questoes, meta } => {
            if !QUESTOES.contains(questoes) {
                return Err(Erro::QuestoesInvalidas);
            }
            if meta.is_some_and(|m| !MINUTOS_DO_SIMULADO.contains(&m)) {
                return Err(Erro::MetaInvalida);
            }
        }
    }
    let antes = estado.categorias_de_simulado.get(&id).map(|c| &c.formato);
    let troca = antes.is_some_and(|f| discriminant(f) != discriminant(&c.formato));
    let mut registros = estado.simulados.values().filter(|s| s.categoria == id);
    if registros.any(|s| troca || !s.acertos.iter().all(|a| c.formato.tem(a.area))) {
        return Err(Erro::AreaEmUso);
    }
    Ok(())
}

/// A prova, a data, o tempo e os acertos dentro dos limites, cada um de uma área da categoria. A
/// categoria pode estar apagada, como num plano importado; quem salva pela tela confere isso e a data
/// de hoje.
fn conferir_simulado(s: &Simulado, estado: &Estado) -> Result<(), Erro> {
    if !(1..=PROVA).contains(&sem_espacos_a_mais(&s.prova).chars().count()) {
        return Err(Erro::ProvaInvalida);
    }
    if s.data < PRIMEIRO_SIMULADO {
        return Err(Erro::DataDoSimuladoInvalida);
    }
    if s.minutos.is_some_and(|m| !MINUTOS_DO_SIMULADO.contains(&m)) {
        return Err(Erro::TempoInvalido);
    }
    let categoria = estado.categorias_de_simulado.get(&s.categoria);
    let formato = &categoria.ok_or(Erro::CategoriaDeSimuladoMudou)?.formato;
    if !s.acertos.iter().all(|a| QUESTOES.contains(&a.questoes)) {
        return Err(Erro::QuestoesInvalidas);
    }
    let areas: BTreeSet<u8> = s.acertos.iter().map(|a| a.area).collect();
    let vale = |a: &Acerto| formato.tem(a.area) && a.certas <= a.questoes;
    if areas.len() != s.acertos.len() || !s.acertos.iter().all(vale) {
        return Err(Erro::AcertosInvalidos);
    }
    Ok(())
}

/// Nome da pessoa com até 40 caracteres e aniversário que existe.
pub(crate) fn conferir_perfil(perfil: &Perfil) -> Result<(), Erro> {
    if perfil.nome.chars().count() > NOME_PESSOA {
        return Err(Erro::NomeLongo);
    }
    if let Some(a) = perfil.aniversario {
        // fevereiro aceita 29: o aniversário não tem ano
        let dias_do_mes = match a.mes {
            2 => 29,
            4 | 6 | 9 | 11 => 30,
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            _ => 0,
        };
        if !(1..=dias_do_mes).contains(&a.dia) {
            return Err(Erro::AniversarioInvalido);
        }
    }
    Ok(())
}

/// Pelo menos um bloco e um dia de estudo; cada bloco termina depois de começar; e, em ordem
/// de horário, cada bloco começa depois de o anterior terminar (o índice na lista é o número do
/// bloco).
pub(crate) fn conferir_blocos(blocos: &[Bloco], dias_ativos: &[Weekday]) -> Result<(), Erro> {
    if blocos.is_empty() {
        return Err(Erro::SemBloco);
    }
    if dias_ativos.is_empty() {
        return Err(Erro::SemDia);
    }
    if blocos.iter().any(|b| b.inicio >= b.fim) {
        return Err(Erro::BlocoInvalido);
    }
    if blocos.windows(2).any(|par| par[1].inicio < par[0].fim) {
        return Err(Erro::BlocosSobrepostos);
    }
    Ok(())
}

/// Toda célula das grades aponta para um dos `blocos` do começo do plano; e cada fase tem início
/// antes do fim, em ordem e sem sobreposição.
fn conferir_fases(inicio: Date, limite: Date, fases: &[Fase], blocos: usize) -> Result<(), Erro> {
    let mut celulas = fases.iter().filter_map(|f| f.grade.as_deref()).flatten();
    let em_ordem = fases.iter().all(|f| f.inicio <= f.fim)
        && fases.windows(2).all(|par| par[0].fim < par[1].inicio);
    if celulas.any(|c| usize::from(c.bloco) >= blocos) || inicio > limite || !em_ordem {
        return Err(Erro::FasesInvalidas);
    }
    Ok(())
}

/// As rotinas em ordem de `desde`, sem repetir; em cada uma, os blocos e os dias de um plano
/// (`conferir_blocos`) e cada bloco com a sua linha.
fn conferir_rotinas(rotinas: &[RotinaDoPlano]) -> Result<(), Erro> {
    if rotinas.windows(2).any(|par| par[0].desde >= par[1].desde) {
        return Err(Erro::RotinasInvalidas);
    }
    for r in rotinas {
        let blocos: Vec<Bloco> = r.blocos.iter().map(|b| b.bloco.clone()).collect();
        conferir_blocos(&blocos, &r.dias_ativos)?;
        let linhas: BTreeSet<Linha> = r.blocos.iter().map(|b| b.linha).collect();
        if linhas.len() != r.blocos.len() {
            return Err(Erro::RotinasInvalidas);
        }
    }
    Ok(())
}

/// O lote de marcar `tarefa` como feita: a marcação, com os minutos que o Hoje mostra nela; o
/// `MarcarDiaCompleto`, se ela fecha todas as tarefas do dia de `agora` (decisão D6 do plano 3); e o
/// `DefinirDiaResolvido`, se nenhum dia passado ficou aberto (`ontem::dias_sem_aberta`).
#[must_use]
pub fn marcar_feita(plano: &Plano, tarefa: Tarefa, agora: DateTime) -> Vec<Operacao> {
    // o Hoje do dia da tarefa: a tela pode ter passado da meia-noite com ele aberto
    let minutos = motor::minutos_no_hoje(plano, &tarefa, agora.time());
    let marcar = Operacao::MarcarFeita(Feita { tarefa, minutos });
    let dia = agora.date();
    let mut depois = plano.clone();
    let fecha = marcar.aplicar(&mut depois).is_ok()
        && !plano.dias_completos.contains(&dia)
        && motor::hoje(&depois, agora).tudo_feito();
    let mut ops = vec![marcar];
    if fecha {
        ops.push(Operacao::MarcarDiaCompleto(dia));
    }
    ops.extend(ontem::dias_sem_aberta(plano, agora));
    ops
}

/// O Desfazer do toast do arrasto: prende a parte no bloco de `origem` (dia e bloco de onde ela
/// saiu), com a duração desse bloco, para o qual ela foi planejada. Se a parte já estava agendada
/// em outro lugar, sai de lá antes.
#[must_use]
pub fn prender_no_bloco(plano: &Plano, origem: Tarefa) -> Vec<Operacao> {
    let mut ops: Vec<Operacao> = plano
        .agendadas
        .iter()
        .filter(|a| (a.assunto, a.parte) == (origem.assunto, origem.parte))
        .map(|a| Operacao::Desagendar(*a))
        .collect();
    ops.push(Operacao::Agendar(Agendada {
        assunto: origem.assunto,
        parte: origem.parte,
        dia: origem.dia,
        bloco: origem.bloco,
        minutos: motor::minutos_em(plano, origem.dia, origem.bloco),
    }));
    ops
}

/// O lote de desmarcar `tarefa`: a desmarcação e, se o dia de `agora` estava dourado, o
/// `DesmarcarDiaCompleto`.
#[must_use]
pub fn desmarcar_feita(plano: &Plano, tarefa: Tarefa, agora: DateTime) -> Vec<Operacao> {
    let dia = agora.date();
    let mut ops = vec![Operacao::DesmarcarFeita(tarefa.into())];
    if tarefa.dia == dia && plano.dias_completos.contains(&dia) {
        ops.push(Operacao::DesmarcarDiaCompleto(dia));
    }
    ops
}

/// O lote de marcar a atividade fixa do `bloco` como feita. Só a de hoje (D11 do plano 6), e sem
/// dourar o dia: ela não é tarefa.
///
/// # Errors
/// `DiaPassado` se `dia` não é o de `agora`; `AtividadeInexistente` se o bloco não a tem.
pub fn marcar_atividade(
    plano: &Plano,
    dia: Date,
    bloco: u8,
    agora: DateTime,
) -> Result<Vec<Operacao>, Erro> {
    let a = atividade_de_hoje(plano, dia, bloco, agora)?;
    Ok(vec![Operacao::MarcarAtividade(a)])
}

/// O lote de desmarcar a atividade fixa do `bloco`, também só a de hoje.
///
/// # Errors
/// Os de `marcar_atividade`.
pub fn desmarcar_atividade(
    plano: &Plano,
    dia: Date,
    bloco: u8,
    agora: DateTime,
) -> Result<Vec<Operacao>, Erro> {
    let a = atividade_de_hoje(plano, dia, bloco, agora)?;
    Ok(vec![Operacao::DesmarcarAtividade(a)])
}

/// A que o Hoje mostra no `bloco`: a marcada, se há, com o que ela guardou.
fn atividade_de_hoje(
    plano: &Plano,
    dia: Date,
    bloco: u8,
    agora: DateTime,
) -> Result<AtividadeFeita, Erro> {
    if dia != agora.date() {
        return Err(Erro::DiaPassado(dia));
    }
    motor::hoje(plano, agora)
        .blocos
        .into_iter()
        .filter_map(|b| b.atividade)
        .find(|a| a.bloco == bloco)
        .map(|a| AtividadeFeita {
            dia,
            bloco,
            nome: a.nome,
            minutos: a.minutos,
        })
        .ok_or(Erro::AtividadeInexistente)
}

/// A primeira metade de `importar`: esvazia `estado`.
fn tirar(estado: &Estado) -> impl Iterator<Item = Operacao> + '_ {
    let feitos = estado.lembretes_feitos.iter();
    feitos
        .map(|f| Operacao::DesmarcarLembrete(*f))
        .chain(
            estado
                .revisoes
                .iter()
                .map(|r| Operacao::DesmarcarRevisao(*r)),
        )
        .chain((estado.intervalos.is_some()).then_some(Operacao::DefinirIntervalos(None)))
        .chain(tirar_simulados(estado))
        .chain(
            estado
                .lembretes
                .keys()
                .map(|id| Operacao::RemoverLembrete(*id)),
        )
        .chain(
            estado
                .categorias
                .keys()
                .map(|id| Operacao::RemoverCategoria(*id)),
        )
        .chain(estado.feitas.iter().map(|f| Operacao::DesmarcarFeita(*f)))
        .chain(
            estado
                .atividades_feitas
                .iter()
                .map(|a| Operacao::DesmarcarAtividade(a.clone())),
        )
        .chain(estado.agendadas.iter().map(|a| Operacao::Desagendar(*a)))
        .chain(
            estado
                .dias_completos
                .iter()
                .map(|d| Operacao::DesmarcarDiaCompleto(*d)),
        )
        .chain((estado.dia_resolvido.is_some()).then_some(Operacao::DefinirDiaResolvido(None)))
        // da última para a primeira: cada uma sai como a última igual, e o desfazer do lote as
        // devolve na ordem de gravação
        .chain(
            estado
                .mudancas
                .iter()
                .rev()
                .map(|m| Operacao::DesfazerMudancaNaGrade(m.clone())),
        )
        .chain(
            estado
                .dias_especiais
                .iter()
                .map(|e| Operacao::DefinirTipoDia {
                    dia: e.dia,
                    tipo: TipoDia::Normal,
                }),
        )
        .chain(
            estado
                .filas
                .values()
                .flatten()
                .map(|a| Operacao::RemoverAssunto(a.id)),
        )
        .chain(
            estado
                .materias
                .keys()
                .map(|id| Operacao::RemoverMateria(*id)),
        )
}

/// Os registros antes das categorias, que não saem com registro.
fn tirar_simulados(estado: &Estado) -> impl Iterator<Item = Operacao> + '_ {
    let categorias = estado.categorias_de_simulado.keys();
    let simulados = estado.simulados.keys();
    simulados
        .map(|id| Operacao::RemoverSimulado(*id))
        .chain(categorias.map(|id| Operacao::RemoverCategoriaDeSimulado(*id)))
}

/// O nome, as datas, as fases e a rotina do começo de `estado`.
fn definir_plano_de(estado: &Estado) -> Operacao {
    Operacao::DefinirPlano {
        nome: estado.nome.clone(),
        inicio: estado.inicio,
        limite: estado.limite,
        fases: estado.fases.clone(),
        blocos: estado.blocos.clone(),
        dias_ativos: estado.dias_ativos.clone(),
        tempo_livre_minutos_semana: estado.tempo_livre_minutos_semana,
    }
}

/// As categorias antes dos registros delas.
fn por_simulados(
    categorias: BTreeMap<CategoriaDeSimuladoId, CategoriaDeSimulado>,
    simulados: BTreeMap<SimuladoId, Simulado>,
) -> impl Iterator<Item = Operacao> {
    let simulados = simulados.into_iter();
    categorias
        .into_iter()
        .map(|(id, c)| Operacao::CriarCategoriaDeSimulado(id, c))
        .chain(simulados.map(|(id, s)| Operacao::CriarSimulado(id, s)))
}

/// As respostas e os intervalos do plano que entra. A resposta sem dono fica de fora (D4 do plano
/// 13).
fn por_revisoes(plano: &Plano) -> Vec<Operacao> {
    let assuntos: BTreeSet<AssuntoId> = plano.filas.values().flatten().map(|a| a.id).collect();
    let com_dono = plano
        .revisoes
        .iter()
        .filter(|r| assuntos.contains(&r.assunto));
    let intervalos = plano.intervalos.clone();
    com_dono
        .map(|r| Operacao::MarcarRevisao(*r))
        .chain(intervalos.map(|dias| Operacao::DefinirIntervalos(Some(dias))))
        .collect()
}

/// As operações que trocam `estado` por `plano`: tiram as feitas (também as atividades), os
/// assuntos, as respostas das revisões, os intervalos, os lembretes, os simulados, as categorias e as
/// matérias de agora e põem as do plano. Num lote só, um desfazer volta ao estado de antes.
#[must_use]
pub fn importar(estado: &Estado, plano: Plano) -> Vec<Operacao> {
    let revisoes = por_revisoes(&plano);
    // um JSON do Plano 1 não tem blocos nem dias: entram os padrões
    let blocos = if plano.blocos.is_empty() {
        modelos::blocos_padrao()
    } else {
        plano.blocos
    };
    let dias_ativos = if plano.dias_ativos.is_empty() {
        modelos::dias_padrao()
    } else {
        plano.dias_ativos
    };
    // nem as categorias, que são da versão 9 do banco
    let categorias = if plano.categorias.is_empty() {
        (1..)
            .map(CategoriaId)
            .zip(modelos::categorias(Modelo::DoZero))
            .collect()
    } else {
        plano.categorias
    };
    let definir = Operacao::DefinirPlano {
        nome: plano.nome,
        inicio: plano.inicio,
        limite: plano.limite,
        fases: plano.fases,
        blocos,
        dias_ativos,
        tempo_livre_minutos_semana: plano.tempo_livre_minutos_semana,
    };
    // sem perfil no JSON, o da pessoa fica como está
    let perfil =
        (plano.perfil != Perfil::default()).then_some(Operacao::DefinirPerfil(plano.perfil));
    let por = plano
        .materias
        .into_iter()
        .map(|(id, m)| Operacao::CriarMateria(id, m))
        .chain(
            categorias
                .into_iter()
                .map(|(id, c)| Operacao::CriarCategoria(id, c)),
        )
        .chain(
            plano
                .lembretes
                .into_iter()
                .map(|(id, l)| Operacao::CriarLembrete(id, l)),
        )
        .chain(
            plano
                .lembretes_feitos
                .into_iter()
                .map(Operacao::MarcarLembrete),
        )
        .chain(por_simulados(plano.categorias_de_simulado, plano.simulados))
        .chain(
            plano
                .filas
                .into_values()
                .flatten()
                .map(|assunto| Operacao::InserirAssunto {
                    assunto,
                    antes_de: None,
                }),
        )
        .chain(plano.feitas.into_iter().map(Operacao::MarcarFeita))
        .chain(revisoes)
        .chain(
            plano
                .atividades_feitas
                .into_iter()
                .map(Operacao::MarcarAtividade),
        )
        .chain(plano.agendadas.into_iter().map(Operacao::Agendar))
        .chain(
            plano
                .dias_completos
                .into_iter()
                .map(Operacao::MarcarDiaCompleto),
        )
        .chain(
            plano
                .dia_resolvido
                .map(|d| Operacao::DefinirDiaResolvido(Some(d))),
        )
        .chain(plano.mudancas.into_iter().map(Operacao::MudarGrade))
        .chain(
            plano
                .dias_especiais
                .into_iter()
                .map(|e| Operacao::DefinirTipoDia {
                    dia: e.dia,
                    tipo: e.tipo,
                }),
        );
    tirar(estado)
        // as do plano novo; sem elas, os blocos dele valem desde o começo
        .chain([Operacao::DefinirRotinas(plano.rotinas), definir])
        .chain(perfil)
        .chain(por)
        .collect()
}

/// O próximo id de assunto livre: um depois do maior das filas, das feitas, das agendadas e das
/// respostas das revisões. As três ficam depois que o assunto sai, e um id reusado as herdaria.
#[must_use]
pub fn proximo_assunto(estado: &Estado) -> AssuntoId {
    let filas = estado.filas.values().flatten().map(|a| a.id.0);
    let maior = filas
        .chain(estado.feitas.iter().map(|f| f.tarefa.assunto.0))
        .chain(estado.agendadas.iter().map(|a| a.assunto.0))
        .chain(estado.revisoes.iter().map(|r| r.assunto.0))
        .max();
    // no teto do u32, repete o id e `InserirAssunto` recusa, em vez de estourar
    AssuntoId(maior.map_or(1, |m| m.saturating_add(1)))
}

/// Só entre as ativas: o nome da apagada pode ser de outra.
fn id_da_materia(estado: &Estado, nome: &str) -> Result<MateriaId, Erro> {
    estado
        .materias_ativas()
        .find_map(|(id, m)| (m.nome == nome).then_some(id))
        .ok_or_else(|| Erro::MateriaNaoEncontrada(nome.to_owned()))
}

/// Os assuntos da matéria com o nome exato `materia`, na ordem da fila. Só lê.
///
/// # Errors
/// Nenhuma matéria com esse nome.
pub fn assuntos_da_materia<'a>(estado: &'a Estado, materia: &str) -> Result<&'a [Assunto], Erro> {
    let id = id_da_materia(estado, materia)?;
    Ok(estado.filas.get(&id).map_or(&[], Vec::as_slice))
}

/// Quantas partes distintas, de 1 a `blocos`, do assunto estão em `feitas` (a mesma parte feita
/// em dois dias conta uma vez; parte além dos blocos atuais não conta). Só lê.
#[must_use]
pub fn partes_feitas(estado: &Estado, assunto: &Assunto) -> usize {
    estado
        .feitas
        .iter()
        .map(|f| f.tarefa)
        .filter(|t| t.assunto == assunto.id && (1..=assunto.blocos).contains(&t.parte))
        .map(|t| t.parte)
        .collect::<BTreeSet<_>>()
        .len()
}

/// As operações que criam `nomes`, em ordem, no fim da fila da matéria com o nome exato
/// `materia`, com ids novos. Ler `estado` e gravar o lote precisam ser a mesma transação
/// (`Banco::criar_assuntos`), senão outro processo pode pegar os mesmos ids.
///
/// # Errors
/// Nenhuma matéria com esse nome.
pub fn criar_assuntos(
    estado: &Estado,
    materia: &str,
    nomes: Vec<String>,
    blocos: u8,
) -> Result<Vec<Operacao>, Erro> {
    let id = id_da_materia(estado, materia)?;
    let primeiro = proximo_assunto(estado).0;
    Ok(nomes
        .into_iter()
        .zip(primeiro..)
        .map(|(nome, n)| Operacao::InserirAssunto {
            assunto: Assunto {
                id: AssuntoId(n),
                materia: id,
                nome,
                blocos,
                adiamentos: 0,
                tipo: TipoAssunto::Aula,
            },
            antes_de: None,
        })
        .collect())
}

/// As linhas de uma lista colada que viram assuntos: sem as vazias, sem os espaços das pontas e
/// sem a contagem do começo (nome repetido fica). A regra de `assuntos_colados`; a interface a
/// usa para a contagem e a prévia antes de gravar. Só lê.
#[must_use]
pub fn linhas_da_lista(texto: &str) -> Vec<String> {
    texto
        .lines()
        .map(str::trim)
        .filter(|linha| !linha.is_empty())
        .map(|linha| sem_contagem(linha).to_owned())
        .collect()
}

/// A linha sem "Semana 1 —" e depois sem "1.", uma vez cada; inteira se não sobraria nada.
fn sem_contagem(linha: &str) -> &str {
    let sem_semana = linha
        .split_at_checked("semana".len())
        .filter(|(semana, _)| semana.eq_ignore_ascii_case("semana"))
        .and_then(|(_, resto)| sem_numero(resto.trim_start()))
        .unwrap_or(linha);
    let nome = sem_numero(sem_semana).unwrap_or(sem_semana);
    if nome.is_empty() { linha } else { nome }
}

/// O que vem depois de um número de 1 a 3 algarismos e do separador dele. Sem o espaço depois do
/// separador (menos no `)`) o número é do nome: "1.1 Razões".
fn sem_numero(texto: &str) -> Option<&str> {
    let resto = texto.trim_start_matches(|c: char| c.is_ascii_digit());
    if !(1..=3).contains(&(texto.len() - resto.len())) {
        return None;
    }
    let mut sinais = resto.trim_start().chars();
    let sinal = sinais.next()?;
    let depois = sinais.as_str();
    let separa = match sinal {
        ')' => true,
        '.' | '-' | '–' | '—' | ':' => depois.starts_with(char::is_whitespace),
        _ => false,
    };
    separa.then(|| depois.trim_start())
}

/// As operações de uma lista colada, um assunto por linha, no fim da fila da matéria `materia`:
/// linhas vazias são ignoradas, os espaços das pontas saem, nome repetido entra, e tudo vai
/// num lote só (mesma regra de transação de `criar_assuntos`).
///
/// # Errors
/// Matéria que não existe ou foi apagada, ou lista sem nenhuma linha com texto (`Erro::LoteVazio`).
pub fn assuntos_colados(
    estado: &Estado,
    materia: MateriaId,
    texto: &str,
    tipo: TipoAssunto,
    blocos: u8,
) -> Result<Vec<Operacao>, Erro> {
    let nome_da_materia = &estado
        .materias_ativas()
        .find(|(id, _)| *id == materia)
        .ok_or(Erro::MateriaInexistente(materia))?
        .1
        .nome;
    let nomes = linhas_da_lista(texto);
    if nomes.is_empty() {
        return Err(Erro::LoteVazio);
    }
    let mut operacoes = criar_assuntos(estado, nome_da_materia, nomes, blocos)?;
    for operacao in &mut operacoes {
        if let Operacao::InserirAssunto { assunto, .. } = operacao {
            assunto.tipo = tipo;
        }
    }
    Ok(operacoes)
}
