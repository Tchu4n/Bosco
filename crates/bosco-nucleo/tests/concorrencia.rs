//! Spike 3: dois processos (o app e o `bosco-mcp`) gravando no mesmo banco (A-09, ADR-004).
//!
//! Os "processos" são este próprio binário de teste, reexecutado só com o teste `filho` e a
//! variável `BOSCO_FILHO`; sem ela, `filho` não faz nada.
//!
//! Calibração (dono, 2026-12-15): as cargas imitam o uso real (a pessoa em ritmo humano, a IA em rajadas curtas), porque o busy handler do SQLite não faz fila e quem espera espera a rajada inteira do outro.
//! Limite conhecido: um único processo que segure o banco por mais de 5 s seguidos (o limite da espera em `Banco::abrir`) ainda faz o outro receber `SQLITE_BUSY`.

use std::collections::BTreeSet;
use std::error::Error;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

use bosco_nucleo::banco::{Banco, Erro};
use bosco_nucleo::modelo::{Assunto, AssuntoId, Materia, MateriaId, TipoAssunto};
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
            tipo: TipoAssunto::Aula,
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

/// Tempos de um filho, impressos no stderr para o log do CI mostrar onde o tempo foi. Mede a
/// chamada inteira ao núcleo: a espera no `BEGIN IMMEDIATE` mais a transação até o `COMMIT`.
struct Medida {
    modo: String,
    inicio: Instant,
    lotes: u32,
    chamadas: Vec<Duration>,
}

impl Medida {
    fn chamar<T, E: std::fmt::Display + Into<Box<dyn Error>>>(
        &mut self,
        f: impl FnOnce() -> Result<T, E>,
    ) -> Result<T, Box<dyn Error>> {
        let t = Instant::now();
        let r = f();
        self.chamadas.push(t.elapsed());
        r.map_err(|e| {
            // uma chamada de ~5 s é o busy handler esgotado; bem menos que isso é outra causa
            self.imprimir(&format!("FALHOU em {:?}: {e}", t.elapsed()));
            e.into()
        })
    }

    fn imprimir(&self, fim: &str) {
        let mut d = self.chamadas.clone();
        d.sort();
        let maior = d.last().copied().unwrap_or_default();
        let mediana = d.get(d.len() / 2).copied().unwrap_or_default();
        eprintln!(
            "[filho {}] lotes={} chamadas={} laço={:?} maior chamada={maior:?} mediana={mediana:?} {fim}",
            self.modo,
            self.lotes,
            d.len(),
            self.inicio.elapsed(),
        );
    }
}

/// Barreira simples: cada filho marca que abriu o banco e espera os dois marcarem.
fn largada(pasta: &Path, base: u32) -> R {
    std::fs::write(pasta.join(format!("pronto-{base}")), "")?;
    let limite = Instant::now() + Duration::from_secs(30);
    loop {
        let prontos = std::fs::read_dir(pasta)?
            .filter(|e| {
                e.as_ref()
                    .is_ok_and(|e| e.file_name().to_string_lossy().starts_with("pronto-"))
            })
            .count();
        if prontos >= 2 {
            return Ok(());
        }
        if Instant::now() > limite {
            return Err("o outro processo não chegou na largada".into());
        }
        sleep(Duration::from_millis(1));
    }
}

/// O lado de "outro processo". Qualquer erro (um `SQLITE_BUSY`, por exemplo) sai com código
/// diferente de 0, e o teste pai falha.
#[test]
fn filho() -> R {
    let Ok(modo) = std::env::var("BOSCO_FILHO") else {
        return Ok(());
    };
    let caminho = std::env::var("BOSCO_BANCO")?;
    let caminho = Path::new(&caminho);
    let base: u32 = std::env::var("BOSCO_BASE")?.parse()?;
    let mut m = Medida {
        modo: format!("{modo} {base}"),
        inicio: Instant::now(),
        lotes: 0,
        chamadas: Vec::new(),
    };
    let mut banco = m.chamar(|| Banco::abrir(caminho))?;
    match modo.as_str() {
        // o plano pedia "200 seguidos"; mudou por decisão do dono em 2026-12-15, pela inanição medida no Windows (espera de 4,55 s de 5 s)
        "gravar" => {
            largada(caminho.parent().ok_or("banco sem pasta")?, base)?;
            m.inicio = Instant::now();
            for rajada in 0..LOTES / 10 {
                if rajada > 0 {
                    sleep(Duration::from_millis(200));
                }
                for i in 0..10 {
                    m.chamar(|| banco.aplicar(criar(base + rajada * 10 + i)))?;
                    m.lotes += 1;
                }
            }
        }
        // ritmo humano: 20 lotes com 50 a 150 ms entre eles; aplicar, desfazer e refazer leem o
        // estado e o registro dentro da transação antes de gravar
        "pessoa" => {
            largada(caminho.parent().ok_or("banco sem pasta")?, base)?;
            m.inicio = Instant::now();
            for i in 0..20 {
                if i > 0 {
                    sleep(Duration::from_millis(50 + u64::from(i * 37 % 101)));
                }
                m.chamar(|| banco.aplicar(criar(base + i)))?;
                m.chamar(|| banco.desfazer())?;
                m.chamar(|| banco.refazer())?;
                m.lotes += 1;
            }
        }
        // a IA disparando ferramentas: 5 rajadas de 10 chamadas seguidas, com pausa curta entre elas
        "ia" => {
            largada(caminho.parent().ok_or("banco sem pasta")?, base)?;
            m.inicio = Instant::now();
            for rajada in 0..5 {
                if rajada > 0 {
                    sleep(Duration::from_millis(200));
                }
                for i in 0..10 {
                    m.chamar(|| banco.aplicar(criar(base + rajada * 10 + i)))?;
                    m.lotes += 1;
                }
            }
        }
        // o núcleo escolhe os ids, dentro da transação
        "criar_assuntos" => {
            for i in 0..LOTES / 2 {
                let nomes = vec![format!("{base} {i} a"), format!("{base} {i} b")];
                m.chamar(|| {
                    banco.criar_assuntos(
                        Autor::IaMcp,
                        "Física",
                        nomes,
                        1,
                        jiff::civil::date(2027, 1, 11).at(7, 0, 0, 0),
                    )
                })?;
                m.lotes += 1;
            }
        }
        "um_lote" => {
            m.chamar(|| banco.aplicar(criar(base)))?;
            m.lotes += 1;
        }
        outro => return Err(format!("modo desconhecido: {outro}").into()),
    }
    m.imprimir("ok");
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
        processo("pessoa", &pasta.banco(), 1_000)?,
        processo("ia", &pasta.banco(), 2_000)?,
    ])?;
    // Cada lote cria um assunto, então lotes feitos e assuntos no estado batem; se um processo
    // gravasse a partir de um estado velho, um dos dois números se perderia.
    let banco = Banco::abrir(&pasta.banco())?;
    let feitos = banco.historico()?.len();
    assert!(feitos > 0);
    assert_eq!(banco.estado().filas.values().flatten().count(), feitos);
    Ok(())
}

