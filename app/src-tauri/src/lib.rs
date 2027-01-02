//! A ponte entre a interface e o núcleo: comandos que só convertem e chamam `bosco_nucleo`.

use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

use bosco_nucleo::banco::{Banco, Erro};
use bosco_nucleo::configuracao::{self, Configuracao};
use bosco_nucleo::datas::{self, DadosDoPlano, EfeitoNoPlano, MudancaNoPlano};
use bosco_nucleo::dia_livre::{self, DiaLivre, Escolha};
use bosco_nucleo::fila::{self, EfeitoNaFila, MudancaNaFila};
use bosco_nucleo::historico::Historico;
use bosco_nucleo::horarios::{self, EfeitoNosHorarios, Horarios, PedidoDeHorarios};
use bosco_nucleo::lembretes::{self, DadosDoLembrete, Mostrado, Pendencias, VoltaNaRevisao};
use bosco_nucleo::mes::Mes;
use bosco_nucleo::modelo::{
    AssuntoId, Bloco, Categoria, CategoriaDeSimulado, CategoriaDeSimuladoId, CategoriaId,
    LembreteId, MateriaId, RespostaDaRevisao, SimuladoId, Tarefa,
};
use bosco_nucleo::modelos::{self, Modelo, SugestaoDeMateria};
use bosco_nucleo::motor::Hoje;
use bosco_nucleo::ontem::{self, Destino, Efeito, Efeitos, FicouDeOntem};
use bosco_nucleo::operacoes::{self, Autor, Operacao};
use bosco_nucleo::rascunho::{self, Conferencia, Leitura, Previa, Rascunho};
use bosco_nucleo::revisao;
use bosco_nucleo::rotina::{self, EfeitoNaRotina, MudancaNaRotina, Rotina};
use bosco_nucleo::semana::{self, MudancaNaSemana, OpcaoDeAlcance, Semana, Troca};
use bosco_nucleo::simulados::{self, DadosDoSimulado, RegistroLido, Simulados};
use jiff::civil::{Date, DateTime};
use tauri::{Manager, Runtime, State};

const TRAVADO: &str = "Não deu para ler o plano. Feche e abra o Bosco de novo.";

/// O que o app guarda: o banco e a pasta dele, onde mora também o `rascunho.json`.
pub struct Dados {
    pub banco: Mutex<Banco>,
    pub pasta: PathBuf,
}

impl Dados {
    #[must_use]
    pub fn novo(banco: Banco, pasta: PathBuf) -> Dados {
        Dados {
            banco: Mutex::new(banco),
            pasta,
        }
    }
}

fn travar<'a>(comando: &str, dados: &'a State<'_, Dados>) -> Result<MutexGuard<'a, Banco>, String> {
    dados.banco.lock().map_err(|_| {
        tracing::error!(
            comando,
            tipo = "mutex_envenenado",
            error = "o banco ficou travado por uma falha anterior",
            error_debug = "PoisonError",
            "pegar o banco"
        );
        TRAVADO.to_string()
    })
}

/// Registra o erro de um comando, uma vez só e sem o conteúdo da pessoa (só o tipo e o texto
/// técnico de `Erro::detalhe`), e devolve o texto que já ia para a tela.
fn registrar(comando: &str, o_que: &str, e: &Erro) -> String {
    tracing::error!(
        comando,
        tipo = e.tipo(),
        error = %e.detalhe(),
        error_debug = %e.detalhe_debug(),
        "{o_que}"
    );
    e.to_string()
}

/// Como `registrar`, mas devolve o código fixo (`Erro::tipo`) que a tela do assistente traduz em
/// frase (`mensagemDoErro`), e não o texto do `Display`. As recusas do dia a dia (`LoteVazio`,
/// "nada mudaria", e as da fila, da rotina, dos blocos, das datas, da revisão, dos simulados e do Histórico) não são falha: ficam no nível debug.
fn registrar_codigo(comando: &str, o_que: &str, e: &Erro) -> String {
    if matches!(
        e,
        Erro::LoteVazio
            | Erro::AssuntoComParteFeita(_)
            | Erro::BlocosAbaixoDoFeito(_)
            | Erro::OntemSemResposta
            | Erro::BlocoJaAcabou(_)
            | Erro::EscolhaNaoVale(_)
            | Erro::NaoDesfaz(_)
            | Erro::UltimaMateria
            | Erro::NomeDeMateriaInvalido(_)
            | Erro::NomeDeMateriaRepetido(_)
            | Erro::NomeDeAtividadeInvalido(_)
            | Erro::NomeLongo
            | Erro::AniversarioInvalido
            | Erro::HojeNaoDa(_)
            | Erro::PlanoTerminou(_)
            | Erro::DiaPassado(_)
            | Erro::DiaNaoTrocavel(_)
            | Erro::SemBloco
            | Erro::SemDia
            | Erro::BlocoInvalido
            | Erro::BlocosSobrepostos
            | Erro::NomeDoPlanoInvalido
            | Erro::PlanoJaComecou
            | Erro::SemTempoAntesDaRetaFinal
            | Erro::RetaFinalInvalida
            | Erro::LimiteAntesDoInicio
            | Erro::LimiteLongeDemais
            | Erro::LembreteMudou
            | Erro::LembreteSemMateria
            | Erro::TextoDeLembreteInvalido
            | Erro::ReferenciaLonga
            | Erro::NomeDeCategoriaInvalido
            | Erro::NomeDeCategoriaRepetido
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
            | Erro::TempoInvalido
    ) {
        tracing::debug!(comando, tipo = e.tipo(), "{o_que}");
    } else {
        registrar(comando, o_que, e);
    }
    e.tipo().to_owned()
}

/// `registrar_codigo` dos comandos de lembrete e de categoria: ali a matéria apagada e a categoria
/// desfeita noutro lugar, com a janela aberta, também são recusa do dia a dia.
fn registrar_de_lembrete(comando: &str, o_que: &str, e: &Erro) -> String {
    if matches!(
        e,
        Erro::MateriaInexistente(_) | Erro::CategoriaInexistente(_)
    ) {
        tracing::debug!(comando, tipo = e.tipo(), "{o_que}");
        return e.tipo().to_owned();
    }
    registrar_codigo(comando, o_que, e)
}

// Os comandos não são `pub` porque o Tauri não aceita comando público no `lib.rs`, e levam
// `State` por valor porque o Tauri só entrega assim (`needless_pass_by_value`). O
// tauri-specta 2.0.0-rc.30 lê a assinatura do próprio `#[tauri::command]`. Os que gravam
// devolvem `()`: o número do lote é `u64`, que o specta não exporta sem perda; a tela relê
// o dia quando `versao_dados` muda.

