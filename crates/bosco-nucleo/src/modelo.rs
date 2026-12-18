//! O plano em memória, com os nomes do glossário (`docs/sistema/glossario.md`).

use std::collections::BTreeMap;

use jiff::civil::{Date, Weekday};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct MateriaId(pub u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct AssuntoId(pub u32);

/// O nome é escolhido pela pessoa; ícone e cor (`docs/sistema/modelo-de-dados.md`) entram
/// quando a tela precisar.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Materia {
    /// De 1 a 24 caracteres, sem repetir entre matérias (`Operacao::CriarMateria`).
    pub nome: String,
}

/// Unidade de conteúdo da fila de uma matéria.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Assunto {
    pub id: AssuntoId,
    pub materia: MateriaId,
    pub nome: String,
    /// Quantos blocos o assunto ocupa (regra 4).
    pub blocos: u8,
    /// Vezes seguidas que foi adiado (regra 7).
    pub adiamentos: u8,
}

/// O que uma célula (dia × bloco) da grade semanal recebe.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Conteudo {
    Materia(MateriaId),
    Revisao,
    Simulado,
    AtividadeFixa(String),
    Livre,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Celula {
    #[serde(with = "dia_iso")]
    pub dia_semana: Weekday,
    /// Posição do bloco no dia, a partir de 0 (Manhã).
    pub bloco: u8,
    pub conteudo: Conteudo,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TipoFase {
    Conteudo,
    SoSimulados,
    Folga,
}

/// Trecho do plano. `grade: None` herda a grade da fase anterior.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fase {
    pub inicio: Date,
    pub fim: Date,
    pub tipo: TipoFase,
    pub grade: Option<Vec<Celula>>,
}

/// Um assunto (ou uma parte dele) encaixado num bloco de um dia.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct Tarefa {
    pub dia: Date,
    pub bloco: u8,
    pub assunto: AssuntoId,
    /// Parte do assunto, de 1 a `blocos`.
    pub parte: u8,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Plano {
    pub inicio: Date,
    /// Data limite: o evento que fecha o plano.
    pub limite: Date,
    /// Em ordem de data, sem sobreposição.
    pub fases: Vec<Fase>,
    /// Vazio nos estados gravados antes de a matéria ter nome.
    #[serde(default)]
    pub materias: BTreeMap<MateriaId, Materia>,
    pub filas: BTreeMap<MateriaId, Vec<Assunto>>,
    /// Tarefas feitas; ficam na data em que foram feitas (regra 2).
    pub feitas: Vec<Tarefa>,
    /// Tempo livre planejado: total de blocos por semana que o motor não enche.
    pub tempo_livre_blocos_semana: u8,
}

/// O estado que o motor recebe e as operações alteram. As `feitas` já vivem no `Plano`,
/// então o estado é o próprio plano.
pub type Estado = Plano;

/// O plano em JSON, como o `bosco-mcp --importar` lê de um arquivo.
impl std::str::FromStr for Plano {
    type Err = crate::banco::Erro;

    fn from_str(json: &str) -> Result<Plano, Self::Err> {
        Ok(serde_json::from_str(json)?)
    }
}

/// O `Weekday` do jiff não tem serde: no JSON o dia vai como número ISO 8601 (1 = segunda).
mod dia_iso {
    use jiff::civil::Weekday;
    use serde::{Deserialize, Deserializer, Serializer, de::Error};

    #[allow(clippy::trivially_copy_pass_by_ref)] // o `serde(with)` exige receber por referência
    pub fn serialize<S: Serializer>(dia: &Weekday, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_i8(dia.to_monday_one_offset())
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Weekday, D::Error> {
        Weekday::from_monday_one_offset(i8::deserialize(d)?).map_err(D::Error::custom)
    }
}
