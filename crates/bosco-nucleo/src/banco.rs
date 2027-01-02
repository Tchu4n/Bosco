//! SQLite com registro de operações (ADR-003): cada escrita é um lote de operações com as
//! inversas, numa transação `IMMEDIATE`.

use std::fmt;
use std::path::Path;
use std::time::{Duration, Instant};

use rusqlite::{Connection, Transaction, TransactionBehavior, params};

use jiff::civil::{Date, DateTime};

use crate::exemplo;
use crate::historico::{Gravado, Historico, Impedimento, Registro};
use crate::horarios::HojeNaoDa;
use crate::modelo::{
    Agendada, AssuntoId, CategoriaId, Estado, LembreteId, MateriaId, Plano, Tarefa, TipoAssunto,
};
use crate::motor::{self, Hoje};
use crate::ontem;
use crate::operacoes::{self, Autor, Lote, Operacao};
use crate::rascunho::Rascunho;
use crate::tabelas;

/// Versão do esquema que este código usa (`PRAGMA user_version`).
const VERSAO: u32 = 11;

/// Índice, em `MIGRACOES`, da migração que leva o plano do JSON de `estado` para as tabelas:
/// depois de todo o SQL, `tabelas::copiar_estado_antigo` converte o que o banco já tinha (só
/// no fim, porque `tabelas::gravar` escreve também nas tabelas das migrações seguintes).
const MIGRACAO_DAS_TABELAS: usize = 2;

/// Índice da migração que cria as tabelas dos lembretes: quem vem de antes dela ganha a "Aula".
const MIGRACAO_DOS_LEMBRETES: usize = 8;

/// Migrações em ordem; a de índice `i` leva o esquema da versão `i` à `i + 1`.
const MIGRACOES: [&str; VERSAO as usize] = [
    // 1: o estado do plano ia inteiro em JSON numa linha (`estado`); a migração 3 o levou para as
    // tabelas do modelo.
    "CREATE TABLE estado (id INTEGER PRIMARY KEY CHECK (id = 1), dados TEXT NOT NULL);
     CREATE TABLE operacao (
         id INTEGER PRIMARY KEY,
         lote INTEGER NOT NULL,
         autor TEXT NOT NULL,
         quando TEXT NOT NULL,
         dados TEXT NOT NULL,
         inversa TEXT NOT NULL
     );",
    // 2: marca os lotes desfeitos, para o refazer saber o que voltar.
    "ALTER TABLE operacao ADD COLUMN desfeita INTEGER NOT NULL DEFAULT 0;",
    // 3: o plano sai do JSON de `estado` para as tabelas do modelo; depois do SQL, o código
    // copia o JSON antigo e apaga `estado` (`tabelas::copiar_estado_antigo`). Tabela nova do
    // modelo é só mais SQL aqui. Sem chaves estrangeiras: o plano é regravado inteiro por lote.
    "CREATE TABLE plano (
         id INTEGER PRIMARY KEY CHECK (id = 1),
         nome TEXT NOT NULL,
         inicio TEXT NOT NULL,
         limite TEXT NOT NULL,
         tempo_livre_minutos_semana INTEGER NOT NULL
     );
     CREATE TABLE perfil (
         id INTEGER PRIMARY KEY CHECK (id = 1),
         nome TEXT NOT NULL,
         aniversario_dia INTEGER,
         aniversario_mes INTEGER
     );
     CREATE TABLE bloco (
         posicao INTEGER PRIMARY KEY,
         nome TEXT NOT NULL,
         inicio TEXT NOT NULL,
         fim TEXT NOT NULL
     );
     CREATE TABLE dia_ativo (
         ordem INTEGER PRIMARY KEY,
         dia_semana INTEGER NOT NULL
     );
     CREATE TABLE fase (
         posicao INTEGER PRIMARY KEY,
         nome TEXT NOT NULL,
         inicio TEXT NOT NULL,
         fim TEXT NOT NULL,
         tipo TEXT NOT NULL,
         tem_grade INTEGER NOT NULL
     );
     CREATE TABLE celula (
         fase INTEGER NOT NULL,
         ordem INTEGER NOT NULL,
         dia_semana INTEGER NOT NULL,
         bloco INTEGER NOT NULL,
         tipo TEXT NOT NULL,
         materia INTEGER,
         texto TEXT,
         PRIMARY KEY (fase, ordem)
     );
     CREATE TABLE materia (id INTEGER PRIMARY KEY, nome TEXT NOT NULL, icone TEXT NOT NULL, cor TEXT NOT NULL);
     CREATE TABLE fila (materia INTEGER PRIMARY KEY);
     CREATE TABLE assunto (
         id INTEGER PRIMARY KEY,
         materia INTEGER NOT NULL,
         ordem INTEGER NOT NULL,
         nome TEXT NOT NULL,
         blocos INTEGER NOT NULL,
         adiamentos INTEGER NOT NULL,
         tipo TEXT NOT NULL
     );
     CREATE TABLE feita (
         ordem INTEGER NOT NULL,
         dia TEXT NOT NULL,
         bloco INTEGER NOT NULL,
         assunto INTEGER NOT NULL,
         parte INTEGER NOT NULL,
         PRIMARY KEY (dia, bloco, assunto, parte)
     );",
    // 4: o que o plano 3 guarda de novo: partes agendadas, dias dourados e o último dia
    // respondido no "Ficou de ontem".
    "ALTER TABLE plano ADD COLUMN dia_resolvido TEXT;
     CREATE TABLE agendada (
         ordem INTEGER NOT NULL,
         assunto INTEGER NOT NULL,
         parte INTEGER NOT NULL,
         dia TEXT NOT NULL,
         bloco INTEGER NOT NULL,
         minutos INTEGER NOT NULL DEFAULT 0,
         PRIMARY KEY (assunto, parte)
     );
     CREATE TABLE dia_completo (ordem INTEGER NOT NULL, dia TEXT PRIMARY KEY);",
    // 5: o que o plano 4 guarda de novo: as mudanças na grade e os dias de simulado ou folga.
    // `especie` é Celula ou Troca; `ate_tipo` é Dia, FimDaFase ou Sempre (`ate` leva o dia, ou o
    // fim que a fase tinha, e `fase_inicio` o início da fase seguida); o conteúdo da célula
    // (`tipo`, `materia`, `texto`) é guardado como na `celula`.
    "CREATE TABLE mudanca_na_grade (
         ordem INTEGER PRIMARY KEY,
         especie TEXT NOT NULL,
         desde TEXT NOT NULL,
         ate_tipo TEXT NOT NULL,
         ate TEXT,
         fase_inicio TEXT,
         bloco INTEGER,
         tipo TEXT,
         materia INTEGER,
         texto TEXT,
         dia_a INTEGER,
         dia_b INTEGER
     );
     CREATE TABLE dia_especial (dia TEXT PRIMARY KEY, tipo TEXT NOT NULL);",
    // 6: nenhuma tabela nova. A versão sobe para um `bosco-mcp` antigo recusar o banco, em vez de
    // não entender as operações com posição na fila e desfazer errado.
    "",
    // 7: o que o plano 6 guarda de novo: o dia em que a matéria foi apagada e as atividades fixas
    // feitas.
    "ALTER TABLE materia ADD COLUMN apagada TEXT;
     CREATE TABLE atividade_feita (
         dia TEXT NOT NULL,
         bloco INTEGER NOT NULL,
         nome TEXT NOT NULL,
         minutos INTEGER NOT NULL,
         PRIMARY KEY (dia, bloco)
     );",
    // 8: o que o plano 7 guarda de novo: as rotinas e os minutos da feita. `bloco` troca de nome
    // para um `bosco-mcp` da versão 7 ainda aberto falhar antes de gravar, em vez de regravar o
    // plano sem o que não conhece.
    "ALTER TABLE bloco RENAME TO bloco_inicial;
     ALTER TABLE feita ADD COLUMN minutos INTEGER NOT NULL DEFAULT 0;
     CREATE TABLE rotina (
         ordem INTEGER PRIMARY KEY,
         desde TEXT NOT NULL,
         tempo_livre_minutos_semana INTEGER NOT NULL
     );
     CREATE TABLE bloco_da_rotina (
         rotina INTEGER NOT NULL,
         posicao INTEGER NOT NULL,
         linha INTEGER NOT NULL,
         nome TEXT NOT NULL,
         inicio TEXT NOT NULL,
         fim TEXT NOT NULL,
         cortado INTEGER,
         PRIMARY KEY (rotina, posicao)
     );
     CREATE TABLE dia_da_rotina (
         rotina INTEGER NOT NULL,
         ordem INTEGER NOT NULL,
         dia_semana INTEGER NOT NULL,
         PRIMARY KEY (rotina, ordem)
     );",
    // 9: o que o plano 12 guarda de novo: os lembretes, as categorias deles e as vezes feitas.
    // `tipo` é Questao ou Tarefa; `categoria`, `desde`, `repete` e `ate` são só da Tarefa. Depois do
    // SQL, o código põe a categoria "Aula" (`tabelas::por_aula`).
    "CREATE TABLE categoria_de_lembrete (id INTEGER PRIMARY KEY, nome TEXT NOT NULL, icone TEXT NOT NULL);
     CREATE TABLE lembrete (
         id INTEGER PRIMARY KEY,
         tipo TEXT NOT NULL,
         texto TEXT NOT NULL,
         referencia TEXT NOT NULL,
         materia INTEGER,
         criado TEXT NOT NULL,
         categoria INTEGER,
         desde TEXT,
         repete TEXT,
         ate TEXT,
         apagado TEXT
     );
     CREATE TABLE lembrete_feito (
         lembrete INTEGER NOT NULL,
         vez TEXT NOT NULL,
         dia TEXT NOT NULL,
         errou INTEGER NOT NULL,
         PRIMARY KEY (lembrete, vez)
     );",
    // 10: o que o plano 13 guarda de novo: as respostas das revisões e os intervalos delas, em JSON
    // (nulo é o padrão).
    "CREATE TABLE revisao (
         assunto INTEGER NOT NULL,
         dia TEXT NOT NULL,
         resposta TEXT NOT NULL,
         PRIMARY KEY (assunto, dia)
     );
     ALTER TABLE plano ADD COLUMN intervalos TEXT;",
    // 11: o que o plano 14 guarda de novo: as categorias de simulado, as áreas delas, os registros e
    // os acertos. `questoes` e `meta` da categoria são da prova inteira; `questoes` é nulo na de áreas.
    "CREATE TABLE categoria_de_simulado (
         id INTEGER PRIMARY KEY,
         nome TEXT NOT NULL,
         questoes INTEGER,
         meta INTEGER,
         apagada TEXT
     );
     CREATE TABLE area_de_simulado (
         categoria INTEGER NOT NULL,
         area INTEGER NOT NULL,
         ordem INTEGER NOT NULL,
         nome TEXT NOT NULL,
         cor TEXT NOT NULL,
         questoes INTEGER NOT NULL,
         PRIMARY KEY (categoria, area)
     );
     CREATE TABLE simulado (
         id INTEGER PRIMARY KEY,
         categoria INTEGER NOT NULL,
         prova TEXT NOT NULL,
         data TEXT NOT NULL,
         minutos INTEGER,
         apagado TEXT
     );
     CREATE TABLE acerto_de_simulado (
         simulado INTEGER NOT NULL,
         area INTEGER NOT NULL,
         certas INTEGER NOT NULL,
         questoes INTEGER NOT NULL,
         PRIMARY KEY (simulado, area)
     );",
];