/// Segura o banco por `tempo` noutra conexão, já preso quando volta; devolve quando soltou.
fn segurar(
    banco: PathBuf,
    tempo: Duration,
) -> Result<std::thread::JoinHandle<Result<Instant, rusqlite::Error>>, Box<dyn Error>> {
    let (preso, esperar) = std::sync::mpsc::channel();
    let outro = std::thread::spawn(move || {
        let outra = rusqlite::Connection::open(banco)?;
        outra.execute_batch("BEGIN IMMEDIATE")?;
        let _ = preso.send(());
        sleep(tempo);
        outra.execute_batch("COMMIT")?;
        Ok(Instant::now())
    });
    esperar.recv()?;
    Ok(outro)
}

/// Com folgas de 1 ou 2 ms entre as gravações do outro, quem olha de longe em longe nunca entra.
#[test]
fn percebe_logo_que_o_banco_soltou() -> R {
    let pasta = Pasta::nova("folga")?;
    let mut banco = Banco::abrir(&pasta.banco())?;
    let mut atrasos = Vec::new();
    for (id, ms) in (1..).zip([240, 250, 340, 350, 440]) {
        let outro = segurar(pasta.banco(), Duration::from_millis(ms))?;
        banco.aplicar(criar(id))?;
        let entrou = Instant::now();
        let soltou = outro.join().map_err(|_| "o outro parou no meio")??;
        atrasos.push(entrou.saturating_duration_since(soltou));
    }
    atrasos.sort();
    // a espera do próprio SQLite olha a cada 100 ms e daria de 78 a 88 ms nestes tempos
    assert!(atrasos[2] < Duration::from_millis(40), "{atrasos:?}");
    Ok(())
}

#[test]
fn desiste_depois_de_cinco_segundos() -> R {
    let pasta = Pasta::nova("limite")?;
    let mut banco = Banco::abrir(&pasta.banco())?;
    // a segunda espera conta do zero
    for id in 1..=2 {
        let outro = segurar(pasta.banco(), Duration::from_millis(6_500))?;
        let inicio = Instant::now();
        assert!(matches!(banco.aplicar(criar(id)), Err(Erro::Sqlite(_))));
        let esperou = inicio.elapsed();
        assert!(esperou >= Duration::from_millis(4_900), "{esperou:?}");
        assert!(esperou < Duration::from_millis(6_400), "{esperou:?}");
        outro.join().map_err(|_| "o outro parou no meio")??;
    }
    banco.aplicar(criar(3))?;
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
                ..Materia::default()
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

/// Com o banco aberto aqui, um app mais novo o migra: nenhuma gravação entra por cima.
#[test]
fn versao_subiu_no_meio() -> R {
    let pasta = Pasta::nova("versao-nova")?;
    let agora = jiff::civil::date(2027, 1, 11).at(7, 0, 0, 0);
    let mut banco = Banco::abrir(&pasta.banco())?;
    for id in 1..=3 {
        banco.aplicar(criar(id))?;
    }
    // sobra um lote para refazer
    banco.desfazer()?;
    let antes = banco.estado().clone();
    let outra = rusqlite::Connection::open(pasta.banco())?;
    let gravado = || -> Result<(i64, i64, i64), rusqlite::Error> {
        outra.query_row(
            "SELECT COUNT(*), SUM(desfeita), (SELECT COUNT(*) FROM assunto) FROM operacao",
            [],
            |l| Ok((l.get(0)?, l.get(1)?, l.get(2)?)),
        )
    };
    assert_eq!(gravado()?, (3, 1, 2));
    outra.pragma_update(None, "user_version", 12)?;

    let recusado = |r: Result<Option<u64>, Erro>| matches!(r, Err(Erro::VersaoNova(12)));
    assert!(recusado(banco.aplicar(criar(4)).map(Some)));
    // a linha mais nova e uma do meio
    assert!(recusado(banco.desfazer_lote(2, agora).map(Some)));
    assert!(recusado(banco.desfazer_lote(1, agora).map(Some)));
    assert!(recusado(banco.desfazer()));
    assert!(recusado(banco.refazer()));
    assert_eq!(gravado()?, (3, 1, 2));
    assert_eq!(banco.estado(), &antes);

    // a recusa não deixa a transação aberta: de volta à versão daqui, grava
    outra.pragma_update(None, "user_version", 11)?;
    assert_eq!(banco.refazer()?, Some(3));
    Ok(())
}