/// O dia de `agora`, relido do banco: a situação e, num dia de estudo, os blocos com as tarefas.
///
/// # Errors
/// O banco não pôde ser lido.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)] // o Tauri só entrega o `State` por valor
fn hoje(agora: DateTime, dados: State<'_, Dados>) -> Result<Hoje, String> {
    travar("hoje", &dados)?
        .hoje(agora)
        .map_err(|e| registrar("hoje", "ler o dia", &e))
}

/// O rascunho do assistente que ficou gravado, se houver. Um arquivo que não abre (corrompido, ou
/// de outra versão) não derruba nada: vira um aviso no registro, sem o conteúdo nem o caminho, e
/// `None`.
///
/// # Errors
/// Nunca falha hoje; o `Result` fica para uma falha futura de leitura.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)] // o Tauri só entrega o `State` por valor
fn rascunho(dados: State<'_, Dados>) -> Result<Option<Rascunho>, String> {
    match rascunho::ler_com_motivo(&dados.pasta)
        .map_err(|e| registrar_codigo("rascunho", "ler o rascunho", &e))?
    {
        Leitura::Rascunho(r) => Ok(Some(*r)),
        Leitura::Ausente => Ok(None),
        Leitura::Ilegivel => {
            tracing::warn!(
                comando = "rascunho",
                tipo = "rascunho_ilegivel",
                "o rascunho não abriu e foi ignorado"
            );
            Ok(None)
        }
    }
}

/// O rascunho de quem acabou de escolher o `modelo`, com os padrões; não grava.
#[tauri::command]
fn novo_rascunho(modelo: Modelo, hoje: Date) -> Rascunho {
    Rascunho::novo(modelo, hoje)
}

/// O retrato do plano que o rascunho `r` daria, visto em `agora`; não grava. É `async` para a conta
/// não segurar a janela enquanto a pessoa digita.
#[tauri::command(async)]
#[allow(clippy::needless_pass_by_value)] // o Tauri entrega os argumentos por valor
fn previa(r: Rascunho, agora: DateTime) -> Previa {
    r.previa(agora)
}

/// O ícone e a cor sugeridos para a matéria que entra na `posicao` da lista (a partir de 0).
#[tauri::command]
fn sugestao_de_materia(posicao: u32) -> SugestaoDeMateria {
    modelos::sugestao_de_materia(usize::try_from(posicao).unwrap_or(0))
}

/// O bloco que "+ Bloco" acrescenta depois dos `blocos` de agora.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)] // o Tauri entrega os argumentos por valor
fn bloco_novo(blocos: Vec<Bloco>) -> Bloco {
    modelos::bloco_novo(&blocos)
}

/// O `bloco` dividido em `partes` iguais, para o botão Dividir do assistente.
///
/// # Errors
/// O código `bloco_invalido`: menos de duas partes ou menos de um minuto em cada uma.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)] // o Tauri entrega os argumentos por valor
fn dividir_bloco(bloco: Bloco, partes: u8) -> Result<Vec<Bloco>, String> {
    modelos::dividir_bloco(&bloco, partes)
        .map_err(|e| registrar_codigo("dividir_bloco", "dividir o bloco", &e))
}

/// O dia em que a reta final começa se for `semanas` semanas antes da data `limite`.
#[tauri::command]
fn data_da_reta_final(limite: Date, semanas: u32) -> Date {
    modelos::data_da_reta_final(limite, semanas)
}

/// Grava o rascunho (mesmo com erros: Voltar não apaga nada) e devolve a conferência do passo
/// em que a pessoa está.
///
/// # Errors
/// O arquivo não pôde ser gravado.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)] // o Tauri só entrega o `State` por valor
fn salvar_rascunho(r: Rascunho, dados: State<'_, Dados>) -> Result<Conferencia, String> {
    rascunho::gravar(&dados.pasta, &r)
        .map_err(|e| registrar_codigo("salvar_rascunho", "gravar o rascunho", &e))?;
    Ok(r.conferir(r.passo))
}

/// Cria o plano do rascunho e, só se deu certo, apaga o `rascunho.json`. Se apagar falhar o plano
/// já existe e a tela escolhe pelo `hoje`: o arquivo que sobra é inofensivo, então só se registra.
///
/// # Errors
/// O rascunho tem erro de conferência, já existe plano ou o banco não gravou; nada muda.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)] // o Tauri só entrega o `State` por valor
fn comecar(r: Rascunho, dados: State<'_, Dados>) -> Result<(), String> {
    travar("comecar", &dados)?
        .criar_plano(&r)
        .map_err(|e| registrar_codigo("comecar", "criar o plano", &e))?;
    if let Err(e) = rascunho::apagar(&dados.pasta) {
        registrar("comecar", "apagar o rascunho depois do Começar", &e);
    }
    Ok(())
}

/// Marca a tarefa como feita, num lote da pessoa; se fecha o dia de `agora`, o mesmo lote o doura.
///
/// # Errors
/// Tarefa já feita, assunto que não existe ou o banco não gravou; nada muda.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)] // o Tauri só entrega o `State` por valor
fn marcar_feita(t: Tarefa, agora: DateTime, dados: State<'_, Dados>) -> Result<(), String> {
    travar("marcar_feita", &dados)?
        .aplicar_montando(Autor::Pessoa, |p| Ok(operacoes::marcar_feita(p, t, agora)))
        .map(|_| ())
        .map_err(|e| registrar("marcar_feita", "marcar a tarefa como feita", &e))
}

/// Desmarca a tarefa feita, num lote da pessoa; se o dia de `agora` estava dourado, tira o dourado.
///
/// # Errors
/// A tarefa não estava feita ou o banco não gravou; nada muda.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)] // o Tauri só entrega o `State` por valor
fn desmarcar_feita(t: Tarefa, agora: DateTime, dados: State<'_, Dados>) -> Result<(), String> {
    travar("desmarcar_feita", &dados)?
        .aplicar_montando(Autor::Pessoa, |p| {
            Ok(operacoes::desmarcar_feita(p, t, agora))
        })
        .map(|_| ())
        .map_err(|e| registrar("desmarcar_feita", "desmarcar a tarefa", &e))
}

/// Marca a atividade fixa de hoje como feita, num lote da pessoa.
///
/// # Errors
/// Não é a de hoje, o bloco não tem atividade, já está feita ou o banco não gravou; nada muda.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)] // o Tauri só entrega o `State` por valor
fn marcar_atividade(
    dia: Date,
    bloco: u8,
    agora: DateTime,
    dados: State<'_, Dados>,
) -> Result<(), String> {
    travar("marcar_atividade", &dados)?
        .aplicar_montando(Autor::Pessoa, |p| {
            operacoes::marcar_atividade(p, dia, bloco, agora)
        })
        .map(|_| ())
        .map_err(|e| registrar("marcar_atividade", "marcar a atividade como feita", &e))
}