#[derive(Debug)]
pub enum Erro {
    Sqlite(rusqlite::Error),
    Json(serde_json::Error),
    /// O arquivo veio de uma versão mais nova do app.
    VersaoNova(u32),
    LoteVazio,
    AssuntoJaExiste(AssuntoId),
    AssuntoInexistente(AssuntoId),
    TarefaJaFeita(Tarefa),
    TarefaNaoFeita(Tarefa),
    /// O bloco daquele dia já tem uma atividade feita.
    AtividadeJaFeita,
    AtividadeNaoFeita,
    /// O bloco de hoje não tem atividade fixa.
    AtividadeInexistente,
    /// A parte do assunto já está agendada.
    AgendadaJaExiste(Agendada),
    AgendadaInexistente(Agendada),
    /// Parte 0 ou maior que os blocos do assunto.
    ParteInexistente(Agendada),
    /// O número do bloco não está na lista de blocos do plano.
    BlocoInexistente(u8),
    /// Dia antes do início ou depois da data limite do plano.
    DiaForaDoPlano(Date),
    /// Um bloco de hoje que já acabou, escolhido no "Ficou de ontem" ou em "Estudar neste dia".
    BlocoJaAcabou(u8),
    /// A escolha para o bloco de um dia livre não vale: o plano mudou com a janela aberta.
    EscolhaNaoVale(u8),
    DiaCompletoJaExiste(Date),
    DiaCompletoInexistente(Date),
    /// `DesfazerMudancaNaGrade` de uma mudança que não está na lista.
    MudancaInexistente,
    /// Mudar um dia que já passou.
    DiaPassado(Date),
    /// Mudar o bloco de hoje que já começou.
    BlocoJaComecou(u8),
    /// Trocar um dia que não pode ser trocado (fora de uma fase de Conteúdo, ou com ele mesmo).
    DiaNaoTrocavel(Date),
    /// O assunto já tem parte feita: não muda de lugar nem de matéria, e não é apagado.
    AssuntoComParteFeita(AssuntoId),
    /// Menos blocos do que a última parte feita, que é o mínimo aceito.
    BlocosAbaixoDoFeito(u8),
    /// A mudança trocaria as tarefas que o "Ficou de ontem" ainda vai perguntar.
    OntemSemResposta,
    /// O lote do Histórico não pode ser desfeito sozinho.
    NaoDesfaz(Impedimento),
    /// Nome vazio ou só com espaços.
    AssuntoSemNome,
    /// Com 0 blocos; leva o nome do assunto.
    AssuntoSemBlocos(String),
    /// Vazio ou com mais de 24 caracteres.
    NomeDeMateriaInvalido(String),
    NomeDeMateriaRepetido(String),
    /// Nome de atividade fixa vazio ou com mais de 24 caracteres.
    NomeDeAtividadeInvalido(String),
    /// Apagar a única matéria do plano.
    UltimaMateria,
    MateriaJaExiste(MateriaId),
    MateriaInexistente(MateriaId),
    /// Nenhuma matéria com esse nome exato.
    MateriaNaoEncontrada(String),
    /// Início depois da data limite, ou fases fora de ordem ou sobrepostas.
    FasesInvalidas,
    /// Nome da pessoa com mais de 40 caracteres.
    NomeLongo,
    /// Dois blocos do dia com horários que se cruzam.
    BlocosSobrepostos,
    /// Plano sem nenhum bloco.
    SemBloco,
    /// Plano sem nenhum dia de estudo.
    SemDia,
    /// Bloco que termina no horário em que começa, ou antes.
    BlocoInvalido,
    /// Rotinas fora de ordem de data ou com a data repetida, ou dois blocos na mesma linha.
    RotinasInvalidas,
    /// Mudar os blocos a partir de hoje, quando hoje não dá.
    HojeNaoDa(HojeNaoDa),
    /// Mudar os blocos no dia da data limite, que vai aqui, ou depois dele.
    PlanoTerminou(Date),
    /// Aniversário com dia ou mês que não existe.
    AniversarioInvalido,
    /// Nome do plano vazio ou com mais de 40 caracteres.
    NomeDoPlanoInvalido,
    /// Mudar o início de um plano que já começou.
    PlanoJaComecou,
    /// A reta final, que vai junto com a data limite, cairia hoje ou antes, ou no início do plano.
    SemTempoAntesDaRetaFinal,
    /// A data escolhida para a reta final não é de amanhã até a véspera da data limite, depois do
    /// início.
    RetaFinalInvalida,
    /// A data limite é o dia do início ou antes dele.
    LimiteAntesDoInicio,
    /// A data limite passa de 31/12/2150.
    LimiteLongeDemais,
    /// O assistente não tem data limite.
    SemDataLimite,
    /// O assistente não tem nenhuma matéria marcada.
    SemMateria,
    /// Já existe um plano: o Começar do assistente só cria o primeiro.
    JaTemPlano,
    CategoriaJaExiste(CategoriaId),
    CategoriaInexistente(CategoriaId),
    /// Vazio, com mais de 24 caracteres, ou com um ícone que não é de categoria.
    NomeDeCategoriaInvalido,
    /// Igual ao de outra categoria, ou "Questão", que é um tipo de lembrete.
    NomeDeCategoriaRepetido,
    LembreteJaExiste(LembreteId),
    /// O lembrete não está mais como a tela mostrava: não existe, a vez já foi marcada ou
    /// desmarcada, ou há vez feita num que ia ser tirado.
    LembreteMudou,
    /// Uma questão sem matéria.
    LembreteSemMateria,
    /// Vazio ou com mais de 120 caracteres.
    TextoDeLembreteInvalido,
    /// "Link ou referência" com mais de 200 caracteres.
    ReferenciaLonga,
    /// Prazo ou "até quando vale" depois de 31/12/2150; até quando vale antes do prazo; ou, sem
    /// repetição, diferente dele.
    PrazoInvalido,
    /// A série nova começaria numa data que já foi feita noutro dia: a linha sumiria.
    PrazoJaFeito,
    /// A revisão não está mais como a tela mostrava: o assunto não existe, já tem resposta nesse
    /// dia, ou a resposta a desmarcar não está lá.
    RevisaoMudou,
    /// Mais de 6 intervalos, fora de ordem, repetidos, ou um fora de 1 a 365 dias.
    IntervalosInvalidos,
    /// A categoria não está mais como a tela mostrava, ou não existe.
    CategoriaDeSimuladoMudou,
    /// Vazio ou com mais de 40 caracteres.
    NomeDeCategoriaDeSimuladoInvalido,
    /// Igual ao de outra que não foi apagada.
    NomeDeCategoriaDeSimuladoRepetido,
    /// Nenhuma ou mais de 10; nome vazio, com mais de 24 caracteres ou repetido; número 0 ou repetido.
    AreasInvalidas,
    /// Sai uma área que tem resultado, ou a categoria com registro troca de formato; conta também o
    /// registro apagado.
    AreaEmUso,
    /// Fora de 1 a 1.000, na categoria ou no registro.
    QuestoesInvalidas,
    /// Fora de 1 a 1.440 minutos.
    MetaInvalida,
    /// O registro não está mais como a tela mostrava, ou não existe.
    SimuladoMudou,
    /// Vazio ou com mais de 60 caracteres.
    ProvaInvalida,
    /// Antes de 1º de janeiro de 2000, ou depois de hoje.
    DataDoSimuladoInvalida,
    /// Mais acertos que questões, área repetida ou que não é da categoria.
    AcertosInvalidos,
    /// Fora de 1 a 1.440 minutos.
    TempoInvalido,
    /// Falha ao ler ou gravar um arquivo ao lado do banco (o rascunho do assistente).
    Io(std::io::Error),
}

