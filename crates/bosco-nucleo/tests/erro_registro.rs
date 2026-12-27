//! O que o `Erro` entrega ao registro de erros: o tipo e um texto sem o conteúdo da pessoa.

use bosco_nucleo::banco::Erro;
use bosco_nucleo::horarios::HojeNaoDa;

#[test]
fn erros_com_nome_so_entregam_o_tipo() {
    for e in [
        Erro::AssuntoSemBlocos("Cinemática".into()),
        Erro::NomeDeMateriaInvalido("Cinemática".into()),
        Erro::NomeDeMateriaRepetido("Cinemática".into()),
        Erro::MateriaNaoEncontrada("Cinemática".into()),
        Erro::HojeNaoDa(HojeNaoDa::ComFeito("Cinemática".into())),
    ] {
        for texto in [e.detalhe(), e.detalhe_debug(), e.tipo().to_string()] {
            assert!(!texto.contains("Cinem"), "{e:?} vazou: {texto}");
        }
        assert_ne!(e.tipo(), "");
    }
    // os do nome e das datas do plano também
    for (e, tipo) in [
        (Erro::NomeDoPlanoInvalido, "nome_do_plano_invalido"),
        (Erro::PlanoJaComecou, "plano_ja_comecou"),
        (
            Erro::SemTempoAntesDaRetaFinal,
            "sem_tempo_antes_da_reta_final",
        ),
        (Erro::RetaFinalInvalida, "reta_final_invalida"),
    ] {
        assert_eq!((e.tipo(), e.detalhe().as_str()), (tipo, tipo));
    }
    assert_eq!(
        Erro::MateriaNaoEncontrada("x".into()).tipo(),
        "materia_nao_encontrada"
    );
    assert_eq!(Erro::LoteVazio.detalhe(), "lote sem operações");
}

#[test]
fn erro_do_sqlite_nao_leva_o_caminho_do_banco() {
    let pasta =
        std::env::temp_dir().join(format!("bosco-erro-pasta-secreta-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&pasta);
    // uma pasta no lugar do arquivo: o SQLite cita o caminho na mensagem
    let Err(e) = bosco_nucleo::banco::Banco::abrir(&pasta) else {
        panic!("abriu uma pasta como banco");
    };
    assert!(e.to_string().contains("secreta"), "premissa: {e}");
    for texto in [e.detalhe(), e.detalhe_debug()] {
        assert!(
            !texto.contains("secreta") && !texto.contains(&*std::env::temp_dir().to_string_lossy()),
            "{texto}"
        );
    }
    assert_eq!(e.detalhe(), "banco: CannotOpen");
    let _ = std::fs::remove_dir_all(pasta);
}

#[test]
fn erros_do_modelo_ampliado_tem_tipo_e_texto_proprios() {
    for (e, tipo) in [
        (Erro::NomeLongo, "nome_longo"),
        (Erro::BlocosSobrepostos, "blocos_sobrepostos"),
        (Erro::SemBloco, "sem_bloco"),
        (Erro::SemDia, "sem_dia"),
        (Erro::BlocoInvalido, "bloco_invalido"),
        (Erro::AniversarioInvalido, "aniversario_invalido"),
        (Erro::LimiteAntesDoInicio, "limite_antes_do_inicio"),
        (Erro::LimiteLongeDemais, "limite_longe_demais"),
        (Erro::RotinasInvalidas, "rotinas_invalidas"),
        (
            Erro::PlanoTerminou(jiff::civil::date(2027, 11, 7)),
            "plano_terminou",
        ),
    ] {
        assert_eq!(e.tipo(), tipo);
        assert_eq!(e.detalhe(), e.to_string());
        assert_eq!(e.detalhe_debug(), e.to_string());
    }
}
