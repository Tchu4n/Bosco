//! Conector MCP do Bosco (ADR-004): abre o banco direto e expõe à IA as operações do núcleo.
//! Uso: `bosco-mcp <caminho do banco>`; o caminho vem só do primeiro argumento.
//! `bosco-mcp --importar <arquivo.json> <caminho do banco>` troca o plano do banco pelo do
//! arquivo, num passo só do histórico, e sai.

use std::error::Error;
use std::ffi::OsString;
use std::path::Path;
use std::process::ExitCode;
use std::sync::{Mutex, MutexGuard};

use bosco_nucleo::banco::{Banco, Erro};
use bosco_nucleo::modelo::{Plano, Simulado};
use bosco_nucleo::operacoes::{self, Autor};
use rmcp::handler::server::wrapper::Parameters;
use rmcp::{ServerHandler, ServiceExt, schemars, tool, tool_handler, tool_router};
use serde::Deserialize;

struct Bosco {
    // shortcut: o SQLite roda síncrono dentro do handler (até 5 s à espera do banco) e trava o
    // runtime; basta com um pedido por vez. Trocar por spawn_blocking se atender em paralelo.
    banco: Mutex<Banco>,
}

#[derive(Deserialize, schemars::JsonSchema)]
struct CriarAssuntos {
    /// O nome exato da matéria, como `listar_materias` devolve.
    materia: String,
    /// Os assuntos, na ordem em que entram no fim da fila.
    nomes: Vec<String>,
    /// Quantos blocos cada assunto ocupa.
    blocos: u8,
}

#[derive(Deserialize, schemars::JsonSchema)]
struct ListarAssuntos {
    /// O nome exato da matéria, como `listar_materias` devolve.
    materia: String,
}

#[tool_router]
impl Bosco {
    #[tool(description = "Lista os nomes das matérias, um por linha.")]
    fn listar_materias(&self) -> Result<String, String> {
        let mut banco = self.travar("listar_materias")?;
        let estado = banco
            .recarregar()
            .map_err(|e| registrar("listar_materias", "ler as matérias", &e))?;
        let nomes: Vec<_> = estado
            .materias_ativas()
            .map(|(_, m)| m.nome.as_str())
            .collect();
        Ok(nomes.join("\n"))
    }

    #[tool(
        description = "Lista os assuntos de uma matéria na ordem da fila, um por linha: id | nome | blocos, mais \"k de N feitos\" ou \"feito\" quando já houve partes feitas."
    )]
    fn listar_assuntos(&self, Parameters(p): Parameters<ListarAssuntos>) -> Result<String, String> {
        let mut banco = self.travar("listar_assuntos")?;
        let estado = banco
            .recarregar()
            .map_err(|e| registrar("listar_assuntos", "ler os assuntos", &e))?;
        let assuntos = operacoes::assuntos_da_materia(estado, &p.materia)
            .map_err(|e| registrar("listar_assuntos", "achar a matéria", &e))?;
        let linhas: Vec<_> = assuntos
            .iter()
            .map(|a| {
                let n = a.blocos;
                let feitas = operacoes::partes_feitas(estado, a);
                let blocos = if n == 1 {
                    "1 bloco".into()
                } else {
                    format!("{n} blocos")
                };
                let progresso = match feitas {
                    0 => String::new(),
                    k if k >= usize::from(n) => " | feito".into(),
                    k => format!(" | {k} de {n} feitos"),
                };
                format!("{} | {} | {blocos}{progresso}", a.id.0, a.nome)
            })
            .collect();
        Ok(linhas.join("\n"))
    }

    #[tool(
        description = "Cria assuntos no fim da fila de uma matéria, num passo só do histórico (desfeito de uma vez). Antes de criar, use listar_assuntos para não duplicar. Mande todos os nomes numa chamada só, em vez de uma chamada por assunto."
    )]
    fn criar_assuntos(&self, Parameters(p): Parameters<CriarAssuntos>) -> Result<String, String> {
        let n = p.nomes.len();
        let lote = self
            .travar("criar_assuntos")?
            .criar_assuntos(
                Autor::IaMcp,
                &p.materia,
                p.nomes,
                p.blocos,
                jiff::ZonedDateTime::now().datetime(),
            )
            .map_err(|e| registrar("criar_assuntos", "criar os assuntos", &e))?;
        Ok(format!(
            "{n} assuntos criados em \"{}\" (lote {lote})",
            p.materia
        ))
    }

    #[tool(description = "Desfaz o último passo do histórico, seja da pessoa ou da IA.")]
    fn desfazer_ultimo(&self) -> Result<String, String> {
        let desfeito = self
            .travar("desfazer_ultimo")?
            .desfazer()
            .map_err(|e| registrar("desfazer_ultimo", "desfazer o último passo", &e))?;
        match desfeito {
            Some(lote) => Ok(format!("lote {lote} desfeito")),
            None => Ok("nada a desfazer".into()),
        }
    }
}

