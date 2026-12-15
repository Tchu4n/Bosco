//! Spike 3: dois processos (o app e o `bosco-mcp`) gravando no mesmo banco (A-09, ADR-004).
//!
//! Os "processos" são este próprio binário de teste, reexecutado só com o teste `filho` e a
//! variável `BOSCO_FILHO`; sem ela, `filho` não faz nada.

use std::collections::BTreeSet;
use std::error::Error;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

use bosco_nucleo::banco::Banco;
use bosco_nucleo::modelo::{Assunto, AssuntoId, Materia, MateriaId};
use bosco_nucleo::operacoes::{Autor, Lote, Operacao};

type R = Result<(), Box<dyn Error>>;

const LOTES: u32 = 200;

/// Pasta própria por teste, apagada no `Drop`.
struct Pasta(PathBuf);

impl Pasta {
    fn nova(nome: &str) -> Result<Self, Box<dyn Error>> {
        let caminho =
            std::env::temp_dir().join(format!("bosco-conc-{}-{nome}", std::process::id()));
        let _ = std::fs::remove_dir_all(&caminho);
        std::fs::create_dir_all(&caminho)?;
        Ok(Pasta(caminho))
    }

    fn banco(&self) -> PathBuf {
        self.0.join("bosco.db")
    }
}

impl Drop for Pasta {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn criar(id: u32) -> Lote {
    Lote {
        id: 0,
        autor: Autor::IaMcp,
        operacoes: vec![Operacao::CriarAssunto(Assunto {
            id: AssuntoId(id),
            materia: MateriaId(1),
            nome: format!("assunto {id}"),
            blocos: 1,
            adiamentos: 0,
        })],
    }
}

/// Sobe outro processo que roda `modo` no banco, com ids de assunto a partir de `base`.
fn processo(modo: &str, banco: &Path, base: u32) -> Result<Child, Box<dyn Error>> {
    Ok(Command::new(std::env::current_exe()?)
        .args(["--exact", "filho", "--nocapture", "--test-threads=1"])
        .env("BOSCO_FILHO", modo)
        .env("BOSCO_BANCO", banco)
        .env("BOSCO_BASE", base.to_string())
        // o stderr fica: é onde aparece o erro de um filho que falhou
        .stdout(Stdio::null())
        .spawn()?)
}

fn esperar(filhos: Vec<Child>) -> R {
    for mut f in filhos {
        let status = f.wait()?;
        assert!(status.success(), "processo filho falhou: {status}");
    }
    Ok(())
}

/// O lado de "outro processo". Qualquer erro (um `SQLITE_BUSY`, por exemplo) sai com código
/// diferente de 0, e o teste pai falha.
#[test]
fn filho() -> R {
    let Ok(modo) = std::env::var("BOSCO_FILHO") else {
        return Ok(());
    };
    let mut banco = Banco::abrir(Path::new(&std::env::var("BOSCO_BANCO")?))?;
    let base: u32 = std::env::var("BOSCO_BASE")?.parse()?;
    match modo.as_str() {
        "gravar" => {
            for i in 0..LOTES {
                banco.aplicar(criar(base + i))?;
            }
        }
        // aplicar, desfazer e refazer leem o estado e o registro dentro da transação antes de gravar
        "ler_e_gravar" => {
            for i in 0..LOTES {
                banco.aplicar(criar(base + i))?;
                banco.desfazer()?;
                banco.refazer()?;
            }
        }
        // o núcleo escolhe os ids, dentro da transação
        "criar_assuntos" => {
            for i in 0..LOTES / 2 {
                let nomes = vec![format!("{base} {i} a"), format!("{base} {i} b")];
                banco.criar_assuntos(Autor::IaMcp, "Física", nomes, 1)?;
            }
        }
        "um_lote" => {
            banco.aplicar(criar(base))?;
        }
        outro => return Err(format!("modo desconhecido: {outro}").into()),
    }
    Ok(())
}

#[test]
fn duas_conexoes_gravando() -> R {
    let pasta = Pasta::nova("gravando")?;
    // cria o esquema antes, para os dois filhos começarem juntos na gravação
    drop(Banco::abrir(&pasta.banco())?);
    esperar(vec![
        processo("gravar", &pasta.banco(), 1_000)?,
        processo("gravar", &pasta.banco(), 2_000)?,
    ])?;
    let banco = Banco::abrir(&pasta.banco())?;
    assert_eq!(banco.historico()?.len(), 400);
    assert_eq!(banco.estado().filas.values().flatten().count(), 400);
    Ok(())
}

#[test]
fn leitura_antes_da_escrita() -> R {
    let pasta = Pasta::nova("leitura")?;
    drop(Banco::abrir(&pasta.banco())?);
    esperar(vec![
        processo("ler_e_gravar", &pasta.banco(), 1_000)?,
        processo("ler_e_gravar", &pasta.banco(), 2_000)?,
    ])?;
    // Cada lote cria um assunto, então lotes feitos e assuntos no estado batem; se um processo
    // gravasse a partir de um estado velho, um dos dois números se perderia.
    let banco = Banco::abrir(&pasta.banco())?;
    let feitos = banco.historico()?.len();
    assert!(feitos > 0);
    assert_eq!(banco.estado().filas.values().flatten().count(), feitos);
    Ok(())
}

#[test]
fn ids_de_assunto_nunca_repetem() -> R {
    let pasta = Pasta::nova("ids")?;
    Banco::abrir(&pasta.banco())?.aplicar(Lote {
        id: 0,
        autor: Autor::Pessoa,
        operacoes: vec![Operacao::CriarMateria(
            MateriaId(1),
            Materia {
                nome: "Física".into(),
            },
        )],
    })?;
    esperar(vec![
        processo("criar_assuntos", &pasta.banco(), 1)?,
        processo("criar_assuntos", &pasta.banco(), 2)?,
    ])?;
    let banco = Banco::abrir(&pasta.banco())?;
    let ids: BTreeSet<_> = banco
        .estado()
        .filas
        .values()
        .flatten()
        .map(|a| a.id)
        .collect();
    assert_eq!(ids.len(), 400);
    Ok(())
}

#[test]
fn versao_muda_com_escrita_externa() -> R {
    let pasta = Pasta::nova("versao")?;
    let mut banco = Banco::abrir(&pasta.banco())?;
    let antes = banco.versao_dados()?;
    assert_eq!(banco.versao_dados()?, antes, "sem escrita, a versão fica");
    esperar(vec![processo("um_lote", &pasta.banco(), 1)?])?;
    assert_ne!(banco.versao_dados()?, antes);
    // e reler traz o que o outro processo gravou
    assert_eq!(banco.recarregar()?.filas.values().flatten().count(), 1);
    Ok(())
}
