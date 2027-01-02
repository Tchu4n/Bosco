//! O plano em memória, com os nomes do glossário (`docs/sistema/glossario.md`).

use std::collections::{BTreeMap, BTreeSet};

use jiff::civil::{Date, Time, Weekday};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct MateriaId(pub u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct AssuntoId(pub u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct CategoriaId(pub u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct LembreteId(pub u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct CategoriaDeSimuladoId(pub u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct SimuladoId(pub u32);

/// Quem estuda: o nome e, se a pessoa quiser, o aniversário (`docs/sistema/modelo-de-dados.md`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct Perfil {
    /// Até 40 caracteres (`Operacao::DefinirPerfil`); vazio enquanto a pessoa não disse.
    pub nome: String,
    pub aniversario: Option<Aniversario>,
}

/// Dia e mês, sem ano.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct Aniversario {
    pub dia: i8,
    pub mes: i8,
}

/// Um período do dia com horário (Manhã, Tarde, Noite). As `Tarefa`s usam a posição dele na lista
/// dos blocos do dia; a grade, a `Linha`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct Bloco {
    pub nome: String,
    pub inicio: Time,
    pub fim: Time,
}

impl Bloco {
    /// A duração, em minutos; 0 se o fim não for depois do início.
    #[must_use]
    pub fn minutos(&self) -> u16 {
        let dif = self.fim - self.inicio;
        let minutos = i64::from(dif.get_hours()) * 60 + dif.get_minutes();
        u16::try_from(minutos).unwrap_or(0)
    }
}

/// O nome é escolhido pela pessoa, e o ícone e a cor também.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct Materia {
    /// De 1 a 24 caracteres, sem espaços nas pontas e sem repetir entre as ativas, sem olhar
    /// maiúsculas (`Operacao::CriarMateria`).
    pub nome: String,
    /// Nome do ícone Phosphor; vazio nas matérias gravadas antes de o ícone existir.
    #[serde(default)]
    pub icone: String,
    /// Nome do token de cor do tema, como `materia/mat` (decisão D3 do plano 2).
    #[serde(default)]
    pub cor: String,
    /// O dia em que foi apagada: dali em diante os blocos dela valem como livres e a fila não anda
    /// (`motor`). Nada é removido, e o que veio antes fica como era.
    #[serde(default)]
    pub apagada: Option<Date>,
}

/// O que o assunto pede da pessoa; Aula é o padrão.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub enum TipoAssunto {
    #[default]
    Aula,
    Questoes,
    Leitura,
    Projeto,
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
    #[serde(default)]
    pub tipo: TipoAssunto,
}

/// O que uma célula (dia × bloco) da grade semanal recebe.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub enum Conteudo {
    Materia(MateriaId),
    Revisao,
    Simulado,
    AtividadeFixa(String),
    Livre,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct Celula {
    /// O dia da semana como número ISO 8601 (1 = segunda), como o serde o escreve.
    #[serde(with = "dia_iso")]
    #[cfg_attr(feature = "specta", specta(type = u8))]
    pub dia_semana: Weekday,
    /// Na grade gravada, a linha do bloco (`Linha`); no que o `motor` devolve, a posição dele no
    /// dia, a partir de 0 (Manhã).
    pub bloco: u8,
    pub conteudo: Conteudo,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub enum TipoFase {
    Conteudo,
    SoSimulados,
    Folga,
}

/// Trecho do plano. `grade: None` herda a grade da fase anterior.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct Fase {
    /// Como a pessoa chama a fase ("1º semestre"); vazio nas fases gravadas antes de ela ter nome.
    #[serde(default)]
    pub nome: String,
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

/// Uma tarefa feita. No JSON, os campos da tarefa e os minutos ficam lado a lado, como antes de os
/// minutos existirem.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Feita {
    #[serde(flatten)]
    pub tarefa: Tarefa,
    /// Os que o Hoje mostrava nela ao ser marcada; 0 (gravada antes de o campo existir) vale a
    /// duração do bloco dela naquele dia (`motor::minutos_da_feita`).
    #[serde(default)]
    pub minutos: u16,
}

/// Sem os minutos: como as gravadas antes de eles existirem.
impl From<Tarefa> for Feita {
    fn from(tarefa: Tarefa) -> Feita {
        Feita { tarefa, minutos: 0 }
    }
}

/// Uma atividade fixa feita, com o nome e a duração que o bloco tinha naquele dia: a grade e os
/// horários podem mudar depois (D11 do plano 6).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct AtividadeFeita {
    pub dia: Date,
    pub bloco: u8,
    pub nome: String,
    pub minutos: u16,
}