fn hoje_nao_da(motivo: &HojeNaoDa, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match motivo {
        HojeNaoDa::ComFeito(b) => write!(f, "o bloco \"{b}\" de hoje já tem algo feito"),
        HojeNaoDa::SemBloco => write!(f, "hoje ficaria sem nenhum bloco"),
    }
}

impl Erro {
    /// `Display` dos erros dos simulados, sem nada que a pessoa escreveu; sem frase, o código.
    fn frase_de_simulado(&self) -> &'static str {
        match self {
            Erro::CategoriaDeSimuladoMudou => "a categoria de simulado mudou",
            Erro::NomeDeCategoriaDeSimuladoInvalido => "o nome da categoria de simulado não vale",
            Erro::NomeDeCategoriaDeSimuladoRepetido => {
                "já existe uma categoria de simulado com esse nome"
            }
            Erro::AreasInvalidas => "as áreas da categoria de simulado não valem",
            Erro::AreaEmUso => "a categoria de simulado já tem resultado",
            Erro::QuestoesInvalidas => "o número de questões não vale",
            Erro::MetaInvalida => "a meta de tempo não vale",
            Erro::SimuladoMudou => "o simulado mudou",
            Erro::ProvaInvalida => "o nome da prova não vale",
            Erro::DataDoSimuladoInvalida => "a data do simulado não vale",
            Erro::AcertosInvalidos => "os acertos do simulado não valem",
            Erro::TempoInvalido => "o tempo do simulado não vale",
            _ => self.tipo(),
        }
    }
}