/// Desmarca a atividade fixa de hoje, num lote da pessoa.
///
/// # Errors
/// Não é a de hoje, ela não estava feita ou o banco não gravou; nada muda.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)] // o Tauri só entrega o `State` por valor
fn desmarcar_atividade(
    dia: Date,
    bloco: u8,
    agora: DateTime,
    dados: State<'_, Dados>,
) -> Result<(), String> {
    travar("desmarcar_atividade", &dados)?
        .aplicar_montando(Autor::Pessoa, |p| {
            operacoes::desmarcar_atividade(p, dia, bloco, agora)
        })
        .map(|_| ())
        .map_err(|e| registrar("desmarcar_atividade", "desmarcar a atividade", &e))
}

/// O Desfazer do toast do arrasto: prende a tarefa no bloco de onde ela saiu (`t` é a célula de
/// origem, `Arrasto.tarefa`).
///
/// # Errors
/// O assunto, a parte ou o bloco não existem, ou o banco não gravou; nada muda.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)] // o Tauri só entrega o `State` por valor
fn prender_no_bloco(t: Tarefa, dados: State<'_, Dados>) -> Result<(), String> {
    travar("prender_no_bloco", &dados)?
        .aplicar_montando(Autor::Pessoa, |p| Ok(operacoes::prender_no_bloco(p, t)))
        .map(|_| ())
        .map_err(|e| registrar("prender_no_bloco", "prender a tarefa no bloco", &e))
}

/// O que ficou aberto nos dias anteriores a `agora`, para a janela "Ficou de ontem".
///
/// # Errors
/// O banco não pôde ser lido.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)] // o Tauri só entrega o `State` por valor
fn ficou_de_ontem(
    agora: DateTime,
    dados: State<'_, Dados>,
) -> Result<Option<FicouDeOntem>, String> {
    let mut banco = travar("ficou_de_ontem", &dados)?;
    let plano = banco
        .recarregar()
        .map_err(|e| registrar("ficou_de_ontem", "ler o plano", &e))?;
    Ok(ontem::ficou_de_ontem(plano, agora))
}

/// O efeito das `escolhas` nas matérias, comparado com o plano em que tudo tivesse sido feito.
///
/// # Errors
/// O banco não pôde ser lido; ou a escolha não pode ser gravada assim, e o erro é o código
/// (`Erro::tipo`, como `dia_fora_do_plano`) que a janela traduz em frase.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)] // o Tauri só entrega os argumentos por valor
fn efeito(
    escolhas: Vec<(Tarefa, Destino)>,
    agora: DateTime,
    dados: State<'_, Dados>,
) -> Result<Efeitos, String> {
    let mut banco = travar("efeito", &dados)?;
    let plano = banco
        .recarregar()
        .map_err(|e| registrar("efeito", "ler o plano", &e))?;
    // a recusa é da escolha em curso, não uma falha: não vai para o registro
    ontem::efeito(plano, &escolhas, agora).map_err(|e| e.tipo().to_owned())
}

/// O bloco `bloco` do `dia` já tem tarefa (o aviso de "dia cheio").
///
/// # Errors
/// O banco não pôde ser lido.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)] // o Tauri só entrega o `State` por valor
fn bloco_cheio(dia: Date, bloco: u8, dados: State<'_, Dados>) -> Result<bool, String> {
    let mut banco = travar("bloco_cheio", &dados)?;
    let plano = banco
        .recarregar()
        .map_err(|e| registrar("bloco_cheio", "ler o plano", &e))?;
    Ok(ontem::bloco_cheio(plano, dia, bloco))
}

/// O mês `mes` de `ano`, com os dias dourados e as cores das matérias.
///
/// # Errors
/// O banco não pôde ser lido.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)] // o Tauri só entrega o `State` por valor
fn mes(ano: i16, mes: i8, hoje: Date, dados: State<'_, Dados>) -> Result<Mes, String> {
    let mut banco = travar("mes", &dados)?;
    let plano = banco
        .recarregar()
        .map_err(|e| registrar("mes", "ler o plano", &e))?;
    Ok(bosco_nucleo::mes::mes(plano, ano, mes, hoje))
}

/// Grava as respostas do "Ficou de ontem" e o dia resolvido, num lote só da pessoa.
///
/// # Errors
/// Um dia escolhido fora do plano ou o banco não gravou; nada muda.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)] // o Tauri só entrega os argumentos por valor
fn resolver_ficou_de_ontem(
    escolhas: Vec<(Tarefa, Destino)>,
    agora: DateTime,
    dados: State<'_, Dados>,
) -> Result<(), String> {
    travar("resolver_ficou_de_ontem", &dados)?
        .aplicar_montando(Autor::Pessoa, |p| ontem::resolver(p, &escolhas, agora))
        .map(|_| ())
        .map_err(|e| registrar("resolver_ficou_de_ontem", "gravar as escolhas", &e))
}

/// As linhas de uma lista colada que virariam assuntos (vazias fora, pontas cortadas e sem a
/// contagem do começo, como "Semana 1 —" e "1."), para a interface contar e mostrar antes de
/// salvar. Só lê; não grava nada.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)] // o Tauri só entrega os argumentos por valor
fn linhas_da_lista(texto: String) -> Vec<String> {
    operacoes::linhas_da_lista(&texto)
}

/// Muda quando outra conexão (a IA pelo `bosco-mcp`) grava; a interface consulta a cada 500 ms
/// e só compara. Vai como texto porque o specta não exporta `i64` sem perda.
///
/// # Errors
/// O banco não pôde ser lido.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)] // o Tauri só entrega o `State` por valor
fn versao_dados(dados: State<'_, Dados>) -> Result<String, String> {
    travar("versao_dados", &dados)?
        .versao_dados()
        .map(|v| v.to_string())
        .map_err(|e| registrar("versao_dados", "ler a versão dos dados", &e))
}

/// A semana que contém `dia`, vista em `agora`, para a tela Semana.
///
/// # Errors
/// O banco não pôde ser lido.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)] // o Tauri só entrega o `State` por valor
fn semana(dia: Date, agora: DateTime, dados: State<'_, Dados>) -> Result<Semana, String> {
    let mut banco = travar("semana", &dados)?;
    let plano = banco
        .recarregar()
        .map_err(|e| registrar("semana", "ler o plano", &e))?;
    Ok(semana::semana(plano, dia, agora))
}

