//! Toda mudança no plano é uma operação com inversa (`docs/sistema/operacoes-desfazer-ia.md`).

use serde::{Deserialize, Serialize};

use crate::banco::Erro;
use jiff::civil::{Date, Weekday};

use crate::modelo::{
    Assunto, AssuntoId, Bloco, Estado, Fase, Materia, MateriaId, Perfil, Plano, Tarefa, TipoAssunto,
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Operacao {
    CriarAssunto(Assunto),
    RemoverAssunto(AssuntoId),
    MarcarFeita(Tarefa),
    /// A inversa de `MarcarFeita`.
    DesmarcarFeita(Tarefa),
    CriarMateria(MateriaId, Materia),
    /// Os assuntos da matéria ficam; o que fazer com eles é decisão da tela que remover.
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
    /// Nome e aniversário da pessoa; a inversa é o perfil de antes.
    DefinirPerfil(Perfil),
}

/// Limite do nome da matéria, em caracteres (`docs/sistema/modelo-de-dados.md`).
const NOME_MATERIA: usize = 24;

/// Limite do nome da pessoa, em caracteres.
const NOME_PESSOA: usize = 40;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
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
            Operacao::CriarAssunto(a) => Operacao::RemoverAssunto(a.id),
            Operacao::RemoverAssunto(id) => antes
                .filas
                .values()
                .flatten()
                .find(|a| a.id == *id)
                .map_or_else(|| self.clone(), |a| Operacao::CriarAssunto(a.clone())),
            Operacao::MarcarFeita(t) => Operacao::DesmarcarFeita(*t),
            Operacao::DesmarcarFeita(t) => Operacao::MarcarFeita(*t),
            Operacao::CriarMateria(id, _) => Operacao::RemoverMateria(*id),
            Operacao::RemoverMateria(id) => antes
                .materias
                .get(id)
                .map_or_else(|| self.clone(), |m| Operacao::CriarMateria(*id, m.clone())),
            Operacao::DefinirPlano { .. } => Operacao::DefinirPlano {
                nome: antes.nome.clone(),
                inicio: antes.inicio,
                limite: antes.limite,
                fases: antes.fases.clone(),
                blocos: antes.blocos.clone(),
                dias_ativos: antes.dias_ativos.clone(),
                tempo_livre_minutos_semana: antes.tempo_livre_minutos_semana,
            },
            Operacao::DefinirPerfil(_) => Operacao::DefinirPerfil(antes.perfil.clone()),
        }
    }

    /// As regras de entrada, só para operações novas (`Banco` chama antes de gravar um lote).
    /// Desfazer e refazer não validam: dado gravado antes de uma regra existir tem que voltar.
    ///
    /// # Errors
    /// Assunto sem nome ou com 0 blocos; nome de matéria vazio, longo ou repetido; nome da
    /// pessoa com mais de 40 caracteres; plano sem bloco, sem dia de estudo ou com blocos que
    /// se sobrepõem, ou com fases fora de ordem.
    pub fn validar(&self, estado: &Estado) -> Result<(), Erro> {
        match self {
            Operacao::CriarAssunto(a) => {
                if a.nome.trim().is_empty() {
                    return Err(Erro::AssuntoSemNome);
                }
                if a.blocos == 0 {
                    return Err(Erro::AssuntoSemBlocos(a.nome.clone()));
                }
            }
            Operacao::CriarMateria(_, m) => {
                if m.nome.trim().is_empty() || m.nome.chars().count() > NOME_MATERIA {
                    return Err(Erro::NomeDeMateriaInvalido(m.nome.clone()));
                }
                if estado.materias.values().any(|outra| outra.nome == m.nome) {
                    return Err(Erro::NomeDeMateriaRepetido(m.nome.clone()));
                }
            }
            Operacao::DefinirPerfil(perfil) => {
                if perfil.nome.chars().count() > NOME_PESSOA {
                    return Err(Erro::NomeLongo);
                }
            }
            Operacao::DefinirPlano {
                inicio,
                limite,
                fases,
                blocos,
                dias_ativos,
                ..
            } => {
                if blocos.is_empty() {
                    return Err(Erro::SemBloco);
                }
                if dias_ativos.is_empty() {
                    return Err(Erro::SemDia);
                }
                // em ordem de horário, cada bloco começa depois de o anterior terminar
                let mut por_horario: Vec<&Bloco> = blocos.iter().collect();
                por_horario.sort_by_key(|b| (b.inicio, b.fim));
                if por_horario.windows(2).any(|par| par[1].inicio < par[0].fim) {
                    return Err(Erro::BlocosSobrepostos);
                }
                // cada fase com início antes do fim, e as fases em ordem, sem sobreposição
                let em_ordem = fases.iter().all(|f| f.inicio <= f.fim)
                    && fases.windows(2).all(|par| par[0].fim < par[1].inicio);
                if inicio > limite || !em_ordem {
                    return Err(Erro::FasesInvalidas);
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// Aplica no estado, ou recusa sem mudar nada. Só recusa o que deixaria o estado
    /// incoerente; as regras de entrada ficam em `validar`.
    ///
    /// Filas e feitas ficam em ordem (de id e de tarefa), e é a ordem que devolve um item
    /// removido ao lugar certo ao desfazer.
    /// shortcut: a fila em ordem de id não deixa reordenar; quando existir `MoverAssunto`,
    /// `CriarAssunto` precisa levar a posição.
    ///
    /// # Errors
    /// Assunto repetido ou inexistente; tarefa já feita ou não feita; matéria repetida ou
    /// inexistente.
    pub fn aplicar(&self, estado: &mut Estado) -> Result<(), Erro> {
        match self {
            Operacao::CriarAssunto(a) => {
                if estado.filas.values().flatten().any(|b| b.id == a.id) {
                    return Err(Erro::AssuntoJaExiste(a.id));
                }
                let fila = estado.filas.entry(a.materia).or_default();
                let i = fila.partition_point(|b| b.id < a.id);
                fila.insert(i, a.clone());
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
            Operacao::MarcarFeita(t) => {
                let i = estado.feitas.partition_point(|f| f < t);
                if estado.feitas.get(i) == Some(t) {
                    return Err(Erro::TarefaJaFeita(*t));
                }
                estado.feitas.insert(i, *t);
            }
            Operacao::DesmarcarFeita(t) => {
                let i = estado
                    .feitas
                    .iter()
                    .position(|f| f == t)
                    .ok_or(Erro::TarefaNaoFeita(*t))?;
                estado.feitas.remove(i);
            }
            Operacao::CriarMateria(id, m) => {
                if estado.materias.contains_key(id) {
                    return Err(Erro::MateriaJaExiste(*id));
                }
                estado.materias.insert(*id, m.clone());
            }
            Operacao::RemoverMateria(id) => {
                estado
                    .materias
                    .remove(id)
                    .ok_or(Erro::MateriaInexistente(*id))?;
            }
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
            Operacao::DefinirPerfil(perfil) => estado.perfil.clone_from(perfil),
        }
        Ok(())
    }
}

/// As operações que trocam `estado` por `plano`: tiram as feitas, os assuntos e as matérias
/// de agora e põem as do plano. Num lote só, um desfazer volta ao estado de antes.
#[must_use]
pub fn importar(estado: &Estado, plano: Plano) -> Vec<Operacao> {
    let tirar = estado
        .feitas
        .iter()
        .map(|t| Operacao::DesmarcarFeita(*t))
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
        );
    let definir = Operacao::DefinirPlano {
        nome: plano.nome,
        inicio: plano.inicio,
        limite: plano.limite,
        fases: plano.fases,
        blocos: plano.blocos,
        dias_ativos: plano.dias_ativos,
        tempo_livre_minutos_semana: plano.tempo_livre_minutos_semana,
    };
    let perfil = Operacao::DefinirPerfil(plano.perfil);
    let por = plano
        .materias
        .into_iter()
        .map(|(id, m)| Operacao::CriarMateria(id, m))
        .chain(
            plano
                .filas
                .into_values()
                .flatten()
                .map(Operacao::CriarAssunto),
        )
        .chain(plano.feitas.into_iter().map(Operacao::MarcarFeita));
    tirar.chain([definir, perfil]).chain(por).collect()
}

/// O próximo id de assunto livre: um depois do maior das filas e das feitas. As feitas ficam
/// depois que o assunto sai, e um id reusado herdaria as feitas do assunto apagado.
#[must_use]
pub fn proximo_assunto(estado: &Estado) -> AssuntoId {
    let filas = estado.filas.values().flatten().map(|a| a.id.0);
    let maior = filas.chain(estado.feitas.iter().map(|t| t.assunto.0)).max();
    // no teto do u32, repete o id e `CriarAssunto` recusa, em vez de estourar
    AssuntoId(maior.map_or(1, |m| m.saturating_add(1)))
}

fn id_da_materia(estado: &Estado, nome: &str) -> Result<MateriaId, Erro> {
    estado
        .materias
        .iter()
        .find_map(|(id, m)| (m.nome == nome).then_some(*id))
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
        .filter(|t| t.assunto == assunto.id && (1..=assunto.blocos).contains(&t.parte))
        .map(|t| t.parte)
        .collect::<std::collections::BTreeSet<_>>()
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
        .map(|(nome, n)| {
            Operacao::CriarAssunto(Assunto {
                id: AssuntoId(n),
                materia: id,
                nome,
                blocos,
                adiamentos: 0,
                tipo: TipoAssunto::Aula,
            })
        })
        .collect())
}