impl fmt::Display for Erro {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Erro::Sqlite(e) => write!(f, "banco: {e}"),
            Erro::Json(e) => write!(f, "json: {e}"),
            Erro::VersaoNova(v) => write!(f, "banco da versão {v}, mais nova que este app"),
            Erro::LoteVazio => write!(f, "lote sem operações"),
            Erro::AssuntoJaExiste(id) => write!(f, "o assunto {} já existe", id.0),
            Erro::AssuntoInexistente(id) => write!(f, "o assunto {} não existe", id.0),
            Erro::TarefaJaFeita(t) => write!(f, "a tarefa {t:?} já está feita"),
            Erro::TarefaNaoFeita(t) => write!(f, "a tarefa {t:?} não está feita"),
            Erro::AtividadeJaFeita => write!(f, "a atividade desse bloco já está feita"),
            Erro::AtividadeNaoFeita => write!(f, "a atividade desse bloco não está feita"),
            Erro::AtividadeInexistente => write!(f, "esse bloco não tem atividade fixa"),
            Erro::AgendadaJaExiste(a) => write!(f, "a parte {a:?} já está agendada"),
            Erro::AgendadaInexistente(a) => write!(f, "a parte {a:?} não está agendada"),
            Erro::ParteInexistente(a) => write!(f, "o assunto não tem a parte {}", a.parte),
            Erro::BlocoInexistente(b) => write!(f, "o plano não tem o bloco {b}"),
            Erro::DiaForaDoPlano(d) => write!(f, "o dia {d} está fora do plano"),
            Erro::BlocoJaAcabou(b) => write!(f, "o bloco {b} de hoje já acabou"),
            Erro::EscolhaNaoVale(b) => write!(f, "a escolha para o bloco {b} não vale mais"),
            Erro::DiaCompletoJaExiste(d) => write!(f, "o dia {d} já está completo"),
            Erro::DiaCompletoInexistente(d) => write!(f, "o dia {d} não está completo"),
            Erro::MudancaInexistente => write!(f, "essa mudança na grade não existe"),
            Erro::DiaPassado(d) => write!(f, "o dia {d} já passou"),
            Erro::BlocoJaComecou(b) => write!(f, "o bloco {b} de hoje já começou"),
            Erro::DiaNaoTrocavel(d) => write!(f, "o dia {d} não pode ser trocado"),
            Erro::AssuntoComParteFeita(id) => {
                write!(f, "o assunto {} já tem parte feita", id.0)
            }
            Erro::BlocosAbaixoDoFeito(n) => {
                write!(f, "o assunto precisa de pelo menos {n} blocos, já feitos")
            }
            Erro::OntemSemResposta => write!(f, "o \"Ficou de ontem\" ainda não foi respondido"),
            Erro::NaoDesfaz(i) => write!(f, "a mudança não pode ser desfeita sozinha: {i:?}"),
            Erro::AssuntoSemNome => write!(f, "o assunto precisa de um nome"),
            Erro::AssuntoSemBlocos(n) => {
                write!(f, "o assunto \"{n}\" precisa ocupar pelo menos 1 bloco")
            }
            Erro::NomeDeMateriaInvalido(n) => {
                write!(
                    f,
                    "o nome de matéria \"{n}\" precisa ter de 1 a 24 caracteres"
                )
            }
            Erro::NomeDeMateriaRepetido(n) => write!(f, "já existe uma matéria \"{n}\""),
            Erro::NomeDeAtividadeInvalido(n) => write!(
                f,
                "o nome de atividade \"{n}\" precisa ter de 1 a 24 caracteres"
            ),
            Erro::UltimaMateria => write!(f, "a única matéria do plano não pode ser apagada"),
            Erro::MateriaJaExiste(id) => write!(f, "a matéria {} já existe", id.0),
            Erro::MateriaInexistente(id) => write!(f, "a matéria {} não existe", id.0),
            Erro::MateriaNaoEncontrada(n) => write!(f, "nenhuma matéria se chama \"{n}\""),
            Erro::FasesInvalidas => write!(
                f,
                "as fases precisam estar em ordem, sem se sobrepor, e o início antes da data limite"
            ),
            Erro::NomeLongo => write!(f, "o nome da pessoa precisa ter até 40 caracteres"),
            Erro::BlocosSobrepostos => write!(f, "os horários dos blocos não podem se sobrepor"),
            Erro::SemBloco => write!(f, "o plano precisa de pelo menos um bloco"),
            Erro::SemDia => write!(f, "o plano precisa de pelo menos um dia de estudo"),
            Erro::BlocoInvalido => write!(f, "cada bloco precisa terminar depois de começar"),
            Erro::RotinasInvalidas => write!(
                f,
                "as rotinas precisam estar em ordem de data, cada bloco com a sua linha"
            ),
            Erro::HojeNaoDa(motivo) => hoje_nao_da(motivo, f),
            Erro::PlanoTerminou(d) => write!(f, "o plano terminou em {d}"),
            Erro::AniversarioInvalido => write!(f, "o aniversário precisa ser um dia que existe"),
            Erro::NomeDoPlanoInvalido => {
                write!(f, "o nome do plano precisa ter de 1 a 40 caracteres")
            }
            Erro::PlanoJaComecou => write!(f, "o plano já começou"),
            Erro::SemTempoAntesDaRetaFinal => write!(f, "não sobra tempo antes da reta final"),
            Erro::RetaFinalInvalida => write!(
                f,
                "a reta final precisa começar de amanhã até a véspera da data limite, depois do início"
            ),
            Erro::LimiteAntesDoInicio => {
                write!(f, "a data limite precisa ser depois do início do plano")
            }
            Erro::LimiteLongeDemais => write!(f, "a data limite pode ir até 31/12/2150"),
            Erro::SemDataLimite => write!(f, "o plano precisa de uma data limite"),
            Erro::SemMateria => write!(f, "o plano precisa de pelo menos uma matéria"),
            Erro::JaTemPlano => write!(f, "já existe um plano"),
            Erro::CategoriaJaExiste(id) => write!(f, "a categoria {} já existe", id.0),
            Erro::CategoriaInexistente(id) => write!(f, "a categoria {} não existe", id.0),
            Erro::NomeDeCategoriaInvalido => write!(f, "o nome ou o ícone da categoria não vale"),
            Erro::NomeDeCategoriaRepetido => write!(f, "já existe uma categoria com esse nome"),
            Erro::LembreteJaExiste(id) => write!(f, "o lembrete {} já existe", id.0),
            Erro::LembreteMudou => write!(f, "o lembrete mudou"),
            Erro::LembreteSemMateria => write!(f, "a questão precisa de uma matéria"),
            Erro::TextoDeLembreteInvalido => write!(f, "o texto do lembrete não vale"),
            Erro::ReferenciaLonga => write!(f, "a referência passa de 200 caracteres"),
            Erro::PrazoInvalido => write!(f, "o prazo do lembrete não vale"),
            Erro::PrazoJaFeito => write!(f, "o lembrete já foi feito nesse prazo"),
            Erro::RevisaoMudou => write!(f, "a revisão mudou"),
            Erro::IntervalosInvalidos => write!(f, "os intervalos das revisões não valem"),
            Erro::Io(e) => write!(f, "arquivo: {}", e.kind()),
            _ => f.write_str(self.frase_de_simulado()),
        }
    }
}

