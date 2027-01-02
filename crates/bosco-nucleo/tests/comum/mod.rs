//! O que mais de um arquivo de teste usa: o plano da fixture `semana.json`, aplicar um lote
//! conferindo o desfazer, e um plano sorteado no meio do dia.

use std::error::Error;

use bosco_nucleo::banco::Erro;
use bosco_nucleo::modelo::{
    Agendada, AssuntoId, Ate, Conteudo, DiaEspecial, Linha, MateriaId, MudancaNaGrade, Plano,
    Tarefa, TipoDia,
};
use bosco_nucleo::motor;
use bosco_nucleo::operacoes::Operacao;
use jiff::ToSpan;
use jiff::civil::{Date, DateTime, date};
use proptest::prelude::*;

pub const QUI: MateriaId = MateriaId(3);
pub const SEG: Date = date(2027, 1, 4);

/// Com `por_materia` assuntos em cada fila e os dias até `resolvido` já respondidos.
pub fn plano(por_materia: usize, resolvido: Option<Date>) -> Result<Plano, Box<dyn Error>> {
    let mut p: Plano = serde_json::from_str(include_str!("../fixtures/semana.json"))?;
    for fila in p.filas.values_mut() {
        fila.truncate(por_materia);
    }
    p.dia_resolvido = resolvido;
    Ok(p)
}

/// O plano com o lote, montado como `Banco::aplicar_montando`; confere que desfazer volta ao
/// idêntico.
pub fn aplicar(p: &Plano, ops: &[Operacao]) -> Result<Plano, Erro> {
    let mut q = p.clone();
    let mut inversas = Vec::new();
    for op in ops {
        op.validar(&q)?;
        inversas.push(op.inversa(&q));
        op.aplicar(&mut q)?;
    }
    let mut volta = q.clone();
    for op in inversas.iter().rev() {
        op.aplicar(&mut volta)?;
    }
    assert_eq!(&volta, p, "desfazer");
    Ok(q)
}

#[allow(dead_code)] // `simulados.rs` não usa
pub fn materia_de(p: &Plano, id: AssuntoId) -> Option<MateriaId> {
    p.filas
        .values()
        .flatten()
        .find(|a| a.id == id)
        .map(|a| a.materia)
}

/// Um plano no meio do dia: filas curtas, matéria em mais de um bloco do dia, dias trocados,
/// tempo livre, feitas (no bloco, fora dele e adiantadas de outro dia), uma presa e um dia especial.
#[derive(Debug, Clone)]
pub struct Sorteio {
    dias: i32,
    hora: i8,
    minuto: i8,
    por_materia: usize,
    blocos: Vec<u8>,
    marcas: Vec<u8>,
    dobra: Vec<(i8, u8, u32)>,
    /// A matéria que ocupa dois ou três blocos de hoje, e que a mudança prefere.
    pub repetida: Option<(MateriaId, bool)>,
    troca: Option<(i8, i8, bool)>,
    livre: u16,
    adiantadas: Vec<(usize, u8)>,
    presa: Option<(usize, i32, u8)>,
    /// Folga (ou simulado) a tantos dias de hoje.
    especial: Option<(i32, bool)>,
    resolvido: bool,
}

pub fn sorteio() -> impl Strategy<Value = Sorteio> {
    (
        // quase sempre dentro ou depois de um bloco
        (
            0..12i32,
            prop_oneof![1 => 5..23i8, 4 => prop::sample::select(vec![7i8, 12, 15, 17, 19, 22])],
            0..60i8,
            3..12usize,
        ),
        prop::collection::vec(1..4u8, 60),
        prop::collection::vec(0..8u8, 40),
        (
            prop::collection::vec((0..6i8, 0..3u8, 1..4u32), 0..7),
            prop::option::weighted(0.8, ((1..4u32).prop_map(MateriaId), any::<bool>())),
        ),
        prop::option::of((0..6i8, 0..6i8, any::<bool>())),
        prop_oneof![3 => Just(0u16), 1 => 1..500u16],
        prop::collection::vec((0..12usize, 0..3u8), 0..3),
        // metade das presas é de hoje; as primeiras abertas são as de hoje
        prop::option::of((0..12usize, prop_oneof![Just(0i32), 0..7i32], 0..3u8)),
        (
            prop::option::weighted(0.3, (0..4i32, any::<bool>())),
            prop::bool::weighted(0.7),
        ),
    )
        .prop_map(
            |(
                (dias, hora, minuto, por_materia),
                blocos,
                marcas,
                (dobra, repetida),
                troca,
                livre,
                adiantadas,
                presa,
                (especial, resolvido),
            )| Sorteio {
                dias,
                hora,
                minuto,
                por_materia,
                blocos,
                marcas,
                dobra,
                repetida,
                troca,
                livre,
                adiantadas,
                presa,
                especial,
                resolvido,
            },
        )
}