/// As opções da janela "Aplicar a troca", cada uma com o seu efeito; não grava.
///
/// # Errors
/// O banco não pôde ser lido; ou a troca não pode ser feita, e o erro é o código (`Erro::tipo`,
/// como `bloco_ja_comecou`) que a janela traduz em frase.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)] // o Tauri só entrega os argumentos por valor
fn alcances(
    troca: Troca,
    agora: DateTime,
    dados: State<'_, Dados>,
) -> Result<Vec<OpcaoDeAlcance>, String> {
    let mut banco = travar("alcances", &dados)?;
    let plano = banco
        .recarregar()
        .map_err(|e| registrar("alcances", "ler o plano", &e))?;
    semana::alcances(plano, &troca, agora)
        .map_err(|e| registrar_codigo("alcances", "calcular as opções da troca", &e))
}

/// Grava a mudança feita na Semana num lote da pessoa, montado com o plano relido na mesma
/// transação, e devolve o efeito desse lote, para o cartão "Semana reorganizada".
///
/// # Errors
/// O código (`Erro::tipo`) que a tela traduz: `lote_vazio` quando nada mudaria (a tela trata
/// como "nada a fazer", não como falha), `bloco_ja_comecou`, `dia_passado`, `dia_nao_trocavel`
/// ou a falha do banco; nada muda.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)] // o Tauri só entrega os argumentos por valor
fn mudar_semana(
    mudanca: MudancaNaSemana,
    agora: DateTime,
    dados: State<'_, Dados>,
) -> Result<Vec<Efeito>, String> {
    let mut efeitos = Vec::new();
    travar("mudar_semana", &dados)?
        .aplicar_montando(Autor::Pessoa, |p| {
            let (ops, e) = semana::mudar(p, &mudanca, agora)?;
            efeitos = e;
            Ok(ops)
        })
        .map_err(|e| registrar_codigo("mudar_semana", "mudar a semana", &e))?;
    Ok(efeitos)
}

/// A tela Configuração com a fila de `materia` (sem ela, a da tarefa atual); `None` sem plano.
///
/// # Errors
/// O banco não pôde ser lido.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)] // o Tauri só entrega o `State` por valor
fn configuracao(
    materia: Option<MateriaId>,
    agora: DateTime,
    dados: State<'_, Dados>,
) -> Result<Option<Configuracao>, String> {
    let mut banco = travar("configuracao", &dados)?;
    let plano = banco
        .recarregar()
        .map_err(|e| registrar("configuracao", "ler o plano", &e))?;
    Ok(configuracao::configuracao(plano, materia, agora))
}

/// O efeito que a mudança na fila teria; não grava.
///
/// # Errors
/// O código (`Erro::tipo`) que a janela traduz: `lote_vazio` quando nada mudaria,
/// `assunto_com_parte_feita`, `blocos_abaixo_do_feito`, `ontem_sem_resposta`.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)] // o Tauri só entrega os argumentos por valor
fn efeito_na_fila(
    mudanca: MudancaNaFila,
    agora: DateTime,
    dados: State<'_, Dados>,
) -> Result<Vec<EfeitoNaFila>, String> {
    let mut banco = travar("efeito_na_fila", &dados)?;
    let plano = banco
        .recarregar()
        .map_err(|e| registrar("efeito_na_fila", "ler o plano", &e))?;
    // a recusa é da escolha em curso, não uma falha: não vai para o registro
    fila::mudar(plano, &mudanca, agora)
        .map(|(_, efeitos)| efeitos)
        .map_err(|e| e.tipo().to_owned())
}

/// Grava a mudança na fila num lote da pessoa, montado com o plano relido na mesma transação, e
/// devolve o efeito desse lote.
///
/// # Errors
/// Os códigos de `efeito_na_fila`, ou a falha do banco; nada muda.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)] // o Tauri só entrega os argumentos por valor
fn mudar_fila(
    mudanca: MudancaNaFila,
    agora: DateTime,
    dados: State<'_, Dados>,
) -> Result<Vec<EfeitoNaFila>, String> {
    let mut efeitos = Vec::new();
    travar("mudar_fila", &dados)?
        .aplicar_montando(Autor::Pessoa, |p| {
            let (ops, e) = fila::mudar(p, &mudanca, agora)?;
            efeitos = e;
            Ok(ops)
        })
        .map_err(|e| registrar_codigo("mudar_fila", "mudar a fila", &e))?;
    Ok(efeitos)
}

/// O que a janela "Estudar neste dia" mostra com as `escolhas`; não grava.
///
/// # Errors
/// O código (`Erro::tipo`): `dia_passado` ou `dia_nao_trocavel`; ou o banco não pôde ser lido.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)] // o Tauri só entrega os argumentos por valor
fn dia_livre(
    dia: Date,
    escolhas: Vec<Escolha>,
    agora: DateTime,
    dados: State<'_, Dados>,
) -> Result<DiaLivre, String> {
    let mut banco = travar("dia_livre", &dados)?;
    let plano = banco
        .recarregar()
        .map_err(|e| registrar("dia_livre", "ler o plano", &e))?;
    // a recusa é do dia em curso, não uma falha: não vai para o registro
    dia_livre::ler(plano, dia, &escolhas, agora).map_err(|e| e.tipo().to_owned())
}

/// Grava as `escolhas` do dia num lote da pessoa, montado com o plano relido na mesma transação,
/// e devolve o efeito desse lote.
///
/// # Errors
/// Os códigos de `dia_livre`, mais `lote_vazio`, `bloco_inexistente`, `bloco_ja_acabou`,
/// `escolha_nao_vale` e `ontem_sem_resposta`; ou a falha do banco; nada muda.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)] // o Tauri só entrega os argumentos por valor
fn planejar_dia(
    dia: Date,
    escolhas: Vec<Escolha>,
    agora: DateTime,
    dados: State<'_, Dados>,
) -> Result<Vec<EfeitoNaFila>, String> {
    let mut efeitos = Vec::new();
    travar("planejar_dia", &dados)?
        .aplicar_montando(Autor::Pessoa, |p| {
            let (ops, e) = dia_livre::mudar(p, dia, &escolhas, agora)?;
            efeitos = e;
            Ok(ops)
        })
        .map_err(|e| registrar_codigo("planejar_dia", "planejar o dia", &e))?;
    Ok(efeitos)
}