impl Erro {
    /// O nome da variante, estável, para o registro de erros.
    #[must_use]
    pub fn tipo(&self) -> &'static str {
        match self {
            Erro::Sqlite(_) => "sqlite",
            Erro::Json(_) => "json",
            Erro::VersaoNova(_) => "versao_nova",
            Erro::LoteVazio => "lote_vazio",
            Erro::AssuntoJaExiste(_) => "assunto_ja_existe",
            Erro::AssuntoInexistente(_) => "assunto_inexistente",
            Erro::TarefaJaFeita(_) => "tarefa_ja_feita",
            Erro::TarefaNaoFeita(_) => "tarefa_nao_feita",
            Erro::AtividadeJaFeita => "atividade_ja_feita",
            Erro::AtividadeNaoFeita => "atividade_nao_feita",
            Erro::AtividadeInexistente => "atividade_inexistente",
            Erro::AgendadaJaExiste(_) => "agendada_ja_existe",
            Erro::AgendadaInexistente(_) => "agendada_inexistente",
            Erro::ParteInexistente(_) => "parte_inexistente",
            Erro::BlocoInexistente(_) => "bloco_inexistente",
            Erro::DiaForaDoPlano(_) => "dia_fora_do_plano",
            Erro::BlocoJaAcabou(_) => "bloco_ja_acabou",
            Erro::EscolhaNaoVale(_) => "escolha_nao_vale",
            Erro::DiaCompletoJaExiste(_) => "dia_completo_ja_existe",
            Erro::DiaCompletoInexistente(_) => "dia_completo_inexistente",
            Erro::MudancaInexistente => "mudanca_inexistente",
            Erro::DiaPassado(_) => "dia_passado",
            Erro::BlocoJaComecou(_) => "bloco_ja_comecou",
            Erro::DiaNaoTrocavel(_) => "dia_nao_trocavel",
            Erro::AssuntoComParteFeita(_) => "assunto_com_parte_feita",
            Erro::BlocosAbaixoDoFeito(_) => "blocos_abaixo_do_feito",
            Erro::OntemSemResposta => "ontem_sem_resposta",
            Erro::NaoDesfaz(_) => "nao_desfaz",
            Erro::AssuntoSemNome => "assunto_sem_nome",
            Erro::AssuntoSemBlocos(_) => "assunto_sem_blocos",
            Erro::NomeDeMateriaInvalido(_) => "nome_de_materia_invalido",
            Erro::NomeDeMateriaRepetido(_) => "nome_de_materia_repetido",
            Erro::NomeDeAtividadeInvalido(_) => "nome_de_atividade_invalido",
            Erro::UltimaMateria => "ultima_materia",
            Erro::MateriaJaExiste(_) => "materia_ja_existe",
            Erro::MateriaInexistente(_) => "materia_inexistente",
            Erro::MateriaNaoEncontrada(_) => "materia_nao_encontrada",
            Erro::FasesInvalidas => "fases_invalidas",
            Erro::NomeLongo => "nome_longo",
            Erro::BlocosSobrepostos => "blocos_sobrepostos",
            Erro::SemBloco => "sem_bloco",
            Erro::SemDia => "sem_dia",
            Erro::BlocoInvalido => "bloco_invalido",
            Erro::RotinasInvalidas => "rotinas_invalidas",
            Erro::HojeNaoDa(_) => "hoje_nao_da",
            Erro::PlanoTerminou(_) => "plano_terminou",
            Erro::AniversarioInvalido => "aniversario_invalido",
            Erro::NomeDoPlanoInvalido => "nome_do_plano_invalido",
            Erro::PlanoJaComecou => "plano_ja_comecou",
            Erro::SemTempoAntesDaRetaFinal => "sem_tempo_antes_da_reta_final",
            Erro::RetaFinalInvalida => "reta_final_invalida",
            Erro::LimiteAntesDoInicio => "limite_antes_do_inicio",
            Erro::LimiteLongeDemais => "limite_longe_demais",
            Erro::SemDataLimite => "sem_data_limite",
            Erro::SemMateria => "sem_materia",
            Erro::JaTemPlano => "ja_tem_plano",
            Erro::CategoriaJaExiste(_) => "categoria_ja_existe",
            Erro::CategoriaInexistente(_) => "categoria_inexistente",
            Erro::NomeDeCategoriaInvalido => "nome_de_categoria_invalido",
            Erro::NomeDeCategoriaRepetido => "nome_de_categoria_repetido",
            Erro::LembreteJaExiste(_) => "lembrete_ja_existe",
            Erro::LembreteMudou => "lembrete_mudou",
            Erro::LembreteSemMateria => "lembrete_sem_materia",
            Erro::TextoDeLembreteInvalido => "texto_de_lembrete_invalido",
            Erro::ReferenciaLonga => "referencia_longa",
            Erro::PrazoInvalido => "prazo_invalido",
            Erro::PrazoJaFeito => "prazo_ja_feito",
            Erro::RevisaoMudou => "revisao_mudou",
            Erro::IntervalosInvalidos => "intervalos_invalidos",
            Erro::CategoriaDeSimuladoMudou => "categoria_de_simulado_mudou",
            Erro::NomeDeCategoriaDeSimuladoInvalido => "nome_de_categoria_de_simulado_invalido",
            Erro::NomeDeCategoriaDeSimuladoRepetido => "nome_de_categoria_de_simulado_repetido",
            Erro::AreasInvalidas => "areas_invalidas",
            Erro::AreaEmUso => "area_em_uso",
            Erro::QuestoesInvalidas => "questoes_invalidas",
            Erro::MetaInvalida => "meta_invalida",
            Erro::SimuladoMudou => "simulado_mudou",
            Erro::ProvaInvalida => "prova_invalida",
            Erro::DataDoSimuladoInvalida => "data_do_simulado_invalida",
            Erro::AcertosInvalidos => "acertos_invalidos",
            Erro::TempoInvalido => "tempo_invalido",
            Erro::Io(_) => "io",
        }
    }

    /// Como o `Display`, mas sem nome de matéria ou assunto nem texto do JSON da pessoa: nesses
    /// casos vai só o tipo. Para o registro de erros (docs/sistema/diagnostico.md).
    #[must_use]
    pub fn detalhe(&self) -> String {
        match self {
            // sem texto da pessoa: só o tipo
            Erro::Json(_)
            | Erro::NomeDoPlanoInvalido
            | Erro::PlanoJaComecou
            | Erro::SemTempoAntesDaRetaFinal
            | Erro::RetaFinalInvalida
            | Erro::AssuntoSemBlocos(_)
            | Erro::NomeDeMateriaInvalido(_)
            | Erro::NomeDeMateriaRepetido(_)
            | Erro::NomeDeAtividadeInvalido(_)
            | Erro::HojeNaoDa(_)
            | Erro::MateriaNaoEncontrada(_) => self.tipo().to_owned(),
            // o texto do SQLite cita o caminho do banco (com o nome do usuário): só o código
            Erro::Sqlite(e) => match e.sqlite_error() {
                Some(f) => format!("banco: {:?}", f.code),
                None => self.tipo().to_owned(),
            },
            // só números e ids
            Erro::VersaoNova(_)
            | Erro::LoteVazio
            | Erro::AssuntoJaExiste(_)
            | Erro::AssuntoInexistente(_)
            | Erro::TarefaJaFeita(_)
            | Erro::TarefaNaoFeita(_)
            | Erro::AtividadeJaFeita
            | Erro::AtividadeNaoFeita
            | Erro::AtividadeInexistente
            | Erro::AgendadaJaExiste(_)
            | Erro::AgendadaInexistente(_)
            | Erro::ParteInexistente(_)
            | Erro::BlocoInexistente(_)
            | Erro::DiaForaDoPlano(_)
            | Erro::BlocoJaAcabou(_)
            | Erro::EscolhaNaoVale(_)
            | Erro::DiaCompletoJaExiste(_)
            | Erro::DiaCompletoInexistente(_)
            | Erro::MudancaInexistente
            | Erro::DiaPassado(_)
            | Erro::BlocoJaComecou(_)
            | Erro::DiaNaoTrocavel(_)
            | Erro::AssuntoComParteFeita(_)
            | Erro::BlocosAbaixoDoFeito(_)
            | Erro::OntemSemResposta
            | Erro::NaoDesfaz(_)
            | Erro::AssuntoSemNome
            | Erro::UltimaMateria
            | Erro::MateriaJaExiste(_)
            | Erro::MateriaInexistente(_)
            | Erro::FasesInvalidas
            | Erro::NomeLongo
            | Erro::BlocosSobrepostos
            | Erro::SemBloco
            | Erro::SemDia
            | Erro::BlocoInvalido
            | Erro::RotinasInvalidas
            | Erro::PlanoTerminou(_)
            | Erro::AniversarioInvalido
            | Erro::LimiteAntesDoInicio
            | Erro::LimiteLongeDemais
            | Erro::SemDataLimite
            | Erro::SemMateria
            | Erro::JaTemPlano
            | Erro::CategoriaJaExiste(_)
            | Erro::CategoriaInexistente(_)
            | Erro::NomeDeCategoriaInvalido
            | Erro::NomeDeCategoriaRepetido
            | Erro::LembreteJaExiste(_)
            | Erro::LembreteMudou
            | Erro::LembreteSemMateria
            | Erro::TextoDeLembreteInvalido
            | Erro::ReferenciaLonga
            | Erro::PrazoInvalido
            | Erro::PrazoJaFeito
            | Erro::RevisaoMudou
            | Erro::IntervalosInvalidos
            | Erro::CategoriaDeSimuladoMudou
            | Erro::NomeDeCategoriaDeSimuladoInvalido
            | Erro::NomeDeCategoriaDeSimuladoRepetido
            | Erro::AreasInvalidas
            | Erro::AreaEmUso
            | Erro::QuestoesInvalidas
            | Erro::MetaInvalida
            | Erro::SimuladoMudou
            | Erro::ProvaInvalida
            | Erro::DataDoSimuladoInvalida
            | Erro::AcertosInvalidos
            | Erro::TempoInvalido => self.to_string(),
            // o `io::Error` do std não cita o caminho, mas quem monta mensagem por cima dele pode: por
            // precaução vai só o tipo do erro
            Erro::Io(e) => format!("arquivo: {}", e.kind()),
        }
    }

    /// Do SQLite, o código e o código estendido (o `Debug` do erro citaria o caminho do banco);
    /// nos demais, o mesmo que `detalhe`.
    #[must_use]
    pub fn detalhe_debug(&self) -> String {
        match self {
            Erro::Sqlite(e) => e
                .sqlite_error()
                .map_or_else(|| self.detalhe(), |f| format!("{f:?}")),
            _ => self.detalhe(),
        }
    }
}

