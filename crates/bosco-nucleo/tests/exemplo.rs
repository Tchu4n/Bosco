//! O plano de exemplo da tela Hoje, semeado no banco vazio como um lote que dá para desfazer.

use std::error::Error;
use std::path::PathBuf;

use bosco_nucleo::banco::Banco;
use bosco_nucleo::modelo::Estado;
use bosco_nucleo::operacoes::Autor;
use jiff::civil::datetime;

type R = Result<(), Box<dyn Error>>;

fn pasta(nome: &str) -> Result<PathBuf, Box<dyn Error>> {
    let p = std::env::temp_dir().join(format!("bosco-exemplo-{}-{nome}", std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p)?;
    Ok(p)
}

#[test]
fn semear_duas_vezes_nao_duplica() -> R {
    let p = pasta("duas")?;
    let mut banco = Banco::abrir(&p.join("bosco.db"))?;
    assert_eq!(banco.semear_exemplo()?, Some(1));
    let depois = banco.estado().clone();
    assert_eq!(banco.semear_exemplo()?, None);
    // outra conexão (o app aberto de novo) também não semeia por cima
    assert_eq!(Banco::abrir(&p.join("bosco.db"))?.semear_exemplo()?, None);
    assert_eq!(banco.recarregar()?, &depois);
    assert_eq!(banco.historico()?, [1]);
    let nomes: Vec<_> = depois.materias.values().map(|m| m.nome.as_str()).collect();
    assert_eq!(nomes, ["Matemática", "Física", "Biologia"]);
    // Física existe, com fila vazia: o 1º assunto criado pela IA cai no bloco dela
    assert!(
        depois
            .filas
            .values()
            .flatten()
            .all(|a| depois.materias[&a.materia].nome != "Física")
    );
    let _ = std::fs::remove_dir_all(&p);
    Ok(())
}

#[test]
fn desfazer_a_semente_esvazia_o_banco() -> R {
    let p = pasta("desfazer")?;
    let mut banco = Banco::abrir(&p.join("bosco.db"))?;
    banco.semear_exemplo()?;
    assert_eq!(banco.desfazer()?, Some(1));
    assert_eq!(banco.estado(), &Estado::default());
    assert_eq!(
        Banco::abrir(&p.join("bosco.db"))?.estado(),
        &Estado::default()
    );
    let _ = std::fs::remove_dir_all(&p);
    Ok(())
}

#[test]
fn dia_do_exemplo_tem_matematica_e_biologia_sem_fisica() -> R {
    let p = pasta("dia")?;
    let mut banco = Banco::abrir(&p.join("bosco.db"))?;
    banco.semear_exemplo()?;
    let dia = banco.hoje(datetime(2027, 1, 11, 7, 0, 0, 0))?;
    let tarefas: Vec<_> = dia.blocos.iter().flat_map(|b| &b.tarefas).collect();
    let vistas: Vec<_> = tarefas
        .iter()
        .map(|t| (t.bloco, t.materia.as_str(), t.feita))
        .collect();
    assert_eq!(vistas, [(0, "Matemática", false), (2, "Biologia", false)]);
    assert_eq!(tarefas[0].nome, "Razão e proporção — aulas 1 a 4");
    let _ = std::fs::remove_dir_all(&p);
    Ok(())
}

#[test]
fn reabrir_depois_de_desfazer_tudo_nao_semeia_e_o_refazer_continua() -> R {
    let p = pasta("reabrir")?;
    let mut banco = Banco::abrir(&p.join("bosco.db"))?;
    banco.semear_exemplo()?;
    assert_eq!(banco.desfazer()?, Some(1));
    let mut reaberto = Banco::abrir(&p.join("bosco.db"))?;
    assert_eq!(reaberto.semear_exemplo()?, None);
    assert_eq!(reaberto.estado(), &Estado::default());
    assert_eq!(reaberto.refazer()?, Some(1));
    assert_eq!(reaberto.historico()?, [1]);
    let _ = std::fs::remove_dir_all(&p);
    Ok(())
}

#[test]
fn lote_novo_depois_de_desfazer_descarta_o_refazer() -> R {
    let p = pasta("descarta")?;
    let mut banco = Banco::abrir(&p.join("bosco.db"))?;
    banco.semear_exemplo()?;
    banco.criar_assuntos(
        Autor::Pessoa,
        "Física",
        vec!["Óptica".into()],
        1,
        jiff::civil::date(2027, 1, 11).at(7, 0, 0, 0),
    )?;
    assert_eq!(banco.desfazer()?, Some(2));
    banco.criar_assuntos(
        Autor::Pessoa,
        "Física",
        vec!["Ondas".into()],
        1,
        jiff::civil::date(2027, 1, 11).at(7, 0, 0, 0),
    )?;
    assert_eq!(banco.refazer()?, None);
    let _ = std::fs::remove_dir_all(&p);
    Ok(())
}