/// Uma parte de assunto presa a um dia e bloco: sai do fluxo da fila e o motor a põe ali
/// (decisão D2 do plano 3). `parte` conta de 1, como em `Tarefa`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct Agendada {
    pub assunto: AssuntoId,
    pub parte: u8,
    pub dia: Date,
    pub bloco: u8,
    /// A duração do bloco para o qual a tarefa foi planejada; 0 (operação gravada antes de o
    /// campo existir) vale a duração do bloco em que ela está presa.
    #[serde(default)]
    pub minutos: u16,
}

/// A categoria de um lembrete, criada pela pessoa ou pelo modelo do plano.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct Categoria {
    pub nome: String,
    /// Um dos `modelos::ICONES_DE_CATEGORIA`.
    pub icone: String,
}

/// O que a pessoa anotou em Pendências (`docs/sistema/pendencias-notificacoes.md`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct Lembrete {
    pub texto: String,
    /// O "Link ou referência"; vazio se não há.
    pub referencia: String,
    /// Obrigatória na questão.
    pub materia: Option<MateriaId>,
    pub criado: Date,
    pub tipo: TipoDeLembrete,
    /// O dia em que foi apagado: some das telas, e as vezes feitas ficam.
    pub apagado: Option<Date>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub enum TipoDeLembrete {
    /// Uma questão errada, que volta nos blocos de Revisão.
    Questao,
    Tarefa {
        categoria: CategoriaId,
        /// O prazo; com repetição, a primeira data da série.
        desde: Date,
        repete: Repeticao,
        /// O último dia em que vale. Sem repetição, só pode ser o próprio `desde` (D3 do plano 12).
        ate: Option<Date>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub enum Repeticao {
    Nao,
    TodoDia,
    /// No dia da semana de `desde`.
    TodaSemana,
    /// No dia do mês de `desde`; num mês mais curto, no último.
    TodoMes,
}

/// Uma vez concluída de um lembrete.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct LembreteFeito {
    pub lembrete: LembreteId,
    /// A data em que ele caiu; na questão, o dia que a tela mostrava ao marcar (D1 do plano 12).
    pub vez: Date,
    /// O dia em que foi marcado.
    pub dia: Date,
    /// "Errei de novo": a questão volta na semana seguinte.
    pub errou: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub enum RespostaDaRevisao {
    Revisou,
    /// "Rever de novo": volta na semana seguinte.
    VaiRever,
    Dispensou,
}

/// O que a pessoa respondeu à revisão de um assunto (`docs/sistema/revisao.md`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct RevisaoRespondida {
    pub assunto: AssuntoId,
    pub dia: Date,
    pub resposta: RespostaDaRevisao,
}

/// O que a pessoa compara nos simulados, como "ENEM" (`docs/sistema/simulados-e-provas.md`). Não tem
/// relação com a `Categoria` dos lembretes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct CategoriaDeSimulado {
    pub nome: String,
    pub formato: Formato,
    /// O dia em que foi apagada: some das telas com os registros dela, que não mudam.
    pub apagada: Option<Date>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub enum Formato {
    /// Na ordem da tela.
    Areas(Vec<Area>),
    Inteira {
        questoes: u16,
        /// A meta de tempo, em minutos.
        meta: Option<u16>,
    },
}

impl Formato {
    /// A área pode ter acertos; a da prova inteira é a 0.
    pub(crate) fn tem(&self, area: u8) -> bool {
        match self {
            Formato::Areas(areas) => areas.iter().any(|a| a.id == area),
            Formato::Inteira { .. } => area == 0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct Area {
    /// De 1 em diante, só nesta categoria: os registros apontam para ele, e não para o nome.
    pub id: u8,
    pub nome: String,
    /// Nome do token de cor do tema, como em `Materia`.
    pub cor: String,
    pub questoes: u16,
}

/// Uma vez que a pessoa sentou para fazer uma prova, ou parte dela (D1 do plano 14).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct Simulado {
    pub categoria: CategoriaDeSimuladoId,
    pub prova: String,
    pub data: Date,
    pub minutos: Option<u16>,
    /// Em ordem de área, só as feitas; vazio se a prova só foi marcada como feita.
    pub acertos: Vec<Acerto>,
    /// O dia em que foi apagado.
    pub apagado: Option<Date>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct Acerto {
    /// O `Area::id`; 0 é a prova inteira.
    pub area: u8,
    pub certas: u16,
    /// O total daquela vez, que pode não ser o da categoria.
    pub questoes: u16,
}

/// Os dias, depois de visto o assunto, em que a revisão dele abre, se a pessoa não escolheu outros.
pub(crate) const INTERVALOS_PADRAO: [u16; 2] = [7, 30];

/// Até quando uma `MudancaNaGrade` vale (decisão D1 do plano 4).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub enum Ate {
    /// Só até este dia (o próprio dia, ou o mais tarde dos dois de uma troca).
    Dia(Date),
    /// Até o fim da fase que começa em `inicio`; `fim` é a data de fim que ela tinha quando a
    /// mudança foi gravada, e vale quando nenhuma fase começa mais em `inicio`.
    FimDaFase { inicio: Date, fim: Date },
    /// Sem fim: vale até a data limite e também na projeção depois dela.
    Sempre,
}

impl Ate {
    /// O último dia em que a mudança vale: `None` em `Sempre`. Em `FimDaFase`, o `fim` atual da
    /// fase que começa em `inicio`, ou o `fim` guardado se nenhuma fase começa mais ali.
    #[must_use]
    pub fn ultimo_dia(&self, plano: &Plano) -> Option<Date> {
        match self {
            Ate::Dia(dia) => Some(*dia),
            Ate::FimDaFase { inicio, fim } => Some(
                plano
                    .fases
                    .iter()
                    .find(|f| f.inicio == *inicio)
                    .map_or(*fim, |f| f.fim),
            ),
            Ate::Sempre => None,
        }
    }
}

/// Uma regra por cima da grade da fase, guardada na ordem em que foi gravada; vale a última.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub enum MudancaNaGrade {
    /// Neste bloco, nos dias da semana iguais ao de `desde`, vale este conteúdo.
    Celula {
        desde: Date,
        ate: Ate,
        bloco: Linha,
        conteudo: Conteudo,
    },
    /// Cada um dos dois dias da semana recebe o que o outro teria, na mesma semana.
    Troca {
        desde: Date,
        ate: Ate,
        /// O dia da semana como número ISO 8601 (1 = segunda), como em `Celula`.
        #[serde(with = "dia_iso")]
        #[cfg_attr(feature = "specta", specta(type = u8))]
        a: Weekday,
        #[serde(with = "dia_iso")]
        #[cfg_attr(feature = "specta", specta(type = u8))]
        b: Weekday,
    },
}

/// O número da linha do bloco na grade: não muda quando ele troca de lugar no dia. Não é a posição
/// dele; quem traduz é o `motor`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct Linha(pub u8);

/// Um bloco numa rotina, com a linha dele na grade.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlocoDaRotina {
    pub linha: Linha,
    pub bloco: Bloco,
    /// Se o bloco foi cortado no meio, a duração, em minutos, que ele tinha antes.
    #[serde(default)]
    pub cortado: Option<u16>,
}

/// De `desde` em diante, estes blocos (em ordem de horário), dias de estudo e tempo livre.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RotinaDoPlano {
    pub desde: Date,
    pub blocos: Vec<BlocoDaRotina>,
    #[serde(with = "dias_iso")]
    pub dias_ativos: Vec<Weekday>,
    pub tempo_livre_minutos_semana: u16,
}