impl std::error::Error for Erro {}

impl From<rusqlite::Error> for Erro {
    fn from(e: rusqlite::Error) -> Self {
        Erro::Sqlite(e)
    }
}

impl From<std::io::Error> for Erro {
    fn from(e: std::io::Error) -> Self {
        Erro::Io(e)
    }
}

impl From<serde_json::Error> for Erro {
    fn from(e: serde_json::Error) -> Self {
        Erro::Json(e)
    }
}

pub struct Banco {
    conexao: Connection,
    estado: Estado,
}

/// `ops` de criação mais o `dia_resolvido` até ontem (`ontem::dias_sem_aberta`). Sem nada para
/// criar é `LoteVazio`: o lote nunca leva só o `dia_resolvido`.
fn com_dias_resolvidos(
    estado: &Estado,
    mut ops: Vec<Operacao>,
    agora: DateTime,
) -> Result<Vec<Operacao>, Erro> {
    if ops.is_empty() {
        return Err(Erro::LoteVazio);
    }
    ops.extend(ontem::dias_sem_aberta(estado, agora));
    Ok(ops)
}

impl Banco {
    /// Abre (ou cria) o banco em modo WAL e aplica as migrações que faltam, numa transação.
    ///
    /// # Errors
    /// Falha do SQLite, estado gravado ilegível ou banco de versão mais nova.
    pub fn abrir(caminho: &Path) -> Result<Banco, Erro> {
        let mut conexao = Connection::open(caminho)?;
        // espera até 5 s pelo outro programa. O `busy_timeout` olha só a cada 100 ms, e quem grava
        // sem parar solta o banco por 1 ou 2 ms: ele podia nunca entrar (ADR-004)
        let mut desde = Instant::now();
        conexao.busy_handler(Some(move |vezes| {
            if vezes == 0 {
                desde = Instant::now();
            }
            std::thread::sleep(Duration::from_millis(5));
            desde.elapsed() < Duration::from_secs(5)
        }))?;
        conexao.pragma_update_and_check(None, "journal_mode", "WAL", |l| l.get::<_, String>(0))?;
        // não espera o disco a cada gravação: num disco lento, a espera do outro programa passava
        // dos 5 s. Uma queda de energia pode levar as últimas mudanças, sem corromper (ADR-003)
        conexao.pragma_update(None, "synchronous", "NORMAL")?;
        let tx = conexao.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let versao = conferir_versao(&tx)?;
        for sql in MIGRACOES.iter().skip(versao as usize) {
            tx.execute_batch(sql)?;
        }
        if (versao as usize) <= MIGRACAO_DAS_TABELAS {
            tabelas::copiar_estado_antigo(&tx)?;
        }
        // depois da cópia: antes dela, um banco das versões 1 e 2 não tem plano nas tabelas
        if (versao as usize) <= MIGRACAO_DOS_LEMBRETES {
            tabelas::por_aula(&tx)?;
        }
        tx.pragma_update(None, "user_version", VERSAO)?;
        let estado = tabelas::ler(&tx)?;
        tx.commit()?;
        Ok(Banco { conexao, estado })
    }

    /// O estado do fim da última transação desta conexão; outra conexão pode já ter mudado o banco.
    #[must_use]
    pub fn estado(&self) -> &Estado {
        &self.estado
    }

    /// Aplica o lote inteiro ou nada, e devolve o número dele. Um lote novo apaga o que
    /// podia ser refeito.
    ///
    /// # Errors
    /// Lote vazio, operação recusada ou falha do SQLite; o estado não muda.
    pub fn aplicar(&mut self, lote: Lote) -> Result<u64, Erro> {
        self.aplicar_montando(lote.autor, |_| Ok(lote.operacoes))
    }

    /// Como `aplicar`, mas as operações saem do estado relido dentro da transação: o que um
    /// comando decide (dia completo, prender no bloco) nunca vem de um estado velho.
    ///
    /// # Errors
    /// `montar` falhou, lote vazio, operação recusada ou falha do SQLite; o estado não muda.
    pub fn aplicar_montando(
        &mut self,
        autor: Autor,
        montar: impl FnOnce(&Estado) -> Result<Vec<Operacao>, Erro>,
    ) -> Result<u64, Erro> {
        self.gravar_lote_em(autor, false, montar)
    }

    /// Cria os assuntos `nomes` no fim da fila da matéria com o nome exato `materia`, num lote
    /// só, e devolve o número do lote. Os ids saem do estado relido dentro da transação.
    ///
    /// # Errors
    /// Matéria não encontrada, lote vazio ou falha do SQLite; o estado não muda.
    /// Como `colar_assuntos`, resolve até ontem se nenhum dia passado ficou aberto.
    pub fn criar_assuntos(
        &mut self,
        autor: Autor,
        materia: &str,
        nomes: Vec<String>,
        blocos: u8,
        agora: DateTime,
    ) -> Result<u64, Erro> {
        self.aplicar_montando(autor, |estado| {
            let ops = operacoes::criar_assuntos(estado, materia, nomes, blocos)?;
            com_dias_resolvidos(estado, ops, agora)
        })
    }

    /// Cria um assunto no fim da fila da matéria `materia`, num lote só. Quebras de linha no
    /// nome viram espaço (um assunto é uma linha só).
    ///
    /// # Errors
    /// Matéria inexistente, nome vazio (`LoteVazio`), 0 blocos ou falha do SQLite; o estado não
    /// muda.
    pub fn criar_assunto(
        &mut self,
        autor: Autor,
        materia: MateriaId,
        nome: &str,
        tipo: TipoAssunto,
        blocos: u8,
        agora: DateTime,
    ) -> Result<u64, Erro> {
        let linha = nome.replace(['\r', '\n'], " ");
        self.colar_assuntos(autor, materia, &linha, tipo, blocos, agora)
    }