/// Os cartões de perfil, matérias e grade da Configuração; `None` sem plano.
///
/// # Errors
/// O banco não pôde ser lido.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)] // o Tauri só entrega o `State` por valor
fn rotina(agora: DateTime, dados: State<'_, Dados>) -> Result<Option<Rotina>, String> {
    let mut banco = travar("rotina", &dados)?;
    let plano = banco
        .recarregar()
        .map_err(|e| registrar("rotina", "ler o plano", &e))?;
    Ok(rotina::ler(plano, agora))
}

/// O efeito que a mudança no perfil, nas matérias ou na grade teria; não grava.
///
/// # Errors
/// O código (`Erro::tipo`) que a tela traduz: `lote_vazio` quando nada mudaria ou a célula não
/// valeria em nenhum dia até a data limite (não é falha), `ultima_materia`,
/// `ontem_sem_resposta`, `nome_de_atividade_invalido`, os de nome de matéria e os demais de
/// `rotina::mudar`.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)] // o Tauri só entrega os argumentos por valor
fn efeito_na_rotina(
    mudanca: MudancaNaRotina,
    agora: DateTime,
    dados: State<'_, Dados>,
) -> Result<EfeitoNaRotina, String> {
    let mut banco = travar("efeito_na_rotina", &dados)?;
    let plano = banco
        .recarregar()
        .map_err(|e| registrar("efeito_na_rotina", "ler o plano", &e))?;
    // a recusa é da escolha em curso, não uma falha: não vai para o registro
    rotina::mudar(plano, &mudanca, agora)
        .map(|(_, efeito)| efeito)
        .map_err(|e| e.tipo().to_owned())
}

/// Grava a mudança num lote da pessoa, montado com o plano relido na mesma transação, e devolve
/// o número da matéria criada, se criou uma.
///
/// # Errors
/// Os códigos de `efeito_na_rotina`, ou a falha do banco; nada muda.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)] // o Tauri só entrega os argumentos por valor
fn mudar_rotina(
    mudanca: MudancaNaRotina,
    agora: DateTime,
    dados: State<'_, Dados>,
) -> Result<Option<MateriaId>, String> {
    let mut criada = None;
    travar("mudar_rotina", &dados)?
        .aplicar_montando(Autor::Pessoa, |p| {
            let (ops, _) = rotina::mudar(p, &mudanca, agora)?;
            criada = ops.iter().find_map(|op| match op {
                Operacao::CriarMateria(id, _) => Some(*id),
                _ => None,
            });
            Ok(ops)
        })
        .map_err(|e| registrar_codigo("mudar_rotina", "mudar a rotina", &e))?;
    Ok(criada)
}

/// O que o cartão Blocos e dias mostra; `None` sem plano.
///
/// # Errors
/// O banco não pôde ser lido.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)] // o Tauri só entrega o `State` por valor
fn horarios(agora: DateTime, dados: State<'_, Dados>) -> Result<Option<Horarios>, String> {
    let mut banco = travar("horarios", &dados)?;
    let plano = banco
        .recarregar()
        .map_err(|e| registrar("horarios", "ler o plano", &e))?;
    Ok(horarios::ler(plano, agora))
}

/// O efeito que os blocos, os dias e o tempo livre pedidos teriam; não grava.
///
/// # Errors
/// O código (`Erro::tipo`) que a tela traduz: `lote_vazio` quando nada mudaria, `hoje_nao_da`,
/// `plano_terminou`, `ontem_sem_resposta`, os dos blocos e os demais de `horarios::mudar`.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)] // o Tauri só entrega os argumentos por valor
fn efeito_nos_horarios(
    pedido: PedidoDeHorarios,
    agora: DateTime,
    dados: State<'_, Dados>,
) -> Result<EfeitoNosHorarios, String> {
    let mut banco = travar("efeito_nos_horarios", &dados)?;
    let plano = banco
        .recarregar()
        .map_err(|e| registrar("efeito_nos_horarios", "ler o plano", &e))?;
    // a recusa é da escolha em curso, não uma falha: não vai para o registro
    horarios::mudar(plano, &pedido, agora)
        .map(|(_, efeito)| efeito)
        .map_err(|e| e.tipo().to_owned())
}

/// Grava a mudança num lote da pessoa, montado com o plano relido na mesma transação.
///
/// # Errors
/// Os códigos de `efeito_nos_horarios`, ou a falha do banco; nada muda.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)] // o Tauri só entrega os argumentos por valor
fn mudar_horarios(
    pedido: PedidoDeHorarios,
    agora: DateTime,
    dados: State<'_, Dados>,
) -> Result<(), String> {
    travar("mudar_horarios", &dados)?
        .aplicar_montando(Autor::Pessoa, |p| {
            horarios::mudar(p, &pedido, agora).map(|(ops, _)| ops)
        })
        .map_err(|e| registrar_codigo("mudar_horarios", "mudar os blocos e dias", &e))?;
    Ok(())
}

/// O que o cartão Plano mostra; `None` sem plano.
///
/// # Errors
/// O banco não pôde ser lido.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)] // o Tauri só entrega o `State` por valor
fn dados_do_plano(
    agora: DateTime,
    dados: State<'_, Dados>,
) -> Result<Option<DadosDoPlano>, String> {
    let mut banco = travar("dados_do_plano", &dados)?;
    let plano = banco
        .recarregar()
        .map_err(|e| registrar("dados_do_plano", "ler o plano", &e))?;
    Ok(datas::ler(plano, agora))
}

/// O efeito que o nome ou as datas teriam; não grava.
///
/// # Errors
/// O código (`Erro::tipo`) que a tela traduz: `lote_vazio` quando nada mudaria,
/// `nome_do_plano_invalido`, `plano_ja_comecou`, `sem_tempo_antes_da_reta_final`,
/// `reta_final_invalida`, `ontem_sem_resposta` e os demais de `datas::mudar`.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)] // o Tauri só entrega os argumentos por valor
fn efeito_no_plano(
    mudanca: MudancaNoPlano,
    agora: DateTime,
    dados: State<'_, Dados>,
) -> Result<EfeitoNoPlano, String> {
    let mut banco = travar("efeito_no_plano", &dados)?;
    let plano = banco
        .recarregar()
        .map_err(|e| registrar("efeito_no_plano", "ler o plano", &e))?;
    // a recusa é da escolha em curso, não uma falha: não vai para o registro
    datas::mudar(plano, &mudanca, agora)
        .map(|(_, efeito)| efeito)
        .map_err(|e| e.tipo().to_owned())
}

