//! O que a tela Configuração lê (tarefa 3 do plano 5), na fixture `semana.json`, e a limpeza das
//! linhas coladas.

use std::error::Error;

use bosco_nucleo::banco::Erro;
use bosco_nucleo::configuracao::{LinhaDaFila, SituacaoNaFila, configuracao};
use bosco_nucleo::fila::{self, DadosDoAssunto, Lugar, MudancaNaFila};
use bosco_nucleo::modelo::{Agendada, AssuntoId, MateriaId, Plano, Tarefa, TipoAssunto};
use bosco_nucleo::operacoes::{self, linhas_da_lista};
use bosco_nucleo::semana::semana;
use jiff::civil::{Date, DateTime, date};

type R = Result<(), Box<dyn Error>>;

fn plano() -> Result<Plano, Box<dyn Error>> {
    Ok(serde_json::from_str(include_str!("fixtures/semana.json"))?)
}

/// Segunda 11/01/2027, 08:00.
fn agora() -> DateTime {
    date(2027, 1, 11).at(8, 0, 0, 0)
}

fn feita(assunto: u32, parte: u8, dia: Date) -> Tarefa {
    Tarefa {
        dia,
        bloco: 1,
        assunto: AssuntoId(assunto),
        parte,
    }
}

fn presa(assunto: u32, parte: u8, dia: Date) -> Agendada {
    Agendada {
        assunto: AssuntoId(assunto),
        parte,
        dia,
        bloco: 1,
        minutos: 150,
    }
}

fn linha(linhas: &[LinhaDaFila], assunto: u32) -> Result<&LinhaDaFila, Box<dyn Error>> {
    linhas
        .iter()
        .find(|l| l.assunto == AssuntoId(assunto))
        .ok_or_else(|| "assunto fora da fila".into())
}

#[test]
fn limpa_o_comeco() {
    for suja in [
        "Semana 1 — Termologia",
        "1. Termologia",
        "01) Termologia",
        "1 - Termologia",
        "Semana 12: 3. Termologia",
        "01)Termologia",
        "SEMANA 100 – Termologia",
        "  2 : Termologia ",
    ] {
        assert_eq!(linhas_da_lista(suja), ["Termologia"], "{suja}");
    }
    for fica in [
        "3 leis de Newton",
        "1914 - Primeira Guerra",
        "1.1 Razões",
        "2ª lei",
        "Semana de Arte Moderna",
        "1.",
        "1)",
        "Semana 2 - 5)",
        "Semana 1 —",
        "10:30 Aula",
        "Ótica",
        "Semaná 1 - Ótica",
    ] {
        assert_eq!(linhas_da_lista(fica), [fica], "{fica}");
    }
    // cada contagem sai uma vez só
    assert_eq!(linhas_da_lista("1. 2. Guerra"), ["2. Guerra"]);
}

#[test]
fn ordem_e_situacao() -> R {
    let mut p = plano()?;
    let quimica = p.filas.get_mut(&MateriaId(3)).ok_or("sem Química")?;
    quimica.get_mut(3).ok_or("fila curta")?.blocos = 3; // 3004
    p.feitas = [
        feita(3003, 1, date(2027, 1, 6)),
        feita(3004, 2, date(2027, 1, 7)),
        feita(3006, 1, date(2027, 1, 5)),
        feita(3007, 1, date(2027, 1, 6)),
    ]
    .map(Into::into)
    .to_vec();
    p.agendadas = vec![presa(3001, 1, date(2027, 1, 16))];

    let c = configuracao(&p, Some(MateriaId(3)), agora()).ok_or("sem tela")?;
    assert_eq!(
        (c.nome.as_str(), c.inicio, c.reta_final, c.limite),
        (
            "Semana",
            date(2027, 1, 4),
            Some(date(2027, 9, 1)),
            date(2027, 11, 7)
        )
    );
    assert_eq!(c.materia, MateriaId(3));
    let materias: Vec<_> = c
        .materias
        .iter()
        .map(|m| (m.id.0, m.nome.as_str(), m.icone.as_str(), m.cor.as_str()))
        .collect();
    assert_eq!(materias.len(), 5);
    assert_eq!(
        materias.get(2),
        Some(&(3, "Química", "flask", "materia/qui"))
    );

    // concluídos pelo dia da última parte (empate: a ordem da fila), depois os abertos
    let ordem: Vec<_> = c.linhas.iter().map(|l| l.assunto.0).take(7).collect();
    assert_eq!(ordem, [3006, 3003, 3007, 3001, 3002, 3004, 3005]);
    assert_eq!(c.linhas.len(), 30);
    for (assunto, situacao, minimo, solto) in [
        (
            3003,
            SituacaoNaFila::Concluido {
                dia: date(2027, 1, 6),
            },
            1,
            false,
        ),
        (
            3001,
            SituacaoNaFila::Marcado {
                dia: date(2027, 1, 16),
            },
            1,
            true,
        ),
        (3002, SituacaoNaFila::Proximo { faltam: 1 }, 1, true),
        (3004, SituacaoNaFila::EmParte { feitos: 1 }, 2, false),
        (3005, SituacaoNaFila::Espera, 1, true),
    ] {
        let l = linha(&c.linhas, assunto)?;
        assert_eq!(
            (l.situacao, l.minimo_de_blocos, l.solto),
            (situacao, minimo, solto),
            "{assunto}"
        );
    }

    // o próximo pode ter parte feita; o que falta todo preso mostra o dia mais próximo
    p.agendadas.push(presa(3002, 1, date(2027, 1, 23)));
    let c = configuracao(&p, Some(MateriaId(3)), agora()).ok_or("sem tela")?;
    assert_eq!(
        linha(&c.linhas, 3004)?.situacao,
        SituacaoNaFila::Proximo { faltam: 2 }
    );
    p.agendadas.push(presa(3004, 1, date(2027, 1, 30)));
    p.agendadas.push(presa(3004, 3, date(2027, 2, 6)));
    let c = configuracao(&p, Some(MateriaId(3)), agora()).ok_or("sem tela")?;
    assert_eq!(
        linha(&c.linhas, 3004)?.situacao,
        SituacaoNaFila::Marcado {
            dia: date(2027, 1, 30)
        }
    );
    Ok(())
}