impl Bosco {
    fn travar(&self, ferramenta: &str) -> Result<MutexGuard<'_, Banco>, String> {
        self.banco.lock().map_err(|_| {
            tracing::error!(
                ferramenta,
                tipo = "mutex_envenenado",
                error = "o banco ficou travado por uma falha anterior",
                error_debug = "PoisonError",
                "pegar o banco"
            );
            "o conector falhou num pedido anterior; reinicie-o".to_owned()
        })
    }
}

/// Registra o erro de uma ferramenta, uma vez só e sem o conteúdo da pessoa (só o tipo e o
/// texto técnico de `Erro::detalhe`), e devolve a mensagem completa que vai para a IA.
fn registrar(ferramenta: &str, o_que: &str, e: &Erro) -> String {
    tracing::error!(
        ferramenta,
        tipo = e.tipo(),
        error = %e.detalhe(),
        error_debug = %e.detalhe_debug(),
        "{o_que}"
    );
    e.to_string()
}

#[allow(clippy::unused_async_trait_impl)] // o `#[tool_handler]` gera funções async do trait sem `.await`
#[tool_handler]
impl ServerHandler for Bosco {}

const USO: &str =
    "uso: bosco-mcp <caminho do banco> | bosco-mcp --importar <arquivo.json> <caminho do banco>";

fn main() -> ExitCode {
    // sem registro o conector funciona do mesmo jeito
    if let Some(pasta) = bosco_registro::pasta_do_conector() {
        let _ = bosco_registro::iniciar(&pasta, "bosco-mcp");
    }
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    let feito = match args.as_slice() {
        [opcao, arquivo, banco] if opcao == "--importar" => {
            importar(Path::new(arquivo), Path::new(banco)).map(|resumo| println!("{resumo}"))
        }
        [opcao, ..] if opcao == "--importar" => Err(USO.into()),
        [banco, ..] => servir(Path::new(banco)),
        [] => Err(USO.into()),
    };
    match feito {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("bosco-mcp: {e}");
            ExitCode::FAILURE
        }
    }
}

/// Lê o plano do arquivo e o grava no banco como um lote da pessoa (`Banco::importar`).
fn importar(arquivo: &Path, caminho: &Path) -> Result<String, Box<dyn Error>> {
    let no_arquivo = |e: &dyn std::fmt::Display| format!("{}: {e}", arquivo.display());
    let texto = std::fs::read_to_string(arquivo).map_err(|e| {
        // o `Display` do io::Error não leva o caminho
        tracing::error!(ferramenta = "--importar", tipo = "io", error = %e, "ler o arquivo");
        no_arquivo(&e)
    })?;
    let plano: Plano = texto
        .parse()
        .map_err(|e| no_arquivo(&registrar("--importar", "ler o plano do arquivo", &e)))?;
    let materias = plano.materias.len();
    let assuntos: usize = plano.filas.values().map(Vec::len).sum();
    // os apagados não contam: a pessoa já não os vê
    let vivos = |p: &Plano| {
        let categorias = &p.categorias_de_simulado;
        let a_vista = |s: &&Simulado| {
            let categoria = categorias.get(&s.categoria);
            s.apagado.is_none() && categoria.is_some_and(|c| c.apagada.is_none())
        };
        [
            p.lembretes.values().filter(|l| l.apagado.is_none()).count(),
            p.simulados.values().filter(a_vista).count(),
        ]
    };
    let entraram = vivos(&plano);
    let mut banco = Banco::abrir(caminho).map_err(|e| {
        registrar("--importar", "abrir o banco", &e);
        format!("{}: {e}", caminho.display())
    })?;
    let sairam = vivos(banco.estado());
    let lote = banco
        .importar(Autor::Pessoa, plano)
        .map_err(|e| registrar("--importar", "gravar o plano", &e))?;
    let trocados = |o_que: &str, i: usize| match (sairam[i], entraram[i]) {
        (0, 0) => String::new(),
        (sairam, entraram) => format!(". {o_que}: saíram {sairam}, entraram {entraram}"),
    };
    Ok(format!(
        "{materias} matérias, {assuntos} assuntos (lote {lote}){}{}",
        trocados("Lembretes", 0),
        trocados("Simulados", 1)
    ))
}

#[tokio::main(flavor = "current_thread")]
async fn servir(caminho: &Path) -> Result<(), Box<dyn Error>> {
    let banco = Mutex::new(Banco::abrir(caminho).inspect_err(|e| {
        registrar("servir", "abrir o banco", e);
    })?);
    // o texto dos erros do transporte pode repetir o pedido (e o conteúdo da pessoa): só o tipo
    let transporte = |e: &dyn Error| {
        tracing::error!(
            ferramenta = "servir",
            tipo = "transporte",
            "falha do transporte MCP"
        );
        e.to_string()
    };
    Bosco { banco }
        .serve(rmcp::transport::stdio())
        .await
        .map_err(|e| transporte(&e))?
        .waiting()
        .await
        .map_err(|e| transporte(&e))?;
    Ok(())
}