/// Grava a mudança num lote da pessoa, montado com o plano relido na mesma transação.
///
/// # Errors
/// Os códigos de `efeito_no_plano`, ou a falha do banco; nada muda.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)] // o Tauri só entrega os argumentos por valor
fn mudar_plano(
    mudanca: MudancaNoPlano,
    agora: DateTime,
    dados: State<'_, Dados>,
) -> Result<(), String> {
    travar("mudar_plano", &dados)?
        .aplicar_montando(Autor::Pessoa, |p| {
            datas::mudar(p, &mudanca, agora).map(|(ops, _)| ops)
        })
        .map_err(|e| registrar_codigo("mudar_plano", "mudar o nome ou as datas", &e))?;
    Ok(())
}

/// Tudo o que as telas mostram de lembretes em `agora`; não grava.
///
/// # Errors
/// O banco não pôde ser lido.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)] // o Tauri só entrega o `State` por valor
fn pendencias(agora: DateTime, dados: State<'_, Dados>) -> Result<Pendencias, String> {
    let mut banco = travar("pendencias", &dados)?;
    let plano = banco
        .recarregar()
        .map_err(|e| registrar("pendencias", "ler o plano", &e))?;
    Ok(lembretes::ler(plano, agora))
}

/// O bloco de Revisão em que volta uma questão anotada em `agora`; `None` se não há até a data
/// limite. Não grava.
///
/// # Errors
/// O banco não pôde ser lido.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)] // o Tauri só entrega o `State` por valor
fn volta_na_revisao(
    agora: DateTime,
    dados: State<'_, Dados>,
) -> Result<Option<VoltaNaRevisao>, String> {
    let mut banco = travar("volta_na_revisao", &dados)?;
    let plano = banco
        .recarregar()
        .map_err(|e| registrar("volta_na_revisao", "ler o plano", &e))?;
    Ok(lembretes::volta(plano, agora.date()))
}

/// Cria (sem `mostrado`) ou edita um lembrete, num lote da pessoa.
///
/// # Errors
/// O código (`Erro::tipo`) que a janela traduz: `lembrete_mudou`, `lote_vazio` quando nada
/// mudaria, `prazo_ja_feito` e os demais de `lembretes::salvar`; ou a falha do banco; nada muda.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)] // o Tauri só entrega o `State` por valor
fn salvar_lembrete(
    mostrado: Option<Mostrado>,
    dados: DadosDoLembrete,
    agora: DateTime,
    app: State<'_, Dados>,
) -> Result<(), String> {
    travar("salvar_lembrete", &app)?
        .aplicar_montando(Autor::Pessoa, |p| {
            lembretes::salvar(p, mostrado, dados, agora.date())
        })
        .map(|_| ())
        .map_err(|e| registrar_de_lembrete("salvar_lembrete", "salvar o lembrete", &e))
}

/// Apaga o lembrete, num lote da pessoa: as vezes feitas ficam.
///
/// # Errors
/// O código `lembrete_mudou` se ele já não existe, ou a falha do banco; nada muda.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)] // o Tauri só entrega o `State` por valor
fn apagar_lembrete(id: LembreteId, agora: DateTime, dados: State<'_, Dados>) -> Result<(), String> {
    travar("apagar_lembrete", &dados)?
        .aplicar_montando(Autor::Pessoa, |p| lembretes::apagar(p, id, agora.date()))
        .map(|_| ())
        .map_err(|e| registrar_de_lembrete("apagar_lembrete", "apagar o lembrete", &e))
}

/// Conclui a `vez` que a tela mostrava ou, com `errou`, grava o "Errei de novo", num lote da pessoa.
///
/// # Errors
/// O código `lembrete_mudou` se a vez já não vale, ou a falha do banco; nada muda.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)] // o Tauri só entrega o `State` por valor
fn marcar_lembrete(
    id: LembreteId,
    vez: Date,
    errou: bool,
    agora: DateTime,
    dados: State<'_, Dados>,
) -> Result<(), String> {
    travar("marcar_lembrete", &dados)?
        .aplicar_montando(Autor::Pessoa, |p| {
            lembretes::marcar(p, id, vez, errou, agora.date())
        })
        .map(|_| ())
        .map_err(|e| registrar_de_lembrete("marcar_lembrete", "marcar o lembrete", &e))
}

/// Desmarca a `vez`, num lote da pessoa.
///
/// # Errors
/// O código `lembrete_mudou` se ela já não está marcada, ou a falha do banco; nada muda.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)] // o Tauri só entrega o `State` por valor
fn desmarcar_lembrete(
    id: LembreteId,
    vez: Date,
    agora: DateTime,
    dados: State<'_, Dados>,
) -> Result<(), String> {
    travar("desmarcar_lembrete", &dados)?
        .aplicar_montando(Autor::Pessoa, |p| {
            lembretes::desmarcar(p, id, vez, agora.date())
        })
        .map(|_| ())
        .map_err(|e| registrar_de_lembrete("desmarcar_lembrete", "desmarcar o lembrete", &e))
}

/// Cria (sem `id`) ou muda uma categoria, num lote da pessoa, e devolve o número dela.
///
/// # Errors
/// O código (`Erro::tipo`) que a janela traduz: `lote_vazio` quando nada mudaria,
/// `nome_de_categoria_invalido`, `nome_de_categoria_repetido` e `categoria_inexistente`; ou a
/// falha do banco; nada muda.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)] // o Tauri só entrega o `State` por valor
fn salvar_categoria(
    id: Option<CategoriaId>,
    categoria: Categoria,
    dados: State<'_, Dados>,
) -> Result<CategoriaId, String> {
    let mut gravada = id;
    travar("salvar_categoria", &dados)?
        .aplicar_montando(Autor::Pessoa, |p| {
            let ops = lembretes::salvar_categoria(p, id, categoria)?;
            if let Some(Operacao::CriarCategoria(nova, _)) = ops.first() {
                gravada = Some(*nova);
            }
            Ok(ops)
        })
        .map_err(|e| registrar_de_lembrete("salvar_categoria", "salvar a categoria", &e))?;
    gravada.ok_or_else(|| TRAVADO.to_owned())
}

/// Responde à revisão do assunto que a tela mostrava no dia `visto`, num lote da pessoa.
///
/// # Errors
/// O código `revisao_mudou` se ela já não vale, ou a falha do banco; nada muda.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)] // o Tauri só entrega o `State` por valor
fn responder_revisao(
    assunto: AssuntoId,
    resposta: RespostaDaRevisao,
    visto: Date,
    agora: DateTime,
    dados: State<'_, Dados>,
) -> Result<(), String> {
    travar("responder_revisao", &dados)?
        .aplicar_montando(Autor::Pessoa, |p| {
            revisao::responder(p, assunto, resposta, visto, agora.date())
        })
        .map(|_| ())
        .map_err(|e| registrar_codigo("responder_revisao", "responder à revisão", &e))
}

