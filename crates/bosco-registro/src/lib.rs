//! Registro de erros do app e do conector (docs/sistema/diagnostico.md): uma linha JSON por
//! evento, arquivo diário, 7 arquivos por programa. O núcleo não depende disto.

use std::fmt;
use std::path::{Path, PathBuf};

use serde_json::{Map, Value};
use tracing::field::{Field, Visit};
use tracing::{Dispatch, Event, Subscriber};
use tracing_appender::rolling::{Builder, Rotation};
use tracing_subscriber::fmt::format::Writer;
use tracing_subscriber::fmt::time::{FormatTime, SystemTime};
use tracing_subscriber::fmt::{FmtContext, FormatEvent, FormatFields};
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::registry::LookupSpan;
use tracing_subscriber::{EnvFilter, Layer};

const IDENTIFICADOR: &str = "dev.bosco.estudos";
const ARQUIVOS: usize = 7;

/// A pasta de registros do conector, a mesma que o Tauri dá ao app (`app_log_dir`).
/// Sem pasta válida (variável ausente, vazia ou relativa) não há registro.
#[must_use]
pub fn pasta_do_conector() -> Option<PathBuf> {
    let var = |nome| std::env::var(nome).ok();
    base_de_dados(
        cfg!(windows),
        var("LOCALAPPDATA").as_deref(),
        var("XDG_DATA_HOME").as_deref(),
        var("HOME").as_deref(),
    )
}

/// O cálculo de `pasta_do_conector`, sem tocar no ambiente. Como o crate `dirs` (que seria uma
/// dependência nova): `%LOCALAPPDATA%` no Windows; `$XDG_DATA_HOME` ou `$HOME/.local/share`
/// no Linux; valor vazio ou relativo é ignorado, para o registro nunca cair na pasta atual.
#[must_use]
pub fn base_de_dados(
    windows: bool,
    local_app_data: Option<&str>,
    xdg_data_home: Option<&str>,
    home: Option<&str>,
) -> Option<PathBuf> {
    let absoluto = |v: Option<&str>| v.map(PathBuf::from).filter(|p| p.is_absolute());
    let base = if windows {
        absoluto(local_app_data)?
    } else {
        absoluto(xdg_data_home).or_else(|| absoluto(home).map(|h| h.join(".local/share")))?
    };
    Some(base.join(IDENTIFICADOR).join("logs"))
}

/// O panic veio de código do Bosco? Só então o texto dele é registrado: o de dependências
/// (o Tauri, por exemplo) pode repetir dados da pessoa, e o caminho absoluto de uma
/// dependência traz o nome do usuário. O cargo dá caminho relativo à raiz para os crates do
/// workspace (`crates/...` e `app/...`).
#[must_use]
pub fn eh_do_bosco(arquivo: &str) -> bool {
    let caminho = Path::new(arquivo);
    caminho.is_relative()
        && caminho
            .components()
            .next()
            .is_some_and(|c| c.as_os_str() == "crates" || c.as_os_str() == "app")
}

/// `montar` no nível de `BOSCO_LOG` (ou WARN).
///
/// # Errors
/// A pasta não pôde ser criada.
pub fn montar(
    pasta: &Path,
    programa: &'static str,
) -> Result<Dispatch, Box<dyn std::error::Error>> {
    montar_com_nivel(pasta, programa, std::env::var("BOSCO_LOG").ok().as_deref())
}

/// Monta o registro de `programa` ("app" ou "bosco-mcp") em `pasta`, no filtro `nivel` (sintaxe
/// do `EnvFilter`) ou WARN. O `rmcp` fica em WARN sempre: em níveis altos ele grava os
/// pedidos e respostas inteiros, que levam o conteúdo da pessoa.
///
/// # Errors
/// A pasta não pôde ser criada.
pub fn montar_com_nivel(
    pasta: &Path,
    programa: &'static str,
    nivel: Option<&str>,
) -> Result<Dispatch, Box<dyn std::error::Error>> {
    std::fs::create_dir_all(pasta)?;
    // O prefixo não pode ser prefixo do outro programa: a limpeza dos arquivos velhos
    // casa por prefixo e apagaria os do vizinho.
    let arquivo = Builder::new()
        .rotation(Rotation::DAILY)
        .filename_prefix(if programa == "app" {
            "bosco-app"
        } else {
            programa
        })
        .filename_suffix("log")
        .max_log_files(ARQUIVOS)
        .build(pasta)?;
    let filtro = || {
        let nivel = nivel.filter(|n| !n.is_empty()).unwrap_or("warn");
        EnvFilter::try_new(format!("{nivel},rmcp=warn"))
            .unwrap_or_else(|_| EnvFilter::new("warn,rmcp=warn"))
    };
    let json = tracing_subscriber::fmt::layer()
        .event_format(Linha { programa })
        .with_writer(arquivo)
        .with_filter(filtro());
    // no console só em debug (no conector o stdout é o protocolo; por isso stderr)
    let console = cfg!(debug_assertions).then(|| {
        tracing_subscriber::fmt::layer()
            .with_writer(std::io::stderr)
            .with_filter(filtro())
    });
    let sub = tracing_subscriber::registry().with(json).with(console);
    Ok(Dispatch::new(sub))
}