/// O que um dia é por cima da grade: o dia normal não é gravado.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub enum TipoDia {
    Normal,
    Simulado,
    Folga,
    Revisao,
}

/// Um dia que não segue a grade: só vale naquela data.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct DiaEspecial {
    pub dia: Date,
    pub tipo: TipoDia,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Plano {
    /// Como a pessoa chama o plano; vazio nos estados gravados antes de o nome existir.
    #[serde(default)]
    pub nome: String,
    #[serde(default)]
    pub perfil: Perfil,
    /// Os blocos com que o plano começou, em ordem e sem se sobrepor; o índice é a posição no dia e
    /// também a linha na grade. Depois da primeira mudança valem os de `rotinas`, como nos dias de
    /// estudo e no tempo livre.
    #[serde(default)]
    pub blocos: Vec<Bloco>,
    /// Os dias da semana em que a pessoa estuda.
    #[serde(default, with = "dias_iso")]
    pub dias_ativos: Vec<Weekday>,
    pub inicio: Date,
    /// Data limite: o evento que fecha o plano.
    pub limite: Date,
    /// Em ordem de data, sem sobreposição.
    pub fases: Vec<Fase>,
    /// Todas, também as apagadas (`materias_ativas`). Vazio nos estados gravados antes de a
    /// matéria ter nome.
    #[serde(default)]
    pub materias: BTreeMap<MateriaId, Materia>,
    pub filas: BTreeMap<MateriaId, Vec<Assunto>>,
    /// Tarefas feitas; ficam na data em que foram feitas (regra 2).
    pub feitas: Vec<Feita>,
    /// Tempo livre planejado, em minutos por semana: o motor deixa sem assunto os últimos
    /// blocos de matéria da semana até somar esse tempo. O JSON do Plano 1 tinha
    /// `tempo_livre_blocos_semana`, que é ignorado: vira 0 (decisão D2 do plano 2).
    #[serde(default)]
    pub tempo_livre_minutos_semana: u16,
    /// Em ordem; no máximo uma por (assunto, parte).
    #[serde(default)]
    pub agendadas: Vec<Agendada>,
    /// Os dias dourados, em ordem.
    #[serde(default)]
    pub dias_completos: Vec<Date>,
    /// O último dia cujas tarefas abertas já foram respondidas no "Ficou de ontem".
    #[serde(default)]
    pub dia_resolvido: Option<Date>,
    /// As mudanças na grade, em ordem de gravação.
    #[serde(default)]
    pub mudancas: Vec<MudancaNaGrade>,
    /// Os dias de simulado ou folga, em ordem de dia; o dia normal não entra.
    #[serde(default)]
    pub dias_especiais: Vec<DiaEspecial>,
    /// No máximo uma por (dia, bloco).
    #[serde(default)]
    pub atividades_feitas: BTreeSet<AtividadeFeita>,
    /// Em ordem de `desde`; vazia até a primeira mudança. A primeira vale também antes do `desde`
    /// dela.
    #[serde(default)]
    pub rotinas: Vec<RotinaDoPlano>,
    #[serde(default)]
    pub categorias: BTreeMap<CategoriaId, Categoria>,
    /// Todos, também os apagados.
    #[serde(default)]
    pub lembretes: BTreeMap<LembreteId, Lembrete>,
    /// No máximo um por (lembrete, vez).
    #[serde(default)]
    pub lembretes_feitos: BTreeSet<LembreteFeito>,
    /// No máximo uma por (assunto, dia). As de um assunto apagado ficam (D4 do plano 13).
    #[serde(default)]
    pub revisoes: BTreeSet<RevisaoRespondida>,
    /// Em ordem; vazio é "nenhum", e `None`, o padrão (`intervalos_das_revisoes`).
    #[serde(default)]
    pub intervalos: Option<Vec<u16>>,
    /// Todas, também as apagadas.
    #[serde(default)]
    pub categorias_de_simulado: BTreeMap<CategoriaDeSimuladoId, CategoriaDeSimulado>,
    /// Todos, também os apagados.
    #[serde(default)]
    pub simulados: BTreeMap<SimuladoId, Simulado>,
}