/// Desmarca a resposta que o assunto teve em `dia`, num lote da pessoa.
///
/// # Errors
/// O código `revisao_mudou` se ela já não está lá, ou a falha do banco; nada muda.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)] // o Tauri só entrega o `State` por valor
fn desmarcar_revisao(
    assunto: AssuntoId,
    dia: Date,
    agora: DateTime,
    dados: State<'_, Dados>,
) -> Result<(), String> {
    travar("desmarcar_revisao", &dados)?
        .aplicar_montando(Autor::Pessoa, |p| {
            revisao::desmarcar(p, assunto, dia, agora.date())
        })
        .map(|_| ())
        .map_err(|e| registrar_codigo("desmarcar_revisao", "desmarcar a revisão", &e))
}

/// Muda os intervalos das revisões, em dias, num lote da pessoa; vazio é "nenhum".
///
/// # Errors
/// O código (`Erro::tipo`) que a tela traduz: `lote_vazio` quando nada mudaria e
/// `intervalos_invalidos`; ou a falha do banco; nada muda.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)] // o Tauri só entrega o `State` por valor
fn definir_intervalos(intervalos: Vec<u16>, dados: State<'_, Dados>) -> Result<(), String> {
    travar("definir_intervalos", &dados)?
        .aplicar_montando(Autor::Pessoa, |p| {
            revisao::definir_intervalos(p, intervalos)
        })
        .map(|_| ())
        .map_err(|e| registrar_codigo("definir_intervalos", "mudar os intervalos", &e))
}

/// Tudo o que a página Simulados mostra; não grava.
///
/// # Errors
/// O banco não pôde ser lido.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)] // o Tauri só entrega o `State` por valor
fn simulados(dados: State<'_, Dados>) -> Result<Simulados, String> {
    let mut banco = travar("simulados", &dados)?;
    let plano = banco
        .recarregar()
        .map_err(|e| registrar("simulados", "ler o plano", &e))?;
    Ok(simulados::ler(plano))
}

/// A vez em que o registro cairia se fosse salvo assim; com `id`, na edição dele. Não grava.
///
/// # Errors
/// O banco não pôde ser lido.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)] // o Tauri só entrega os argumentos por valor
fn lugar_do_simulado(
    id: Option<SimuladoId>,
    dados: DadosDoSimulado,
    app: State<'_, Dados>,
) -> Result<u32, String> {
    let mut banco = travar("lugar_do_simulado", &app)?;
    let plano = banco
        .recarregar()
        .map_err(|e| registrar("lugar_do_simulado", "ler o plano", &e))?;
    Ok(simulados::lugar(plano, id, &dados))
}

/// Registra (sem `mostrado`) ou edita um simulado, num lote da pessoa.
///
/// # Errors
/// O código (`Erro::tipo`) que a janela traduz: `simulado_mudou`, `categoria_de_simulado_mudou`,
/// `lote_vazio` quando nada mudaria e os demais de `simulados::salvar`; ou a falha do banco; nada
/// muda.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)] // o Tauri só entrega o `State` por valor
fn salvar_simulado(
    mostrado: Option<RegistroLido>,
    dados: DadosDoSimulado,
    agora: DateTime,
    app: State<'_, Dados>,
) -> Result<(), String> {
    travar("salvar_simulado", &app)?
        .aplicar_montando(Autor::Pessoa, |p| {
            simulados::salvar(p, mostrado, dados, agora.date())
        })
        .map(|_| ())
        .map_err(|e| registrar_codigo("salvar_simulado", "salvar o simulado", &e))
}

/// Apaga o simulado, num lote da pessoa.
///
/// # Errors
/// O código `simulado_mudou` se ele já não existe, `categoria_de_simulado_mudou` se a categoria dele
/// foi apagada, ou a falha do banco; nada muda.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)] // o Tauri só entrega o `State` por valor
fn apagar_simulado(id: SimuladoId, agora: DateTime, dados: State<'_, Dados>) -> Result<(), String> {
    travar("apagar_simulado", &dados)?
        .aplicar_montando(Autor::Pessoa, |p| simulados::apagar(p, id, agora.date()))
        .map(|_| ())
        .map_err(|e| registrar_codigo("apagar_simulado", "apagar o simulado", &e))
}

/// Cria (sem `mostrada`) ou muda uma categoria de simulado, num lote da pessoa, e devolve o número
/// dela. A área nova vem com o número 0.
///
/// # Errors
/// O código (`Erro::tipo`) que a janela traduz: `categoria_de_simulado_mudou`, `lote_vazio` quando
/// nada mudaria, `area_em_uso` e os demais de `simulados::salvar_categoria`; ou a falha do banco;
/// nada muda.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)] // o Tauri só entrega o `State` por valor
fn salvar_categoria_de_simulado(
    mostrada: Option<(CategoriaDeSimuladoId, CategoriaDeSimulado)>,
    categoria: CategoriaDeSimulado,
    dados: State<'_, Dados>,
) -> Result<CategoriaDeSimuladoId, String> {
    let mut gravada = mostrada.as_ref().map(|(id, _)| *id);
    travar("salvar_categoria_de_simulado", &dados)?
        .aplicar_montando(Autor::Pessoa, |p| {
            let ops = simulados::salvar_categoria(p, mostrada, categoria)?;
            if let Some(Operacao::CriarCategoriaDeSimulado(nova, _)) = ops.first() {
                gravada = Some(*nova);
            }
            Ok(ops)
        })
        .map_err(|e| {
            registrar_codigo(
                "salvar_categoria_de_simulado",
                "salvar a categoria de simulado",
                &e,
            )
        })?;
    gravada.ok_or_else(|| TRAVADO.to_owned())
}

/// Apaga a categoria de simulado, num lote da pessoa: os registros dela somem junto, sem mudar.
///
/// # Errors
/// O código `categoria_de_simulado_mudou` se ela já não existe, ou a falha do banco; nada muda.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)] // o Tauri só entrega o `State` por valor
fn apagar_categoria_de_simulado(
    id: CategoriaDeSimuladoId,
    agora: DateTime,
    dados: State<'_, Dados>,
) -> Result<(), String> {
    travar("apagar_categoria_de_simulado", &dados)?
        .aplicar_montando(Autor::Pessoa, |p| {
            simulados::apagar_categoria(p, id, agora.date())
        })
        .map(|_| ())
        .map_err(|e| {
            registrar_codigo(
                "apagar_categoria_de_simulado",
                "apagar a categoria de simulado",
                &e,
            )
        })
}