impl Sorteio {
    /// As células que põem uma matéria em mais blocos.
    fn repeticoes(&self) -> Result<Vec<MudancaNaGrade>, Box<dyn Error>> {
        let mut celulas = self.dobra.clone();
        if let Some((materia, tres)) = self.repetida {
            let hoje = i8::try_from(self.dias % 7)?;
            celulas.extend((0..if tres { 3 } else { 2 }).map(|bloco| (hoje, bloco, materia.0)));
        }
        celulas
            .into_iter()
            .map(|(dia, bloco, materia)| {
                Ok(MudancaNaGrade::Celula {
                    desde: SEG.checked_add(dia.days())?,
                    ate: Ate::Sempre,
                    bloco: Linha(bloco),
                    conteudo: Conteudo::Materia(MateriaId(materia)),
                })
            })
            .collect()
    }

    pub fn montar(&self) -> Result<(Plano, DateTime), Box<dyn Error>> {
        let mut p = plano(self.por_materia, None)?;
        // três matérias bastam, e as mudanças caem mais vezes perto de hoje
        p.filas.retain(|m, _| *m <= QUI);
        for (a, blocos) in p.filas.values_mut().flatten().zip(&self.blocos) {
            a.blocos = *blocos;
        }
        p.tempo_livre_minutos_semana = self.livre;
        let hoje = SEG.checked_add(self.dias.days())?;
        p.mudancas = self.repeticoes()?;
        let mut k = 0;
        for d in 0..=self.dias {
            let dia = SEG.checked_add(d.days())?;
            // a troca, na semana de hoje, é feita na segunda dela
            if let Some((a, b, sempre)) = self.troca
                && a != b
                && d == self.dias - self.dias % 7
            {
                let (a, b) = (
                    dia.checked_add(a.min(b).days())?,
                    dia.checked_add(a.max(b).days())?,
                );
                p.mudancas.push(MudancaNaGrade::Troca {
                    desde: a,
                    ate: if sempre { Ate::Sempre } else { Ate::Dia(b) },
                    a: a.weekday(),
                    b: b.weekday(),
                });
            }
            for t in motor::encaixar(&p, dia).tarefas {
                if t.dia != dia || p.esta_feita(&t) {
                    continue;
                }
                let marca = self.marcas[k % self.marcas.len()];
                k += 1;
                // 0 a 2: aberta; 3 a 5: feita no bloco dela; 6 e 7: feita em outro bloco
                match marca {
                    0..=2 => {}
                    3..=5 => p.feitas.push(t.into()),
                    _ => p.feitas.push(
                        Tarefa {
                            bloco: (t.bloco + marca - 5) % 3,
                            ..t
                        }
                        .into(),
                    ),
                }
            }
            p.feitas.sort_unstable();
        }
        let abertas = |p: &Plano| -> Vec<Tarefa> {
            motor::encaixar(p, hoje)
                .tarefas
                .into_iter()
                .filter(|t| !p.esta_feita(t))
                .collect()
        };
        for (i, bloco) in &self.adiantadas {
            let abertas = abertas(&p);
            if let Some(t) = abertas.get(i % abertas.len().max(1)) {
                p.feitas.push(
                    Tarefa {
                        dia: hoje,
                        bloco: *bloco,
                        ..*t
                    }
                    .into(),
                );
                p.feitas.sort_unstable();
            }
        }
        if let Some((i, dia, bloco)) = self.presa {
            let abertas = abertas(&p);
            if let Some(t) = abertas.get(i % abertas.len().max(1)) {
                p.agendadas = vec![Agendada {
                    assunto: t.assunto,
                    parte: t.parte,
                    dia: hoje.checked_add(dia.days())?,
                    bloco,
                    minutos: 60,
                }];
            }
        }
        if let Some((dia, folga)) = self.especial {
            p.dias_especiais = vec![DiaEspecial {
                dia: hoje.checked_add(dia.days())?,
                tipo: if folga {
                    TipoDia::Folga
                } else {
                    TipoDia::Simulado
                },
            }];
        }
        if self.resolvido {
            p.dia_resolvido = Some(hoje.yesterday()?);
        }
        Ok((p, hoje.at(self.hora, self.minuto, 0, 0)))
    }
}