/// Uma linha em destaque: a tarefa atual do Hoje, se é desta matéria; senão a próxima da fila.
#[test]
fn atual_ou_proximo() -> R {
    let mut p = plano()?;
    // segunda à tarde a tarefa atual é a primeira de Física
    let tarde = date(2027, 1, 11).at(15, 0, 0, 0);
    let destaques = |p: &Plano, materia, agora| -> Result<Vec<_>, Box<dyn Error>> {
        let c = configuracao(p, Some(MateriaId(materia)), agora).ok_or("sem tela")?;
        Ok(c.linhas
            .iter()
            .filter(|l| {
                matches!(
                    l.situacao,
                    SituacaoNaFila::Atual { .. } | SituacaoNaFila::Proximo { .. }
                )
            })
            .map(|l| (l.assunto.0, l.situacao))
            .collect())
    };
    let atual = SituacaoNaFila::Atual { faltam: 1 };
    let proximo = SituacaoNaFila::Proximo { faltam: 1 };
    assert_eq!(destaques(&p, 2, tarde)?, [(2001, atual)]);
    // outra matéria, ou fora da hora do bloco: só a próxima
    assert_eq!(destaques(&p, 3, tarde)?, [(3001, proximo)]);
    assert_eq!(destaques(&p, 2, agora())?, [(2001, proximo)]);
    // presa ao bloco em andamento e com outro assunto posto na frente, continua sendo a atual
    let bloco = bosco_nucleo::motor::hoje(&p, tarde)
        .blocos
        .iter()
        .flat_map(|b| &b.tarefas)
        .find(|t| t.assunto == AssuntoId(2001))
        .ok_or("sem a atual")?
        .bloco;
    p.agendadas = vec![Agendada {
        bloco,
        ..presa(2001, 1, date(2027, 1, 11))
    }];
    let fisica = p.filas.get_mut(&MateriaId(2)).ok_or("sem Física")?;
    fisica.swap(0, 1);
    assert_eq!(destaques(&p, 2, tarde)?, [(2001, atual)]);
    // concluída (e ainda presa ao bloco), a linha passa para a próxima da fila
    p.feitas = vec![
        Tarefa {
            bloco,
            ..feita(2001, 1, date(2027, 1, 11))
        }
        .into(),
    ];
    assert_eq!(destaques(&p, 2, tarde)?, [(2002, proximo)]);
    Ok(())
}

#[test]
fn materia_que_abre() -> R {
    let mut p = plano()?;
    let abre = |p: &Plano, m: Option<u32>, agora| {
        configuracao(p, m.map(MateriaId), agora).map(|c| c.materia.0)
    };
    // segunda à tarde a tarefa atual é de Física; no domingo não há tarefa
    let tarde = date(2027, 1, 11).at(15, 0, 0, 0);
    let domingo = date(2027, 1, 10).at(15, 0, 0, 0);
    assert_eq!(abre(&p, None, tarde), Some(2));
    assert_eq!(abre(&p, Some(99), tarde), Some(2));
    assert_eq!(abre(&p, Some(4), tarde), Some(4));
    assert_eq!(abre(&p, None, domingo), Some(1));
    // matéria sem fila: a lista vem vazia
    p.filas.remove(&MateriaId(4));
    let c = configuracao(&p, Some(MateriaId(4)), tarde).ok_or("sem tela")?;
    assert_eq!(c.linhas, []);
    assert_eq!(configuracao(&Plano::default(), None, tarde), None);
    Ok(())
}