/// `montar` como registro do processo, mais o hook que registra panics (encadeando o anterior).
/// A escrita é direta, sem fila: uma fila perderia a linha do panic se o processo saísse logo
/// depois (o Tauri sai por `process::exit`) e calaria os erros seguintes de um processo que
/// continua vivo após um panic contido (o rmcp contém o de cada pedido). Só WARN e ERROR vão
/// para o arquivo, e são raros. Falhar aqui não impede o programa de abrir: devolve `false`
/// (e avisa no console em debug).
#[must_use]
pub fn iniciar(pasta: &Path, programa: &'static str) -> bool {
    let Ok(dispatch) = montar(pasta, programa).inspect_err(|e| {
        if cfg!(debug_assertions) {
            eprintln!("sem registro de erros: {e}");
        }
    }) else {
        return false;
    };
    if tracing::dispatcher::set_global_default(dispatch).is_err() {
        return false;
    }
    let anterior = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let arquivo = info.location().map_or("?", |l| l.file());
        if eh_do_bosco(arquivo) {
            let local = format!(
                "{arquivo}:{}",
                info.location().map_or(0, std::panic::Location::line)
            );
            tracing::error!(
                message = "panic",
                tipo = "panic",
                error = %info.payload_as_str().unwrap_or("sem texto"),
                local,
            );
        } else {
            tracing::error!(
                message = "panic",
                tipo = "panic_externo",
                error = "texto omitido"
            );
        }
        anterior(info);
    }));
    true
}

/// Uma linha JSON plana por evento, com os campos fixos de docs/sistema/diagnostico.md.
struct Linha {
    programa: &'static str,
}

#[derive(Default)]
struct Campos(Map<String, Value>);

impl Visit for Campos {
    fn record_debug(&mut self, campo: &Field, valor: &dyn fmt::Debug) {
        self.0
            .insert(campo.name().into(), format!("{valor:?}").into());
    }
    fn record_str(&mut self, campo: &Field, valor: &str) {
        self.0.insert(campo.name().into(), valor.into());
    }
    fn record_u64(&mut self, campo: &Field, valor: u64) {
        self.0.insert(campo.name().into(), valor.into());
    }
    fn record_i64(&mut self, campo: &Field, valor: i64) {
        self.0.insert(campo.name().into(), valor.into());
    }
    fn record_bool(&mut self, campo: &Field, valor: bool) {
        self.0.insert(campo.name().into(), valor.into());
    }
}

impl<S, N> FormatEvent<S, N> for Linha
where
    S: Subscriber + for<'a> LookupSpan<'a>,
    N: for<'a> FormatFields<'a> + 'static,
{
    fn format_event(
        &self,
        _: &FmtContext<'_, S, N>,
        mut saida: Writer<'_>,
        evento: &Event<'_>,
    ) -> fmt::Result {
        let mut hora = String::new();
        SystemTime.format_time(&mut Writer::new(&mut hora))?;
        let meta = evento.metadata();
        let mut linha = Map::new();
        linha.insert("timestamp".into(), hora.into());
        linha.insert("level".into(), meta.level().as_str().into());
        linha.insert("target".into(), meta.target().into());
        let mut campos = Campos::default();
        evento.record(&mut campos);
        linha.extend(campos.0);
        linha.insert("app_version".into(), env!("CARGO_PKG_VERSION").into());
        linha.insert("os".into(), std::env::consts::OS.into());
        linha.insert("programa".into(), self.programa.into());
        writeln!(saida, "{}", Value::Object(linha))
    }
}