impl Plano {
    /// As matérias que não foram apagadas, na ordem do id: as que a pessoa e a IA podem escolher.
    pub fn materias_ativas(&self) -> impl Iterator<Item = (MateriaId, &Materia)> {
        self.materias
            .iter()
            .filter(|(_, m)| m.apagada.is_none())
            .map(|(id, m)| (*id, m))
    }

    /// Os intervalos das revisões que valem: os da pessoa ou o padrão.
    #[must_use]
    pub fn intervalos_das_revisoes(&self) -> &[u16] {
        self.intervalos.as_deref().unwrap_or(&INTERVALOS_PADRAO)
    }

    /// Esta tarefa, neste dia e bloco, está feita.
    #[must_use]
    pub fn esta_feita(&self, tarefa: &Tarefa) -> bool {
        self.feitas.iter().any(|f| f.tarefa == *tarefa)
    }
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
pub(crate) mod dia_iso {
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

/// Uma lista de dias da semana, cada um como número ISO 8601.
pub(crate) mod dias_iso {
    use jiff::civil::Weekday;
    use serde::{Deserialize, Deserializer, Serializer, de::Error, ser::SerializeSeq};

    pub fn serialize<S: Serializer>(dias: &[Weekday], s: S) -> Result<S::Ok, S::Error> {
        let mut seq = s.serialize_seq(Some(dias.len()))?;
        for dia in dias {
            seq.serialize_element(&dia.to_monday_one_offset())?;
        }
        seq.end()
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<Weekday>, D::Error> {
        Vec::<i8>::deserialize(d)?
            .into_iter()
            .map(|n| Weekday::from_monday_one_offset(n).map_err(D::Error::custom))
            .collect()
    }
}