#[test]
fn situacao_com_varias_partes() -> R {
    let mut p = plano()?;
    let quimica = p.filas.get_mut(&MateriaId(3)).ok_or("sem Química")?;
    for a in quimica.iter_mut().take(3) {
        a.blocos = 3;
    }
    p.feitas = [
        feita(3001, 2, date(2027, 1, 5)),
        feita(3001, 3, date(2027, 1, 6)),
        feita(3001, 1, date(2027, 1, 8)),
        feita(3002, 1, date(2027, 1, 7)),
    ]
    .map(Into::into)
    .to_vec();
    p.agendadas = vec![
        presa(3002, 2, date(2027, 1, 16)),
        presa(3003, 1, date(2027, 1, 23)),
        presa(3003, 2, date(2027, 1, 16)),
        presa(3003, 3, date(2027, 1, 30)),
    ];

    let c = configuracao(&p, Some(MateriaId(3)), agora()).ok_or("sem tela")?;
    // o que falta conta a parte presa do mesmo assunto
    assert_eq!(
        linha(&c.linhas, 3002)?.situacao,
        SituacaoNaFila::Proximo { faltam: 2 }
    );
    // o dia mais próximo, não o da parte de menor número
    assert_eq!(
        linha(&c.linhas, 3003)?.situacao,
        SituacaoNaFila::Marcado {
            dia: date(2027, 1, 16)
        }
    );
    // concluído no dia da última a ser feita, não no da parte de maior número
    assert_eq!(
        linha(&c.linhas, 3001)?.situacao,
        SituacaoNaFila::Concluido {
            dia: date(2027, 1, 8)
        }
    );
    Ok(())
}

/// Física apagada some do que oferece matérias, e o que já foi feito nela continua com nome e cor.
#[test]
fn materia_apagada_some_das_listas() -> R {
    let fisica = MateriaId(2);
    let mut p = plano()?;
    let tarde = date(2027, 1, 11).at(15, 0, 0, 0);
    p.feitas = vec![feita(2001, 1, date(2027, 1, 11)).into()];
    p.materias.get_mut(&fisica).ok_or("sem Física")?.apagada = Some(date(2027, 1, 11));

    // nem pedida, nem pela tarefa atual: a primeira ativa
    for pedida in [None, Some(fisica)] {
        let c = configuracao(&p, pedida, tarde).ok_or("sem tela")?;
        let ids: Vec<u32> = c.materias.iter().map(|m| m.id.0).collect();
        assert_eq!((c.materia.0, ids), (1, vec![1, 3, 4, 5]));
    }
    let s = semana(&p, date(2027, 1, 11), tarde);
    assert!(s.materias.iter().all(|m| m.id != fisica));
    let feitas: Vec<_> = s.dias.iter().flat_map(|d| &d.celulas).collect();
    let feitas = feitas.iter().flat_map(|c| &c.tarefas).filter(|t| t.feita);
    let cores: Vec<_> = feitas
        .map(|t| (t.materia.as_str(), t.materia_cor.as_str()))
        .collect();
    assert_eq!(cores, [("Física", "materia/fis")]);

    // não recebe assunto, por nome nem por número, mesmo com outra ativa de nome igual
    let recusa = |p: &Plano, m| fila::mudar(p, &m, tarde).err().map(|e| e.tipo());
    let criar = MudancaNaFila::Criar {
        dados: DadosDoAssunto {
            nome: "Óptica".into(),
            materia: fisica,
            tipo: TipoAssunto::Aula,
            blocos: 1,
        },
        lugar: Lugar::Fim,
    };
    let importar = MudancaNaFila::Importar {
        materia: fisica,
        texto: "Óptica".into(),
        blocos: 1,
        lugar: Lugar::Fim,
    };
    assert_eq!(recusa(&p, criar), Some("materia_inexistente"));
    assert!(matches!(
        operacoes::assuntos_da_materia(&p, "Física"),
        Err(Erro::MateriaNaoEncontrada(_))
    ));
    let mut nova = p.materias[&fisica].clone();
    nova.apagada = None;
    p.materias.insert(MateriaId(6), nova);
    assert_eq!(recusa(&p, importar), Some("materia_inexistente"));
    assert_eq!(operacoes::assuntos_da_materia(&p, "Física")?, []);
    Ok(())
}