/// Cria as categorias de simulado do ENEM, num lote da pessoa.
///
/// # Errors
/// O código `categoria_de_simulado_mudou` se já há alguma, ou a falha do banco; nada muda.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)] // o Tauri só entrega o `State` por valor
fn usar_categorias_do_enem(dados: State<'_, Dados>) -> Result<(), String> {
    travar("usar_categorias_do_enem", &dados)?
        .aplicar_montando(Autor::Pessoa, simulados::usar_do_enem)
        .map(|_| ())
        .map_err(|e| registrar_codigo("usar_categorias_do_enem", "criar as categorias do ENEM", &e))
}

/// As `quantas` linhas mais novas do Histórico.
///
/// # Errors
/// O banco não pôde ser lido.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)] // o Tauri só entrega o `State` por valor
fn historico(quantas: u32, agora: DateTime, dados: State<'_, Dados>) -> Result<Historico, String> {
    travar("historico", &dados)?
        .linhas_do_historico(quantas, agora)
        .map_err(|e| registrar("historico", "ler o histórico", &e))
}

/// Desfaz só a mudança `lote` do Histórico.
///
/// # Errors
/// O código `nao_desfaz` quando ela não pode mais ser desfeita sozinha (a tela relê e mostra o
/// motivo na linha), ou a falha do banco; nada muda.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)] // o Tauri só entrega o `State` por valor
fn desfazer_lote(lote: u32, agora: DateTime, dados: State<'_, Dados>) -> Result<(), String> {
    travar("desfazer_lote", &dados)?
        .desfazer_lote(u64::from(lote), agora)
        .map(|_| ())
        .map_err(|e| registrar_codigo("desfazer_lote", "desfazer uma mudança", &e))
}

/// Desfaz o último passo do histórico, seja da pessoa ou da IA; `false` se não havia nada.
///
/// # Errors
/// O banco não pôde gravar; nada muda.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)] // o Tauri só entrega o `State` por valor
fn desfazer(dados: State<'_, Dados>) -> Result<bool, String> {
    Ok(travar("desfazer", &dados)?
        .desfazer()
        .map_err(|e| registrar("desfazer", "desfazer o último passo", &e))?
        .is_some())
}

/// Refaz o último lote desfeito; `false` se não havia nada.
///
/// # Errors
/// O banco não pôde gravar; nada muda.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)] // o Tauri só entrega o `State` por valor
fn refazer(dados: State<'_, Dados>) -> Result<bool, String> {
    Ok(travar("refazer", &dados)?
        .refazer()
        .map_err(|e| registrar("refazer", "refazer o último passo", &e))?
        .is_some())
}

/// Os comandos que a interface chama; também gera `app/src/bindings.ts`.
#[must_use]
pub fn construtor<R: Runtime>() -> tauri_specta::Builder<R> {
    tauri_specta::Builder::<R>::new().commands(tauri_specta::collect_commands![
        hoje,
        rascunho,
        novo_rascunho,
        previa,
        sugestao_de_materia,
        bloco_novo,
        dividir_bloco,
        data_da_reta_final,
        salvar_rascunho,
        comecar,
        ficou_de_ontem,
        efeito,
        bloco_cheio,
        mes,
        semana,
        alcances,
        mudar_semana,
        resolver_ficou_de_ontem,
        prender_no_bloco,
        marcar_feita,
        desmarcar_feita,
        marcar_atividade,
        desmarcar_atividade,
        linhas_da_lista,
        versao_dados,
        configuracao,
        efeito_na_fila,
        mudar_fila,
        dia_livre,
        planejar_dia,
        rotina,
        efeito_na_rotina,
        mudar_rotina,
        horarios,
        efeito_nos_horarios,
        mudar_horarios,
        dados_do_plano,
        efeito_no_plano,
        mudar_plano,
        pendencias,
        volta_na_revisao,
        salvar_lembrete,
        apagar_lembrete,
        marcar_lembrete,
        desmarcar_lembrete,
        salvar_categoria,
        responder_revisao,
        desmarcar_revisao,
        definir_intervalos,
        simulados,
        lugar_do_simulado,
        salvar_simulado,
        apagar_simulado,
        salvar_categoria_de_simulado,
        apagar_categoria_de_simulado,
        usar_categorias_do_enem,
        historico,
        desfazer_lote,
        desfazer,
        refazer
    ])
}

/// Abre o banco. Um banco novo começa vazio, sem plano (decisão do dono, 2026-12-18).
///
/// # Errors
/// O banco não abriu.
pub fn preparar(caminho: &Path) -> Result<Banco, Erro> {
    Banco::abrir(caminho)
}

/// `preparar` para o setup: registra o erro (uma vez só) e devolve só o texto sem conteúdo da
/// pessoa. O Tauri repete o erro do setup num panic, e um `Erro` com `Display` completo (o do
/// JSON, por exemplo) pode trazer nomes do plano.
///
/// # Errors
/// O banco não abriu ou não gravou.
pub fn abrir(caminho: &Path) -> Result<Banco, String> {
    preparar(caminho).map_err(|e| {
        registrar("abrir", "abrir o banco", &e);
        e.detalhe()
    })
}

/// Cria a pasta (e as de cima). Registra a falha e devolve só o texto do erro do sistema, que
/// não leva o caminho.
///
/// # Errors
/// A pasta não pôde ser criada.
pub fn criar_pasta(pasta: &Path) -> Result<(), String> {
    std::fs::create_dir_all(pasta).map_err(|e| {
        tracing::error!(comando = "criar_pasta", tipo = "io", error = %e, error_debug = ?e.kind(), "criar a pasta de dados");
        e.to_string()
    })
}

/// Abre o banco na pasta de dados do app e mostra a janela.
///
/// # Errors
/// O banco não abriu, ou o Tauri não conseguiu criar a janela.
pub fn rodar() -> Result<(), Box<dyn std::error::Error>> {
    tauri::Builder::default()
        .invoke_handler(construtor().invoke_handler())
        .setup(|app| {
            // sem registro o app abre do mesmo jeito
            if let Ok(logs) = app.path().app_log_dir() {
                let _ = bosco_registro::iniciar(&logs, "app");
            }
            // o Tauri repete o erro do setup num panic: só texto sem caminho
            let pasta = app.path().app_data_dir().map_err(|_| {
                tracing::error!(
                    comando = "pasta_de_dados",
                    tipo = "tauri",
                    error = "sem pasta de dados do app",
                    error_debug = "app_data_dir",
                    "achar a pasta de dados"
                );
                "sem pasta de dados do app".to_owned()
            })?;
            criar_pasta(&pasta)?;
            let banco = abrir(&pasta.join("bosco.db"))?;
            app.manage(Dados::novo(banco, pasta));
            Ok(())
        })
        .run(tauri::generate_context!())?;
    Ok(())
}