    /// Cria os assuntos de uma lista colada (um por linha) no fim da fila da matéria `materia`,
    /// num lote só (`operacoes::assuntos_colados`). Se nenhum dia passado ficou aberto, o lote
    /// resolve até ontem (`ontem::dias_sem_aberta`): o assunto novo não aparece num dia que passou.
    ///
    /// # Errors
    /// Matéria inexistente, lista sem linha com texto (`LoteVazio`), 0 blocos ou falha do
    /// SQLite; o estado não muda.
    pub fn colar_assuntos(
        &mut self,
        autor: Autor,
        materia: MateriaId,
        texto: &str,
        tipo: TipoAssunto,
        blocos: u8,
        agora: DateTime,
    ) -> Result<u64, Erro> {
        self.aplicar_montando(autor, |estado| {
            let ops = operacoes::assuntos_colados(estado, materia, texto, tipo, blocos)?;
            com_dias_resolvidos(estado, ops, agora)
        })
    }

    /// Troca o que houver no banco por `plano` (matérias, assuntos, feitas, datas e fases),
    /// num lote só, e devolve o número do lote; um desfazer volta ao estado de antes.
    ///
    /// # Errors
    /// Fases fora de ordem, matéria ou assunto inválido ou repetido, ou falha do SQLite; o
    /// estado não muda.
    pub fn importar(&mut self, autor: Autor, plano: Plano) -> Result<u64, Erro> {
        self.aplicar_montando(autor, |estado| Ok(operacoes::importar(estado, plano)))
    }

    /// O Começar do assistente: grava o rascunho como o plano de verdade (perfil, plano com as
    /// fases e a grade, matérias marcadas e assuntos), num lote só da pessoa, e devolve o número
    /// do lote. Um Desfazer logo depois volta ao Hoje vazio. Quem chama apaga o arquivo do
    /// rascunho (`rascunho::apagar`) depois.
    ///
    /// A conferência de que não há plano (nenhuma fase) e a do rascunho (`Rascunho::conferir`)
    /// ficam dentro da transação `IMMEDIATE`: a IA não importa um plano entre a conferência e a
    /// gravação.
    ///
    /// # Errors
    /// `JaTemPlano`; o primeiro erro de `Rascunho::conferir` (como `SemMateria` ou `SemBloco`);
    /// ou falha do SQLite. O estado não muda.
    pub fn criar_plano(&mut self, r: &Rascunho) -> Result<u64, Erro> {
        self.gravar_lote_em(Autor::Pessoa, false, |estado| {
            if !estado.fases.is_empty() {
                return Err(Erro::JaTemPlano);
            }
            r.operacoes(estado)
        })
    }

    /// Grava o plano de exemplo da tela Hoje (`exemplo::operacoes`) como um lote da pessoa, só
    /// se o banco nunca teve operação (nem desfeita: reabrir depois de desfazer tudo não semeia); devolve o número do lote, ou `None` se já havia plano. O app não chama: só os testes, para ter um plano com nomes.
    ///
    /// # Errors
    /// Falha do SQLite ou estado gravado ilegível; o estado não muda.
    pub fn semear_exemplo(&mut self) -> Result<Option<u64>, Erro> {
        // o vazio é conferido dentro da transação do lote: dois processos não semeiam duas vezes
        let gravou = self.gravar_lote_em(Autor::Pessoa, true, |_| Ok(exemplo::operacoes()));
        match gravou {
            Ok(lote) => Ok(Some(lote)),
            Err(Erro::LoteVazio) => Ok(None),
            Err(e) => Err(e),
        }
    }

    /// O dia de `agora` com blocos e estados, a partir do estado relido do banco.
    ///
    /// # Errors
    /// Falha do SQLite ou estado gravado ilegível.
    pub fn hoje(&mut self, agora: DateTime) -> Result<Hoje, Erro> {
        Ok(motor::hoje(self.recarregar()?, agora))
    }

    /// Relê o estado do banco, com o que outra conexão gravou.
    ///
    /// # Errors
    /// Falha do SQLite ou estado gravado ilegível.
    pub fn recarregar(&mut self) -> Result<&Estado, Erro> {
        let tx = self.conexao.transaction()?;
        self.estado = tabelas::ler(&tx)?;
        tx.commit()?;
        Ok(&self.estado)
    }

    /// Como `aplicar_montando`; com `so_virgem`, não grava (`LoteVazio`) se a tabela já teve operação.
    fn gravar_lote_em(
        &mut self,
        autor: Autor,
        so_virgem: bool,
        montar: impl FnOnce(&Estado) -> Result<Vec<Operacao>, Erro>,
    ) -> Result<u64, Erro> {
        let tx = self
            .conexao
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        conferir_versao(&tx)?;
        if so_virgem && tx.query_row("SELECT EXISTS (SELECT 1 FROM operacao)", [], |l| l.get(0))? {
            return Err(Erro::LoteVazio);
        }
        // outra conexão (o app ou o bosco-mcp) pode ter gravado: a base é o banco, não o cache
        let mut estado = tabelas::ler(&tx)?;
        let operacoes = montar(&estado)?;
        let id = gravar_lote(&tx, &mut estado, autor, operacoes)?;
        tx.commit()?;
        self.estado = estado;
        Ok(id)
    }

    /// Desfaz o último lote feito, com as inversas na ordem contrária.
    ///
    /// # Errors
    /// Falha do SQLite ou registro ilegível; o estado não muda.
    pub fn desfazer(&mut self) -> Result<Option<u64>, Erro> {
        self.voltar(true)
    }

    /// Refaz o lote desfeito mais antigo.
    ///
    /// # Errors
    /// Falha do SQLite ou registro ilegível; o estado não muda.
    pub fn refazer(&mut self) -> Result<Option<u64>, Erro> {
        self.voltar(false)
    }

    /// Muda quando outra conexão grava no banco (`PRAGMA data_version`); a interface compara
    /// com o valor anterior a cada 500 ms (ADR-004). As gravações desta conexão não a mudam.
    ///
    /// # Errors
    /// Falha do SQLite.
    pub fn versao_dados(&self) -> Result<i64, Erro> {
        Ok(self
            .conexao
            .pragma_query_value(None, "data_version", |l| l.get(0))?)
    }

    /// Os lotes feitos (não desfeitos), do mais antigo ao mais novo.
    ///
    /// # Errors
    /// Falha do SQLite.
    pub fn historico(&self) -> Result<Vec<u64>, Erro> {
        let mut consulta = self
            .conexao
            .prepare("SELECT DISTINCT lote FROM operacao WHERE desfeita = 0 ORDER BY lote")?;
        let lotes = consulta.query_map([], |l| natural(l.get(0)?))?;
        Ok(lotes.collect::<Result<_, _>>()?)
    }

    /// As `quantas` linhas mais novas do Histórico.
    ///
    /// # Errors
    /// Falha do `SQLite` ou registro ilegível.
    pub fn linhas_do_historico(
        &mut self,
        quantas: u32,
        agora: DateTime,
    ) -> Result<Historico, Erro> {
        let tx = self.conexao.transaction()?;
        let estado = tabelas::ler(&tx)?;
        let lotes = ler_lotes(&tx)?;
        tx.commit()?;
        self.estado = estado;
        let quantas = usize::try_from(quantas).unwrap_or(usize::MAX);
        Ok(Historico {
            linhas: Registro::novo(&self.estado, &lotes, agora).linhas(quantas),
            tem_mais: lotes.len() > quantas,
        })
    }

