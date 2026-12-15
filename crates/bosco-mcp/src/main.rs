//! Conector MCP do Bosco (ADR-004): abre o banco direto e expõe à IA as operações do núcleo.
//! Uso: `bosco-mcp <caminho do banco>`; o caminho vem só do primeiro argumento.

use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard};

use bosco_nucleo::banco::Banco;
use bosco_nucleo::operacoes::Autor;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::{ServerHandler, ServiceExt, schemars, tool, tool_handler, tool_router};
use serde::Deserialize;

struct Bosco {
    // shortcut: o SQLite roda síncrono dentro do handler (até 5 s de busy_timeout) e trava o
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

#[tool_router]
impl Bosco {
    #[tool(description = "Lista os nomes das matérias, um por linha.")]
    fn listar_materias(&self) -> Result<String, String> {
        let mut banco = self.travar()?;
        let estado = banco.recarregar().map_err(|e| e.to_string())?;
        let nomes: Vec<_> = estado.materias.values().map(|m| m.nome.as_str()).collect();
        Ok(nomes.join("\n"))
    }

    #[tool(
        description = "Cria assuntos no fim da fila de uma matéria, num passo só do histórico (desfeito de uma vez). Mande todos os nomes numa chamada só, em vez de uma chamada por assunto."
    )]
    fn criar_assuntos(&self, Parameters(p): Parameters<CriarAssuntos>) -> Result<String, String> {
        let n = p.nomes.len();
        let lote = self
            .travar()?
            .criar_assuntos(Autor::IaMcp, &p.materia, p.nomes, p.blocos)
            .map_err(|e| e.to_string())?;
        Ok(format!(
            "{n} assuntos criados em \"{}\" (lote {lote})",
            p.materia
        ))
    }

    #[tool(description = "Desfaz o último passo do histórico, seja da pessoa ou da IA.")]
    fn desfazer_ultimo(&self) -> Result<String, String> {
        match self.travar()?.desfazer().map_err(|e| e.to_string())? {
            Some(lote) => Ok(format!("lote {lote} desfeito")),
            None => Ok("nada a desfazer".into()),
        }
    }
}

impl Bosco {
    fn travar(&self) -> Result<MutexGuard<'_, Banco>, String> {
        self.banco
            .lock()
            .map_err(|_| "o conector falhou num pedido anterior; reinicie-o".to_owned())
    }
}

#[allow(clippy::unused_async_trait_impl)] // o `#[tool_handler]` gera funções async do trait sem `.await`
#[tool_handler]
impl ServerHandler for Bosco {}

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let caminho: PathBuf = std::env::args_os()
        .nth(1)
        .ok_or("uso: bosco-mcp <caminho do banco>")?
        .into();
    let banco = Mutex::new(Banco::abrir(&caminho)?);
    Bosco { banco }
        .serve(rmcp::transport::stdio())
        .await?
        .waiting()
        .await?;
    Ok(())
}
