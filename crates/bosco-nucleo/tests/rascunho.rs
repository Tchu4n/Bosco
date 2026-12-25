//! O rascunho do assistente inicial: padrões, conferência por passo, arquivo, prévia e o
//! Começar (`Banco::criar_plano`).
//!
//! Os "processos" do teste de concorrência são este próprio binário de teste, reexecutado só com o
//! teste `filho` e a variável `BOSCO_FILHO` (mesmo padrão de `concorrencia.rs`).

use std::error::Error;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

use bosco_nucleo::banco::{Banco, Erro};
use bosco_nucleo::modelo::{Conteudo, Plano, TipoFase};
use bosco_nucleo::modelos::{Modelo, RetaFinal};
use bosco_nucleo::operacoes::{self, Autor};
use bosco_nucleo::rascunho::{self, AvisoRascunho, MateriaDoRascunho, Rascunho};
use jiff::ToSpan;
use jiff::civil::{Weekday, date as d, time};

type R = Result<(), Box<dyn Error>>;

/// Pasta própria por teste, apagada no `Drop`.
struct Pasta(PathBuf);

impl Pasta {
    fn nova(nome: &str) -> Result<Self, Box<dyn Error>> {
        let caminho =
            std::env::temp_dir().join(format!("bosco-rasc-{}-{nome}", std::process::id()));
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

fn enem() -> Rascunho {
    Rascunho::novo(Modelo::Enem, d(2026, 12, 30))
}

fn do_zero() -> Rascunho {
    Rascunho::novo(Modelo::DoZero, d(2026, 12, 30))
}

#[test]
fn novo_enem_padroes() {
    let r = enem();
    assert_eq!(r.modelo, Modelo::Enem);
    assert_eq!(r.inicio, d(2027, 1, 4));
    assert_eq!(r.limite, Some(d(2027, 11, 7)));
    assert_eq!(r.nome_plano, "ENEM 2027");
    assert_eq!(r.reta_final, RetaFinal::Padrao);
    assert_eq!(r.materias.len(), 6);
    assert!(r.materias.iter().all(|m| m.marcada));
    assert_eq!(r.materias[0].nome, "Matemática");
    assert_eq!(r.materias[0].cor, "materia/mat");
    assert_eq!(r.blocos.len(), 3);
    assert_eq!(r.dias_ativos.len(), 6);
    assert!(!r.dias_ativos.contains(&Weekday::Sunday));
    assert_eq!(r.tempo_livre_minutos_semana, 240);
    assert_eq!(r.passo, 1);
}

#[test]
fn novo_do_zero_padroes() {
    let r = do_zero();
    assert_eq!(r.inicio, d(2027, 1, 4));
    assert_eq!(r.limite, None);
    assert_eq!(r.nome_plano, "");
    assert_eq!(r.reta_final, RetaFinal::Sem);
    assert_eq!(r.materias.len(), 0);
    assert_eq!(r.tempo_livre_minutos_semana, 0);
    // numa segunda, a próxima segunda é a da semana seguinte
    assert_eq!(
        Rascunho::novo(Modelo::DoZero, d(2027, 1, 4)).inicio,
        d(2027, 1, 11)
    );
}

#[test]
fn conferir_datas() {
    let mut r = enem();
    r.limite = Some(d(2026, 12, 1));
    assert!(matches!(
        r.conferir(2).erros[..],
        [Erro::LimiteAntesDoInicio]
    ));
    r.limite = Some(r.inicio);
    assert!(matches!(
        r.conferir(2).erros[..],
        [Erro::LimiteAntesDoInicio]
    ));
    r.limite = None;
    assert!(!r.conferir(2).erros.is_empty());

    // 3 semanas: só o aviso
    r.limite = Some(d(2027, 1, 25));
    let c = r.conferir(2);
    assert!(c.erros.is_empty());
    assert_eq!(c.avisos, vec![AvisoRascunho::PlanoCurto { semanas: 3 }]);

    // 4 semanas ou mais: sem aviso
    r.limite = Some(d(2027, 2, 1));
    let c = r.conferir(2);
    assert!(c.erros.is_empty() && c.avisos.is_empty());
}

#[test]
fn conferir_perfil() {
    let mut r = enem();
    assert!(r.conferir(1).erros.is_empty());
    r.perfil.nome = "x".repeat(41);
    assert!(matches!(r.conferir(1).erros[..], [Erro::NomeLongo]));
    // nome longo não trava o passo 2
    assert!(r.conferir(2).erros.is_empty());
}

#[test]
fn conferir_materias() {
    let mut r = enem();
    assert!(r.conferir(3).erros.is_empty());
    for m in &mut r.materias {
        m.marcada = false;
    }
    assert!(!r.conferir(3).erros.is_empty());

    let mut r = do_zero();
    r.materias.push(materia("x".repeat(25), true));
    assert!(matches!(
        r.conferir(3).erros[..],
        [Erro::NomeDeMateriaInvalido(_)]
    ));
    // desmarcada não conta
    r.materias[0].marcada = false;
    r.materias.push(materia("Latim".into(), true));
    assert!(r.conferir(3).erros.is_empty());
    // como o núcleo confere ao criar: sem olhar maiúsculas nem espaços nas pontas
    r.materias.push(materia(" LATIM".into(), true));
    assert!(matches!(
        r.conferir(3).erros[..],
        [Erro::NomeDeMateriaRepetido(_)]
    ));
}

#[test]
fn conferir_dia() {
    let mut r = enem();
    assert!(r.conferir(4).erros.is_empty());
    r.dias_ativos.clear();
    assert!(matches!(r.conferir(4).erros[..], [Erro::SemDia]));
    let mut r = enem();
    r.blocos.clear();
    assert!(matches!(r.conferir(4).erros[..], [Erro::SemBloco]));
    let mut r = enem();
    r.blocos[1].inicio = time(10, 0, 0, 0);
    assert!(matches!(r.conferir(4).erros[..], [Erro::BlocosSobrepostos]));
    // o passo 5 (Assuntos) nunca bloqueia
    assert!(r.conferir(5).erros.is_empty());
}

fn materia(nome: String, marcada: bool) -> MateriaDoRascunho {
    MateriaDoRascunho {
        nome,
        icone: "book".into(),
        cor: "materia/mat".into(),
        marcada,
        modelo: None,
        assuntos: Vec::new(),
    }
}

#[test]
fn gravar_ler_volta_igual() -> R {
    let pasta = Pasta::nova("volta")?;
    assert!(rascunho::ler(&pasta.0)?.is_none());
    let mut r = enem();
    r.passo = 3;
    r.perfil.nome = "Ana".into();
    r.materias[0].assuntos = vec!["Funções".into(), "Logaritmos".into()];
    r.reta_final = RetaFinal::Personalizada(d(2027, 9, 1));
    rascunho::gravar(&pasta.0, &r)?;
    assert_eq!(rascunho::ler(&pasta.0)?, Some(r.clone()));
    // regravar troca o arquivo sem deixar o temporário
    r.passo = 4;
    rascunho::gravar(&pasta.0, &r)?;
    assert_eq!(rascunho::ler(&pasta.0)?.map(|x| x.passo), Some(4));
    let arquivos = std::fs::read_dir(&pasta.0)?.count();
    assert_eq!(arquivos, 1);
    rascunho::apagar(&pasta.0)?;
    assert!(rascunho::ler(&pasta.0)?.is_none());
    // apagar o que não existe não é erro
    rascunho::apagar(&pasta.0)?;
    Ok(())
}

#[test]
fn arquivo_corrompido_vira_none() -> R {
    let pasta = Pasta::nova("corrompido")?;
    let arquivo = pasta.0.join("rascunho.json");
    std::fs::write(&arquivo, "{\"versao\": 1, \"modelo\": \"Enem\", \"pas")?;
    assert!(rascunho::ler(&pasta.0)?.is_none());

    // versão desconhecida, mesmo com o resto legível
    let mut r = serde_json::to_value(enem())?;
    r["versao"] = 99.into();
    std::fs::write(&arquivo, serde_json::to_string(&r)?)?;
    assert!(rascunho::ler(&pasta.0)?.is_none());

    // e o motivo fica disponível para quem registra
    assert_eq!(
        rascunho::ler_com_motivo(&pasta.0)?,
        rascunho::Leitura::Ilegivel
    );
    std::fs::remove_file(&arquivo)?;
    assert_eq!(
        rascunho::ler_com_motivo(&pasta.0)?,
        rascunho::Leitura::Ausente
    );
    Ok(())
}

#[test]
fn previa_cresce_com_o_rascunho() {
    let mut r = enem();
    let p = r.previa();
    assert_eq!(p.saudacao, "Bom dia");
    assert_eq!(
        p.fases.iter().map(|f| f.nome.as_str()).collect::<Vec<_>>(),
        ["1º semestre", "2º semestre", "Reta final"]
    );
    assert!(p.fases[0].grade.is_some() && p.fases[1].grade.is_none());
    assert_eq!(p.materias.len(), 6);
    // 3 blocos × 6 dias
    assert_eq!(p.semana.len(), 18);
    assert_eq!(p.assuntos_por_materia[0], ("Matemática".to_owned(), 0));

    r.perfil.nome = "Ana".into();
    r.materias[1].marcada = false;
    r.materias[0].assuntos = vec!["a".into(), "  ".into(), " b ".into()];
    let p = r.previa();
    assert_eq!(p.saudacao, "Bom dia, Ana");
    assert_eq!(p.materias.len(), 5);
    assert_eq!(p.assuntos_por_materia[0].1, 2);
    // Física desmarcada: o bloco dela fica livre, e as outras mantêm o lugar
    assert!(p.semana.iter().any(|c| c.conteudo == Conteudo::Livre));

    // sem data limite, a prévia não tem fases, e a semana continua
    r.limite = None;
    let p = r.previa();
    assert_eq!(p.fases.len(), 0);
    assert_eq!(p.semana.len(), 18);
}

fn estado_do_plano(banco: &Banco) -> Plano {
    banco.estado().clone()
}

#[test]
fn criar_plano_um_lote() -> R {
    let pasta = Pasta::nova("lote")?;
    let mut banco = Banco::abrir(&pasta.banco())?;
    let vazio = estado_do_plano(&banco);
    assert_eq!(vazio.fases.len(), 0);

    let mut r = enem();
    r.perfil.nome = "Ana".into();
    r.materias[0].assuntos = vec!["Funções".into(), String::new(), " Logaritmos ".into()];
    r.materias[3].marcada = false;
    let lote = banco.criar_plano(&r)?;
    assert_eq!(banco.historico()?, vec![lote]);

    let p = banco.estado();
    assert_eq!(p.nome, "ENEM 2027");
    assert_eq!(p.perfil.nome, "Ana");
    assert_eq!(p.inicio, d(2027, 1, 4));
    assert_eq!(p.limite, d(2027, 11, 7));
    assert_eq!(p.materias.len(), 5);
    assert!(p.materias.values().all(|m| m.nome != "Biologia"));
    assert_eq!(p.blocos, r.blocos);
    assert_eq!(p.tempo_livre_minutos_semana, 240);
    assert_eq!(p.fases.len(), 3);
    assert_eq!(p.fases[2].tipo, TipoFase::SoSimulados);
    // a grade da prévia é a que vai para o plano
    assert_eq!(p.fases, r.previa().fases);
    let fila = p.filas.values().next().ok_or("sem fila")?;
    assert_eq!(
        fila.iter().map(|a| a.nome.as_str()).collect::<Vec<_>>(),
        ["Funções", "Logaritmos"]
    );
    assert!(fila.iter().all(|a| a.blocos == 1));

    let feito = estado_do_plano(&banco);
    assert_eq!(banco.desfazer()?, Some(lote));
    assert_eq!(*banco.estado(), vazio, "o Desfazer volta ao Hoje vazio");
    assert_eq!(banco.estado().fases.len(), 0);
    assert_eq!(banco.refazer()?, Some(lote));
    assert_eq!(*banco.estado(), feito, "o Refazer traz o plano de volta");
    Ok(())
}

#[test]
fn criar_plano_do_zero_com_materia_acrescentada() -> R {
    let pasta = Pasta::nova("zero")?;
    let mut banco = Banco::abrir(&pasta.banco())?;
    let mut r = do_zero();
    r.limite = Some(d(2027, 6, 30));
    r.materias.push(materia("Latim".into(), true));
    r.materias.push(materia("Grego".into(), false));
    r.materias.push(materia("Retórica".into(), true));
    banco.criar_plano(&r)?;
    let nomes: Vec<_> = banco
        .estado()
        .materias
        .values()
        .map(|m| m.nome.as_str())
        .collect();
    assert_eq!(nomes, ["Latim", "Retórica"]);
    assert_eq!(banco.estado().fases.len(), 1);

    // um rascunho com erro não grava nada
    let pasta = Pasta::nova("zero-ruim")?;
    let mut banco = Banco::abrir(&pasta.banco())?;
    let mut ruim = do_zero();
    ruim.limite = Some(d(2027, 6, 30));
    assert!(matches!(banco.criar_plano(&ruim), Err(Erro::SemMateria)));
    assert_eq!(banco.historico()?.len(), 0);
    Ok(())
}

#[test]
fn criar_plano_duas_vezes() -> R {
    let pasta = Pasta::nova("duas")?;
    let mut banco = Banco::abrir(&pasta.banco())?;
    banco.criar_plano(&enem())?;
    assert!(matches!(banco.criar_plano(&enem()), Err(Erro::JaTemPlano)));
    assert_eq!(banco.historico()?.len(), 1);
    Ok(())
}

/// Espera os dois filhos abrirem o banco, para largarem juntos.
fn largada(pasta: &Path, quem: &str) -> R {
    std::fs::write(pasta.join(format!("pronto-{quem}")), "")?;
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

fn plano_importado() -> Result<Plano, Box<dyn Error>> {
    Ok(include_str!("fixtures/enem_medicina.json").parse()?)
}

/// O lado de "outro processo": `criar` chama `criar_plano`, `importar` chama `importar`.
#[test]
fn filho() -> R {
    let Ok(modo) = std::env::var("BOSCO_FILHO") else {
        return Ok(());
    };
    let banco_caminho = PathBuf::from(std::env::var("BOSCO_BANCO")?);
    let pasta = banco_caminho.parent().ok_or("banco sem pasta")?;
    let mut banco = Banco::abrir(&banco_caminho)?;
    largada(pasta, &modo)?;
    match modo.as_str() {
        "criar" => {
            let resultado = match banco.criar_plano(&enem()) {
                Ok(_) => "ok",
                Err(Erro::JaTemPlano) => "ja",
                Err(e) => return Err(e.into()),
            };
            std::fs::write(pasta.join("resultado-criar"), resultado)?;
        }
        "importar" => {
            banco.importar(Autor::IaMcp, plano_importado()?)?;
        }
        outro => return Err(format!("modo desconhecido: {outro}").into()),
    }
    Ok(())
}

fn processo(modo: &str, banco: &Path) -> Result<Child, Box<dyn Error>> {
    Ok(Command::new(std::env::current_exe()?)
        .args(["--exact", "filho", "--nocapture", "--test-threads=1"])
        .env("BOSCO_FILHO", modo)
        .env("BOSCO_BANCO", banco)
        .stdout(Stdio::null())
        .spawn()?)
}

#[test]
fn criar_plano_com_a_ia_importando() -> R {
    let esperado = plano_importado()?;
    for rodada in 0..8 {
        let pasta = Pasta::nova(&format!("ia-{rodada}"))?;
        drop(Banco::abrir(&pasta.banco())?);
        let filhos = [
            processo("criar", &pasta.banco())?,
            processo("importar", &pasta.banco())?,
        ];
        for mut f in filhos {
            let status = f.wait()?;
            assert!(status.success(), "processo filho falhou: {status}");
        }
        let resultado = std::fs::read_to_string(pasta.0.join("resultado-criar"))?;
        let mut banco = Banco::abrir(&pasta.banco())?;
        let lotes = banco.historico()?.len();
        let estado = banco.recarregar()?.clone();
        // a IA importa sempre por cima: o plano final é o importado, inteiro, nunca misturado
        // com as matérias ou os assuntos do assistente
        assert_eq!(estado.materias, esperado.materias, "rodada {rodada}");
        assert_eq!(estado.filas, esperado.filas, "rodada {rodada}");
        assert_eq!(estado.fases, esperado.fases, "rodada {rodada}");
        assert_eq!(estado.nome, esperado.nome);
        match resultado.as_str() {
            "ok" => assert_eq!(lotes, 2, "o plano do assistente e depois o importado"),
            "ja" => assert_eq!(lotes, 1, "a IA chegou primeiro"),
            outro => return Err(format!("resultado inesperado: {outro}").into()),
        }
    }
    Ok(())
}

#[test]
fn criar_plano_com_plano_importado_por_outra_conexao() -> R {
    // A abre com o cache vazio; B importa; A tem que ver o plano do banco, não o seu cache
    let pasta = Pasta::nova("duas-conexoes")?;
    let mut a = Banco::abrir(&pasta.banco())?;
    let mut b = Banco::abrir(&pasta.banco())?;
    assert_eq!(a.estado().fases.len(), 0);
    let importado = plano_importado()?;
    let lote = b.importar(Autor::IaMcp, importado.clone())?;
    assert!(matches!(a.criar_plano(&enem()), Err(Erro::JaTemPlano)));
    assert_eq!(a.historico()?, vec![lote]);
    let estado = a.recarregar()?.clone();
    assert_eq!(estado.materias, importado.materias);
    assert_eq!(estado.fases, importado.fases);
    assert_eq!(estado.nome, importado.nome);
    Ok(())
}

#[test]
fn enem_curto_com_reta_final_padrao_vira_sem() -> R {
    // 5 semanas: o início da reta final padrão (63 dias antes) cairia antes do início
    let mut r = enem();
    r.limite = Some(r.inicio.saturating_add(35.days()));
    let p = r.previa();
    assert_eq!(p.fases.len(), 1);
    assert_eq!(p.fases[0].tipo, TipoFase::Conteudo);
    let pasta = Pasta::nova("curto")?;
    let mut banco = Banco::abrir(&pasta.banco())?;
    banco.criar_plano(&r)?;
    assert_eq!(banco.estado().fases, p.fases);
    Ok(())
}

#[test]
fn grade_do_enem_vem_do_nome_da_materia() {
    let normal = enem();
    let mut trocado = enem();
    trocado.materias.swap(0, 1);
    // mesma grade: Matemática e Física mantêm o lugar na semana, só os ids provisórios mudam
    assert_eq!(grade_por_nome(&normal), grade_por_nome(&trocado));
}

#[test]
fn previa_traz_meses_e_semanas_da_reta_final() {
    let mut r = Rascunho::novo(Modelo::Enem, d(2026, 12, 18));
    r.inicio = d(2027, 1, 4);
    r.limite = Some(d(2027, 11, 7));
    let p = r.previa();
    assert_eq!(p.meses, 10);
    assert!(p.plano_longo);
    assert_eq!(p.semanas_da_reta_final, Some(9));
    r.reta_final = RetaFinal::Personalizada(d(2027, 9, 12));
    assert_eq!(r.previa().semanas_da_reta_final, Some(8));
    r.reta_final = RetaFinal::Personalizada(d(2027, 9, 13));
    assert_eq!(r.previa().semanas_da_reta_final, None);
    r.reta_final = RetaFinal::Sem;
    assert_eq!(r.previa().semanas_da_reta_final, None);
    // plano curto: o Padrão vira Sem e não há reta final para mostrar
    r.limite = Some(d(2027, 2, 1));
    r.reta_final = RetaFinal::Padrao;
    let curto = r.previa();
    assert_eq!((curto.meses, curto.semanas_da_reta_final), (0, None));
    assert!(!curto.plano_longo);
    r.limite = Some(d(2027, 6, 30));
    assert!(!r.previa().plano_longo); // 5 meses
    r.limite = Some(d(2027, 7, 4));
    assert!(r.previa().plano_longo); // 6 meses
    r.limite = None;
    assert_eq!(r.previa().meses, 0);
}

#[test]
fn conferencia_aponta_a_materia_com_erro() {
    let mut r = Rascunho::novo(Modelo::DoZero, d(2026, 12, 18));
    let m = |nome: &str| MateriaDoRascunho {
        nome: nome.into(),
        icone: "atom".into(),
        cor: "materia/fis".into(),
        marcada: true,
        modelo: None,
        assuntos: vec![],
    };
    let mut desmarcada = m("Física");
    desmarcada.marcada = false;
    r.materias = vec![m("Física"), desmarcada, m("Física"), m(""), m("Química")];
    let c = r.conferir(3);
    assert_eq!(
        c.materias_com_erro,
        vec![
            (2, "nome_de_materia_repetido".to_owned()),
            (3, "nome_de_materia_invalido".to_owned())
        ]
    );
    assert_eq!(r.conferir(2).materias_com_erro.len(), 0);
}

/// A grade da prévia, com o nome da matéria no lugar do id provisório (1 a n, nas marcadas).
fn grade_por_nome(r: &Rascunho) -> Vec<String> {
    let nomes: Vec<_> = r
        .materias
        .iter()
        .filter(|m| m.marcada)
        .map(|m| m.nome.clone())
        .collect();
    r.previa()
        .semana
        .iter()
        .map(|c| match &c.conteudo {
            Conteudo::Materia(id) => usize::try_from(id.0)
                .ok()
                .and_then(|n| nomes.get(n.checked_sub(1)?))
                .cloned()
                .unwrap_or_else(|| format!("sem nome para {}", id.0)), // falha a comparação
            outro => format!("{outro:?}"),
        })
        .collect()
}

#[test]
fn renomear_materia_do_enem_mantem_as_celulas() {
    let normal = grade_por_nome(&enem());
    let mut r = enem();
    assert_eq!(r.materias[4].nome, "Linguagens");
    r.materias[4].nome = "Português".into();
    let esperada: Vec<_> = normal
        .iter()
        .map(|n| {
            if n == "Linguagens" {
                "Português".to_owned()
            } else {
                n.clone()
            }
        })
        .collect();
    assert!(esperada.iter().any(|n| n == "Português"));
    assert_eq!(grade_por_nome(&r), esperada);
}

#[test]
fn apagar_materia_do_meio_nao_desloca_as_outras() {
    let normal = grade_por_nome(&enem());
    let mut r = enem();
    r.materias.remove(2); // Química
    let esperada: Vec<_> = normal
        .iter()
        .map(|n| {
            if n == "Química" {
                "Livre".to_owned()
            } else {
                n.clone()
            }
        })
        .collect();
    assert_eq!(grade_por_nome(&r), esperada);
}

/// O que a lista colada do assistente guarda (`linhas_da_lista`) já vem sem a contagem.
#[test]
fn comecar_com_a_lista_colada_usa_os_nomes_limpos() -> R {
    let pasta = Pasta::nova("colada")?;
    let mut banco = Banco::abrir(&pasta.banco())?;
    let mut r = enem();
    r.materias[0].assuntos =
        operacoes::linhas_da_lista("Semana 1 — Funções\n2) Logaritmos\n3 leis de Newton");
    banco.criar_plano(&r)?;
    let fila = banco.estado().filas.values().next().ok_or("sem fila")?;
    assert_eq!(
        fila.iter().map(|a| a.nome.as_str()).collect::<Vec<_>>(),
        ["Funções", "Logaritmos", "3 leis de Newton"]
    );
    Ok(())
}