    /// Desfaz só o lote `lote`: se é o mais novo, é o `desfazer`; senão grava um lote novo com as
    /// inversas dele. Devolve o número do lote desfeito ou do gravado.
    ///
    /// Se ele ainda é o mais novo, e se dá para desfazê-lo, é decidido dentro da transação: a IA
    /// pode ter gravado enquanto a tela estava aberta.
    ///
    /// # Errors
    /// `NaoDesfaz` com o motivo, `OntemSemResposta`, ou falha do `SQLite`; nada muda.
    pub fn desfazer_lote(&mut self, lote: u64, agora: DateTime) -> Result<u64, Erro> {
        let tx = self
            .conexao
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        conferir_versao(&tx)?;
        let mut estado = tabelas::ler(&tx)?;
        let lotes = ler_lotes(&tx)?;
        let feito = if lotes.last().is_some_and(|l| l.lote == lote) {
            voltar_lote(&tx, &mut estado, true)?.ok_or(Erro::NaoDesfaz(Impedimento::JaDesfeita))?
        } else {
            let operacoes = Registro::novo(&estado, &lotes, agora).desfazer(lote)?;
            gravar_lote(&tx, &mut estado, Autor::Pessoa, operacoes)?
        };
        tx.commit()?;
        self.estado = estado;
        Ok(feito)
    }

    fn voltar(&mut self, desfazer: bool) -> Result<Option<u64>, Erro> {
        let tx = self
            .conexao
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        conferir_versao(&tx)?;
        // outra conexão (o app ou o bosco-mcp) pode ter gravado: a base é o banco, não o cache
        let mut estado = tabelas::ler(&tx)?;
        let lote = voltar_lote(&tx, &mut estado, desfazer)?;
        tx.commit()?;
        self.estado = estado;
        Ok(lote)
    }
}

/// A versão do banco; `VersaoNova` se passou da deste código. Na mesma transação da gravação: um app
/// mais novo pode ter migrado o banco com este aberto, e regravar o plano perderia o que é dele.
fn conferir_versao(tx: &Transaction<'_>) -> Result<u32, Erro> {
    let versao = tx.pragma_query_value(None, "user_version", |l| l.get(0))?;
    if versao > VERSAO {
        return Err(Erro::VersaoNova(versao));
    }
    Ok(versao)
}

/// Grava `operacoes` como um lote novo na transação `tx` e as aplica em `estado`, que foi lido
/// nela; apaga o que podia ser refeito.
fn gravar_lote(
    tx: &Transaction<'_>,
    estado: &mut Estado,
    autor: Autor,
    operacoes: Vec<Operacao>,
) -> Result<u64, Erro> {
    if operacoes.is_empty() {
        return Err(Erro::LoteVazio);
    }
    // antes de apagar: uma tela aberta ainda pode pedir para desfazer o lote que sai aqui
    let id: i64 = tx.query_row("SELECT COALESCE(MAX(lote), 0) + 1 FROM operacao", [], |l| {
        l.get(0)
    })?;
    tx.execute("DELETE FROM operacao WHERE desfeita = 1", [])?;
    let autor = match autor {
        Autor::Pessoa => "Pessoa",
        Autor::IaMcp => "IaMcp",
    };
    let quando = jiff::Timestamp::now().to_string();
    for op in operacoes.into_iter().map(Operacao::arrumada) {
        // só aqui: desfazer e refazer reaplicam sem validar (`Operacao::validar`)
        op.validar(estado)?;
        let inversa = op.inversa(estado);
        op.aplicar(estado)?;
        tx.execute(
            "INSERT INTO operacao (lote, autor, quando, dados, inversa) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                id,
                autor,
                quando,
                serde_json::to_string(&op)?,
                serde_json::to_string(&inversa)?
            ],
        )?;
    }
    tabelas::gravar(tx, estado)?;
    Ok(natural(id)?)
}

/// Desfaz o último lote feito, ou refaz o desfeito mais antigo, na transação `tx`.
fn voltar_lote(
    tx: &Transaction<'_>,
    estado: &mut Estado,
    desfazer: bool,
) -> Result<Option<u64>, Erro> {
    let (qual, operacoes) = if desfazer {
        (
            "SELECT MAX(lote) FROM operacao WHERE desfeita = 0",
            "SELECT inversa FROM operacao WHERE lote = ?1 ORDER BY id DESC",
        )
    } else {
        (
            "SELECT MIN(lote) FROM operacao WHERE desfeita = 1",
            "SELECT dados FROM operacao WHERE lote = ?1 ORDER BY id",
        )
    };
    let Some(lote) = tx.query_row(qual, [], |l| l.get::<_, Option<i64>>(0))? else {
        return Ok(None);
    };
    let mut consulta = tx.prepare(operacoes)?;
    for json in consulta.query_map([lote], |l| l.get::<_, String>(0))? {
        serde_json::from_str::<Operacao>(&json?)?.aplicar(estado)?;
    }
    tx.execute(
        "UPDATE operacao SET desfeita = ?1 WHERE lote = ?2",
        params![desfazer, lote],
    )?;
    tabelas::gravar(tx, estado)?;
    Ok(Some(natural(lote)?))
}

/// Os lotes feitos (não desfeitos pelo Ctrl+Z), do mais antigo ao mais novo.
fn ler_lotes(tx: &Transaction<'_>) -> Result<Vec<Gravado>, Erro> {
    let mut consulta = tx.prepare(
        "SELECT lote, autor, quando, dados, inversa FROM operacao WHERE desfeita = 0 ORDER BY id",
    )?;
    let mut linhas = consulta.query([])?;
    let mut lotes: Vec<Gravado> = Vec::new();
    while let Some(l) = linhas.next()? {
        let lote = natural(l.get(0)?)?;
        let passo = (
            serde_json::from_str(l.get_ref(3)?.as_str().map_err(rusqlite::Error::from)?)?,
            serde_json::from_str(l.get_ref(4)?.as_str().map_err(rusqlite::Error::from)?)?,
        );
        if let Some(ultimo) = lotes.last_mut().filter(|x| x.lote == lote) {
            ultimo.passos.push(passo);
            continue;
        }
        lotes.push(Gravado {
            lote,
            autor: if l.get_ref(1)?.as_str().is_ok_and(|a| a == "IaMcp") {
                Autor::IaMcp
            } else {
                Autor::Pessoa
            },
            quando: l.get(2)?,
            passos: vec![passo],
        });
    }
    Ok(lotes)
}

/// Os números de lote são `u64` na interface e `INTEGER` (com sinal) no SQLite.
fn natural(v: i64) -> rusqlite::Result<u64> {
    u64::try_from(v).map_err(|_| rusqlite::Error::IntegralValueOutOfRange(0, v))
}

#[cfg(test)]
mod testes {
    use super::*;

    /// O modo vale por conexão e não fica no arquivo: só dá para conferir daqui de dentro.
    #[test]
    fn grava_sem_esperar_o_disco_confirmar_cada_mudanca() -> Result<(), Erro> {
        let caminho =
            std::env::temp_dir().join(format!("bosco-synchronous-{}.db", std::process::id()));
        let modo = Banco::abrir(&caminho).and_then(|b| {
            Ok(b.conexao
                .pragma_query_value(None, "synchronous", |l| l.get::<_, i64>(0))?)
        });
        for fim in ["", "-wal", "-shm"] {
            let _ = std::fs::remove_file(format!("{}{fim}", caminho.display()));
        }
        assert_eq!(modo?, 1, "1 é NORMAL");
        Ok(())
    }
}
