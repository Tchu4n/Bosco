//! O Histórico (tarefa 4 do plano 5): o que foi cada lote e o desfazer de um só, sem perder os
//! outros.

#[allow(dead_code)] // só o plano da fixture serve aqui
mod comum;
#[allow(dead_code)] // cada suíte usa uma parte
#[path = "comum/simulados.rs"]
mod simulados;
#[allow(dead_code)] // o sorteio só dos blocos roda em `horarios`
#[path = "comum/horarios.rs"]
mod sorteado;

use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use bosco_nucleo::banco::{Banco, Erro};
use bosco_nucleo::datas::{self, MudancaNoPlano, Reta};
use bosco_nucleo::dia_livre::{self, DiaLivre, Escolha, EstadoDoBloco};
use bosco_nucleo::fila::{self, DadosDoAssunto, Lugar, MudancaNaFila};
use bosco_nucleo::historico::{Acao, Impedimento, LinhaDoHistorico};
use bosco_nucleo::horarios::{self, BlocoPedido, PedidoDeHorarios, ValeDesde};
use bosco_nucleo::lembretes::{self, DadosDoLembrete, EstadoDaLinha, Mostrado};
use bosco_nucleo::modelo::{
    Acerto, Agendada, Area, Assunto, AssuntoId, Ate, Bloco, Categoria, CategoriaDeSimulado,
    CategoriaDeSimuladoId, CategoriaId, Conteudo, Estado, Feita, Formato, Lembrete, LembreteFeito,
    LembreteId, Linha, MateriaId, MudancaNaGrade, Perfil, Plano, Repeticao, RespostaDaRevisao,
    RevisaoRespondida, Simulado, SimuladoId, Tarefa, TipoAssunto, TipoDeLembrete, TipoDia,
};
use bosco_nucleo::modelos::{self, Modelo};
use bosco_nucleo::motor;
use bosco_nucleo::ontem::{self, Destino};
use bosco_nucleo::operacoes::{self, Autor, Lote, Operacao};
use bosco_nucleo::rascunho::Rascunho;
use bosco_nucleo::rotina::{self, LugarNaGrade, MudancaNaRotina};
use bosco_nucleo::semana::{self, Alcance, MudancaNaSemana, Troca};
use jiff::civil::{Date, DateTime, Weekday, date as d, time};
use proptest::prelude::*;

use simulados::{com_areas, inteira, simulado};
use sorteado::{Conta, Historia, Sorte};

type R = Result<(), Box<dyn Error>>;

/// Banco numa pasta própria, apagada no `Drop`.
struct Teste {
    banco: Banco,
    pasta: PathBuf,
}

impl Drop for Teste {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.pasta);
    }
}

fn pasta() -> Result<PathBuf, Box<dyn Error>> {
    static N: AtomicU64 = AtomicU64::new(0);
    let n = N.fetch_add(1, Ordering::Relaxed);
    let pasta = std::env::temp_dir().join(format!("bosco-historico-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&pasta);
    std::fs::create_dir_all(&pasta)?;
    Ok(pasta)
}

const MAT: MateriaId = MateriaId(1);
/// Química: um bloco por semana, na terça à tarde.
const QUI: MateriaId = MateriaId(3);

/// `semana.json` só com os quatro primeiros assuntos de cada matéria (os de Matemática são 1001 a
/// 1004; os de Química, 3001 a 3004). O lote 1 é a importação.
fn novo() -> Result<Teste, Box<dyn Error>> {
    com_tempo_livre(0)
}

fn com_tempo_livre(minutos: u16) -> Result<Teste, Box<dyn Error>> {
    let mut plano: Plano = serde_json::from_str(include_str!("fixtures/semana.json"))?;
    plano.tempo_livre_minutos_semana = minutos;
    for fila in plano.filas.values_mut() {
        fila.truncate(4);
    }
    let pasta = pasta()?;
    let mut banco = Banco::abrir(&pasta.join("bosco.db"))?;
    banco.importar(Autor::Pessoa, plano)?;
    Ok(Teste { banco, pasta })
}

/// Segunda, 4 de janeiro de 2027, o primeiro dia do plano, antes do primeiro bloco.
fn segunda() -> DateTime {
    d(2027, 1, 4).at(5, 0, 0, 0)
}

const SABADO: Date = d(2027, 1, 9);

fn novo_assunto(id: u32, materia: MateriaId, nome: &str) -> Assunto {
    Assunto {
        id: AssuntoId(id),
        materia,
        nome: nome.into(),
        blocos: 1,
        adiamentos: 0,
        tipo: TipoAssunto::Aula,
    }
}

fn inserir(id: u32, materia: MateriaId, nome: &str, antes_de: Option<u32>) -> Operacao {
    Operacao::InserirAssunto {
        assunto: novo_assunto(id, materia, nome),
        antes_de: antes_de.map(AssuntoId),
    }
}

fn mover(id: u32, antes_de: Option<u32>) -> Operacao {
    Operacao::MoverAssunto {
        assunto: AssuntoId(id),
        antes_de: antes_de.map(AssuntoId),
    }
}

fn apagar(id: u32) -> Operacao {
    Operacao::RemoverAssunto(AssuntoId(id))
}

fn presa(id: u32, dia: Date, bloco: u8) -> Agendada {
    Agendada {
        assunto: AssuntoId(id),
        parte: 1,
        dia,
        bloco,
        minutos: 150,
    }
}

fn livre(dia: Date, conteudo: Conteudo) -> MudancaNaGrade {
    MudancaNaGrade::Celula {
        desde: dia,
        ate: Ate::Sempre,
        bloco: Linha(0),
        conteudo,
    }
}

fn dados(a: &Assunto) -> DadosDoAssunto {
    DadosDoAssunto {
        nome: a.nome.clone(),
        materia: a.materia,
        tipo: a.tipo,
        blocos: a.blocos,
    }
}

impl Teste {
    fn gravar(&mut self, ops: Vec<Operacao>) -> Result<u64, Erro> {
        self.banco.aplicar(Lote {
            id: 0,
            autor: Autor::Pessoa,
            operacoes: ops,
        })
    }

    /// Muda a fila como o app.
    fn na_fila(&mut self, m: &MudancaNaFila, agora: DateTime) -> Result<u64, Erro> {
        self.banco
            .aplicar_montando(Autor::Pessoa, |p| Ok(fila::mudar(p, m, agora)?.0))
    }

    fn tipo_do_dia(&mut self, dia: Date, tipo: TipoDia, agora: DateTime) -> Result<u64, Erro> {
        self.banco.aplicar_montando(Autor::Pessoa, |p| {
            semana::operacoes(p, &MudancaNaSemana::TipoDoDia { dia, tipo }, agora)
        })
    }

    /// Conclui a próxima aberta do dia de `agora`.
    fn concluir(&mut self, agora: DateTime) -> Result<(u64, Tarefa), Box<dyn Error>> {
        let t = aberta(self.banco.estado(), agora).ok_or("nada aberto hoje")?;
        let lote = self
            .banco
            .aplicar_montando(Autor::Pessoa, |p| Ok(operacoes::marcar_feita(p, t, agora)))?;
        Ok((lote, t))
    }

    fn linha(&mut self, lote: u64, agora: DateTime) -> Result<LinhaDoHistorico, Box<dyn Error>> {
        let h = self.banco.linhas_do_historico(5_000, agora)?;
        Ok(h.linhas
            .into_iter()
            .find(|l| u64::from(l.lote) == lote)
            .ok_or("sem a linha")?)
    }

    /// As ações das `quantas` linhas mais novas, da mais velha para a mais nova.
    fn acoes(&mut self, quantas: u32) -> Result<Vec<Acao>, Erro> {
        let h = self.banco.linhas_do_historico(quantas, segunda())?;
        Ok(h.linhas.into_iter().rev().map(|l| l.acao).collect())
    }

    /// A linha está impedida por `motivo`, e o desfazer dela recusa sem mudar nada.
    fn recusa(&mut self, lote: u64, agora: DateTime, motivo: Impedimento) -> R {
        assert_eq!(self.linha(lote, agora)?.impedimento, Some(motivo));
        let antes = self.banco.estado().clone();
        let lotes = self.banco.historico()?;
        match self.banco.desfazer_lote(lote, agora) {
            Err(Erro::NaoDesfaz(i)) => assert_eq!(i, motivo),
            outro => return Err(format!("esperava {motivo:?}, veio {outro:?}").into()),
        }
        assert_eq!(self.banco.recarregar()?, &antes);
        assert_eq!(self.banco.historico()?, lotes);
        Ok(())
    }

    /// Desfaz a linha, confere que o Ctrl+Z volta ao estado idêntico e a desfaz de novo.
    fn desfazer(&mut self, lote: u64, agora: DateTime) -> Result<u64, Box<dyn Error>> {
        assert_eq!(self.linha(lote, agora)?.impedimento, None);
        let antes = self.banco.estado().clone();
        let novo = self.banco.desfazer_lote(lote, agora)?;
        assert_ne!(novo, lote, "não é a mais nova");
        let depois = self.banco.estado().clone();
        self.banco.desfazer()?;
        assert_eq!(self.banco.estado(), &antes);
        self.banco.refazer()?;
        assert_eq!(self.banco.estado(), &depois);
        Ok(novo)
    }

    /// Troca a inversa gravada do lote, como uma versão antiga a teria escrito.
    fn inversa_antiga(&self, lote: u64, inversa: &Operacao) -> R {
        rusqlite::Connection::open(self.pasta.join("bosco.db"))?.execute(
            "UPDATE operacao SET inversa = ?1 WHERE lote = ?2",
            (serde_json::to_string(inversa)?, i64::try_from(lote)?),
        )?;
        Ok(())
    }

    fn fila(&self, m: MateriaId) -> Vec<u32> {
        let fila = self.banco.estado().filas.get(&m);
        fila.into_iter().flatten().map(|a| a.id.0).collect()
    }
}

/// A próxima aberta do dia de `agora`.
fn aberta(p: &Plano, agora: DateTime) -> Option<Tarefa> {
    motor::encaixar(p, agora.date())
        .tarefas
        .into_iter()
        .find(|t| t.dia == agora.date() && !p.esta_feita(t))
}

#[test]
fn tira_so_aquela() -> R {
    let mut t = novo()?;
    let antes = t.banco.estado().clone();
    let folga = t.tipo_do_dia(SABADO, TipoDia::Folga, segunda())?;
    let terca = segunda().tomorrow()?;
    t.concluir(segunda())?;
    t.concluir(segunda())?;
    t.concluir(terca)?;
    let com_folga = t.banco.estado().clone();

    let novo = t.desfazer(folga, terca)?;
    assert_eq!(t.banco.estado().feitas, com_folga.feitas);
    assert_eq!(t.banco.estado().feitas.len(), 3);
    assert_eq!(t.banco.estado().dias_especiais, antes.dias_especiais);
    assert_eq!(
        t.linha(novo, terca)?.acao,
        Acao::Desfez(Box::new(Acao::MudouDia {
            dia: SABADO,
            tipo: TipoDia::Folga,
            livre: false,
        }))
    );
    t.banco.desfazer()?;
    assert_eq!(t.banco.estado(), &com_folga);
    Ok(())
}

#[test]
fn a_mais_nova_e_o_desfazer() -> R {
    let mut t = novo()?;
    let antes = t.banco.estado().clone();
    let folga = t.tipo_do_dia(SABADO, TipoDia::Folga, segunda())?;
    let depois = t.banco.estado().clone();
    assert_eq!(t.banco.desfazer_lote(folga, segunda())?, folga);
    assert_eq!(t.banco.estado(), &antes);
    assert_eq!(t.banco.historico()?, vec![1]);
    // já desfeita pelo Ctrl+Z: não é mais uma linha, e não refaz nem desfaz outra
    let lotes = t.banco.desfazer_lote(folga, segunda());
    assert!(matches!(
        lotes,
        Err(Erro::NaoDesfaz(Impedimento::JaDesfeita))
    ));
    assert_eq!(t.banco.refazer()?, Some(folga));
    assert_eq!(t.banco.estado(), &depois);
    Ok(())
}

/// A tela mostra a folga; a IA a desfaz e cria um assunto. O clique antigo não apaga o assunto.
#[test]
fn numero_de_lote_nao_volta() -> R {
    let mut t = novo()?;
    let folga = t.tipo_do_dia(SABADO, TipoDia::Folga, segunda())?;
    let mut ia = Banco::abrir(&t.pasta.join("bosco.db"))?;
    ia.desfazer()?;
    let da_ia = ia.criar_assuntos(Autor::IaMcp, "Química", vec!["da IA".into()], 1, segunda())?;
    assert_ne!(da_ia, folga);
    assert!(matches!(
        t.banco.desfazer_lote(folga, segunda()),
        Err(Erro::NaoDesfaz(Impedimento::JaDesfeita))
    ));
    assert_eq!(t.banco.recarregar()?, ia.estado());
    assert_eq!(t.fila(QUI).len(), 5);
    Ok(())
}

/// A IA cria assuntos enquanto a pessoa desfaz linhas: nenhuma criação se perde.
#[test]
fn desfazer_com_a_ia_gravando() -> R {
    const CRIACOES: usize = 150;
    let mut t = novo()?;
    let caminho = t.pasta.join("bosco.db");
    let ia = std::thread::spawn(move || -> Result<(), Erro> {
        let mut ia = Banco::abrir(&caminho)?;
        for n in 0..CRIACOES {
            let nome = vec![format!("ia {n}")];
            ia.criar_assuntos(Autor::IaMcp, "Química", nome, 1, segunda())?;
        }
        Ok(())
    });
    while !ia.is_finished() {
        let folga = t.tipo_do_dia(SABADO, TipoDia::Folga, segunda())?;
        // às vezes ainda é a mais nova, às vezes a IA já gravou depois
        std::thread::sleep(std::time::Duration::from_millis(2));
        t.banco.desfazer_lote(folga, segunda())?;
        assert_eq!(t.banco.estado().dias_especiais, []);
    }
    ia.join().map_err(|_| "a IA parou no meio")??;
    let criados: std::collections::BTreeSet<_> = t.banco.recarregar()?.filas[&QUI]
        .iter()
        .filter(|a| a.nome.starts_with("ia "))
        .map(|a| (a.id, a.nome.clone()))
        .collect();
    assert_eq!(criados.len(), CRIACOES);
    Ok(())
}

#[test]
fn numero_reusado() -> R {
    let mut t = novo()?;
    let criar = t.gravar(vec![inserir(9000, QUI, "X", None)])?;
    let mudou = t.gravar(vec![mover(9000, Some(3001))])?;
    let apagou = t.gravar(vec![apagar(9000)])?;
    // no meio da fila: voltar o mover de X mexeria em Y
    t.gravar(vec![inserir(9000, QUI, "Y", Some(3002))])?;

    t.recusa(criar, segunda(), Impedimento::AssuntoMudou)?;
    t.recusa(mudou, segunda(), Impedimento::AssuntoMudou)?;
    t.desfazer(apagou, segunda())?;
    let fila = t.banco.estado().filas[&QUI].clone();
    assert_eq!(fila[0].nome, "X", "antes do vizinho de antes");
    assert_ne!(fila[0].id, AssuntoId(9000));
    assert_eq!((fila[2].id, fila[2].nome.as_str()), (AssuntoId(9000), "Y"));
    // o número novo de X não abre as linhas antigas dele
    t.recusa(criar, segunda(), Impedimento::AssuntoMudou)?;
    t.recusa(apagou, segunda(), Impedimento::JaDesfeita)
}

/// A conclusão de um assunto que saiu não desmarca a do outro que ficou com o número dele.
#[test]
fn numero_reusado_na_tarefa() -> R {
    let mut t = novo()?;
    let feita = Tarefa {
        dia: segunda().date(),
        bloco: 0,
        assunto: AssuntoId(9000),
        parte: 1,
    };
    t.gravar(vec![inserir(9000, MAT, "X", None)])?;
    let concluiu = t.gravar(vec![Operacao::MarcarFeita(feita.into())])?;
    let desmarcou = t.gravar(vec![Operacao::DesmarcarFeita(feita.into())])?;
    let prendeu = t.gravar(vec![Operacao::Agendar(presa(9000, SABADO, 0))])?;
    t.gravar(vec![
        Operacao::Desagendar(presa(9000, SABADO, 0)),
        apagar(9000),
    ])?;
    t.recusa(desmarcou, segunda(), Impedimento::TarefaMudou)?;
    t.gravar(vec![inserir(9000, MAT, "Y", None)])?;
    t.recusa(desmarcou, segunda(), Impedimento::TarefaMudou)?;
    t.gravar(vec![Operacao::MarcarFeita(feita.into())])?;
    t.gravar(vec![mover(3001, None)])?;
    t.recusa(concluiu, segunda(), Impedimento::TarefaMudou)?;
    t.recusa(prendeu, segunda(), Impedimento::TarefaMudou)?;
    let nome = |a: Acao| match a {
        Acao::Concluiu { nome } | Acao::PrendeuTarefa { nome, .. } => nome,
        _ => String::new(),
    };
    assert_eq!(nome(t.linha(concluiu, segunda())?.acao), "X");
    assert_eq!(nome(t.linha(prendeu, segunda())?.acao), "X");
    Ok(())
}

#[test]
fn vizinho_saiu() -> R {
    let mut t = novo()?;
    let b = t.gravar(vec![apagar(3002)])?;
    t.gravar(vec![apagar(3003)])?;
    t.desfazer(b, segunda())?;
    assert_eq!(t.fila(QUI), [3001, 3004, 3002]);
    Ok(())
}

/// O número do vizinho já é de outro assunto: não vale como vizinho.
#[test]
fn vizinho_com_numero_reusado() -> R {
    let mut t = novo()?;
    t.gravar(vec![inserir(9000, QUI, "vizinho", None)])?;
    let b = t.gravar(vec![apagar(3004)])?;
    t.gravar(vec![apagar(9000)])?;
    t.gravar(vec![inserir(9000, QUI, "outro", Some(3001))])?;
    t.desfazer(b, segunda())?;
    assert_eq!(t.fila(QUI), [9000, 3001, 3002, 3003, 3004]);
    Ok(())
}

/// O vizinho de antes saiu do lugar: desfazer "Reordenou a fila" recusa, em vez de mandar o
/// assunto para o fim.
#[test]
fn reordenar_com_o_vizinho_fora_do_lugar() -> R {
    let agora = segunda();
    let mover_o_primeiro = |t: &mut Teste| {
        let m = MudancaNaFila::Mover {
            assunto: AssuntoId(3001),
            lugar: Lugar::DepoisDe(AssuntoId(3003)),
        };
        t.na_fila(&m, agora)
    };
    // o vizinho gravado é o 3002
    let saiu: [&[Operacao]; 4] = [
        &[apagar(3002)],
        &[apagar(3002), inserir(3002, MAT, "Química 2", None)],
        &[mover(3002, None)],
        &[mover(3002, Some(3004))],
    ];
    for ops in saiu {
        let mut t = novo()?;
        let moveu = mover_o_primeiro(&mut t)?;
        t.gravar(ops.to_vec())?;
        t.recusa(moveu, agora, Impedimento::FilaMudou)?;
    }
    // o número dele já é de outro
    let mut t = novo()?;
    let moveu = mover_o_primeiro(&mut t)?;
    t.gravar(vec![apagar(3002)])?;
    t.gravar(vec![inserir(3002, QUI, "outro", None)])?;
    t.recusa(moveu, agora, Impedimento::FilaMudou)?;

    // renomeado, com mais blocos e concluído, ele continua no lugar; os outros podem andar
    let mut t = novo()?;
    let moveu = mover_o_primeiro(&mut t)?;
    t.gravar(vec![Operacao::DefinirAssunto(Assunto {
        blocos: 2,
        ..novo_assunto(3002, QUI, "outro nome")
    })])?;
    t.gravar(vec![Operacao::MarcarFeita(
        Tarefa {
            dia: agora.date(),
            bloco: 0,
            assunto: AssuntoId(3002),
            parte: 1,
        }
        .into(),
    )])?;
    t.gravar(vec![mover(3004, Some(3002))])?;
    t.desfazer(moveu, agora)?;
    assert_eq!(t.fila(QUI), [3004, 3001, 3002, 3003]);

    // estava no fim: volta para o fim
    let mut t = novo()?;
    let moveu = t.gravar(vec![mover(3004, Some(3001))])?;
    t.gravar(vec![inserir(9000, QUI, "novo", None)])?;
    t.desfazer(moveu, agora)?;
    assert_eq!(t.fila(QUI), [3001, 3002, 3003, 9000, 3004]);
    Ok(())
}

/// O mesmo ao desfazer "Mudou para outra matéria": a fila de antes não tem mais o lugar dele.
#[test]
fn troca_de_materia_com_o_vizinho_fora_do_lugar() -> R {
    let agora = segunda();
    let trocar = |t: &mut Teste| {
        let mut novos = dados(&t.banco.estado().filas[&QUI][0]);
        novos.materia = MAT;
        let m = MudancaNaFila::Editar {
            assunto: AssuntoId(3001),
            dados: novos,
            lugar: None,
        };
        t.na_fila(&m, agora)
    };
    // o vizinho gravado é o 3002
    let saiu: [&[Operacao]; 4] = [
        &[apagar(3002)],
        &[apagar(3002), inserir(3002, MAT, "Química 2", None)],
        &[mover(3002, None)],
        &[apagar(3002), inserir(3002, QUI, "outro", None)],
    ];
    for ops in saiu {
        let mut t = novo()?;
        let trocou = trocar(&mut t)?;
        for op in ops {
            t.gravar(vec![op.clone()])?;
        }
        t.recusa(trocou, agora, Impedimento::FilaMudou)?;
    }
    // no lugar, volta antes dele, mesmo com a fila crescida
    let mut t = novo()?;
    let trocou = trocar(&mut t)?;
    t.gravar(vec![inserir(9000, QUI, "novo", Some(3002))])?;
    t.desfazer(trocou, agora)?;
    assert_eq!(t.fila(QUI), [9000, 3001, 3002, 3003, 3004]);
    Ok(())
}

/// Movido de novo depois: só a linha mais nova dele pode voltar.
#[test]
fn movido_duas_vezes() -> R {
    let mut t = novo()?;
    let primeiro = t.gravar(vec![mover(3004, Some(3001))])?;
    let segundo = t.gravar(vec![mover(3004, Some(3003))])?;
    t.gravar(vec![mover(1001, None)])?;
    t.recusa(primeiro, segunda(), Impedimento::AssuntoMudou)?;
    t.desfazer(segundo, segunda())?;
    assert_eq!(t.fila(QUI), [3004, 3001, 3002, 3003]);
    Ok(())
}

/// Dois vizinhos apagados no mesmo lote, e o segundo volta com número novo: o primeiro volta antes
/// dele.
#[test]
fn vizinho_volta_com_numero_novo() -> R {
    let mut t = novo()?;
    t.gravar(vec![
        inserir(9000, QUI, "A", Some(3001)),
        inserir(9001, QUI, "B", Some(3001)),
    ])?;
    let apagou = t.gravar(vec![apagar(9000), apagar(9001)])?;
    t.gravar(vec![inserir(9001, QUI, "outro", None)])?;
    t.desfazer(apagou, segunda())?;
    let nomes: Vec<&str> = t.banco.estado().filas[&QUI]
        .iter()
        .map(|a| a.nome.as_str())
        .collect();
    assert_eq!(nomes[..2], ["A", "B"]);
    assert_eq!(nomes.last(), Some(&"outro"));
    assert_eq!(nomes.len(), 7);
    Ok(())
}

#[test]
fn parte_feita() -> R {
    let mut t = novo()?;
    let importou = t.gravar(
        (1..=5)
            .map(|n| inserir(9000 + n, QUI, "novo", None))
            .collect(),
    )?;
    for n in 1..=3 {
        t.gravar(vec![Operacao::MarcarFeita(
            Tarefa {
                dia: segunda().date(),
                bloco: 0,
                assunto: AssuntoId(9000 + n),
                parte: 1,
            }
            .into(),
        )])?;
    }
    t.recusa(
        importou,
        segunda(),
        Impedimento::ParteFeita { quantos: 3, de: 5 },
    )
}

/// Voltar aos blocos de antes solta a presa da parte que deixa de existir.
#[test]
fn edicao_desfeita_solta_a_parte() -> R {
    let mut t = novo()?;
    let mut a = t.banco.estado().filas[&QUI][0].clone();
    a.blocos = 2;
    let editou = t.gravar(vec![Operacao::DefinirAssunto(a)])?;
    t.gravar(vec![Operacao::Agendar(Agendada {
        parte: 2,
        ..presa(3001, SABADO, 1)
    })])?;
    t.desfazer(editou, segunda())?;
    assert_eq!(t.banco.estado().agendadas, []);
    assert_eq!(t.banco.estado().filas[&QUI][0].blocos, 1);
    t.banco.desfazer()?;
    t.gravar(vec![Operacao::MarcarFeita(
        Tarefa {
            dia: segunda().date(),
            bloco: 0,
            assunto: AssuntoId(3001),
            parte: 2,
        }
        .into(),
    )])?;
    t.recusa(
        editou,
        segunda(),
        Impedimento::ParteFeita { quantos: 1, de: 1 },
    )
}

#[test]
fn desfaz_e_volta() -> R {
    let mut t = novo()?;
    let folga = t.tipo_do_dia(SABADO, TipoDia::Folga, segunda())?;
    let normal = t.tipo_do_dia(SABADO, TipoDia::Normal, segunda())?;
    t.concluir(segunda())?;
    t.recusa(folga, segunda(), Impedimento::DiaMudou)?;
    let desfez = t.desfazer(normal, segunda())?;
    assert_eq!(t.linha(folga, segunda())?.impedimento, None);
    t.recusa(normal, segunda(), Impedimento::JaDesfeita)?;
    // o desfazer também se desfaz, e aí é a normal que volta a poder
    t.gravar(vec![mover(3001, None)])?;
    let refez = t.desfazer(desfez, segunda())?;
    assert_eq!(t.banco.estado().dias_especiais, []);
    assert_eq!(t.linha(normal, segunda())?.impedimento, None);
    t.recusa(folga, segunda(), Impedimento::DiaMudou)?;
    t.recusa(desfez, segunda(), Impedimento::JaDesfeita)?;
    assert_eq!(
        t.linha(refez, segunda())?.acao,
        Acao::Desfez(Box::new(Acao::Desfez(Box::new(Acao::MudouDia {
            dia: SABADO,
            tipo: TipoDia::Normal,
            livre: false,
        }))))
    );
    Ok(())
}

#[test]
fn presa_no_passado() -> R {
    let mut t = novo()?;
    let segunda_feira = segunda().date();
    let terca = segunda().tomorrow()?;
    t.gravar(vec![Operacao::Agendar(presa(3001, segunda_feira, 1))])?;
    // o "Ficou de ontem" a solta de segunda e a prende no sábado
    let respondeu = t.banco.aplicar_montando(Autor::Pessoa, |p| {
        let abertas = ontem::ficou_de_ontem(p, terca).map(|f| f.tarefas);
        let escolhas: Vec<_> = abertas
            .into_iter()
            .flatten()
            .map(|a| {
                let destino = if a.tarefa.assunto == AssuntoId(3001) {
                    Destino::Dia {
                        dia: SABADO,
                        bloco: 0,
                    }
                } else {
                    Destino::FilaAnda
                };
                (a.tarefa, destino)
            })
            .collect();
        ontem::resolver(p, &escolhas, terca)
    })?;
    assert_eq!(t.banco.estado().agendadas.len(), 1);
    t.concluir(terca)?;
    t.desfazer(respondeu, terca)?;
    let p = t.banco.estado();
    assert_eq!(p.agendadas, [], "nem no sábado, nem na segunda");
    assert_eq!(p.dia_resolvido, Some(segunda_feira));
    let volta = motor::encaixar(p, terca.date());
    assert!(volta.tarefas.iter().any(|x| x.assunto == AssuntoId(3001)));
    Ok(())
}

#[test]
fn mudanca_vencida() -> R {
    let mut t = novo()?;
    let folga = t.tipo_do_dia(SABADO, TipoDia::Folga, segunda())?;
    let so_nesta = t.gravar(vec![Operacao::MudarGrade(MudancaNaGrade::Celula {
        desde: SABADO,
        ate: Ate::Dia(SABADO),
        bloco: Linha(0),
        conteudo: Conteudo::Livre,
    })])?;
    let sempre = t.gravar(vec![Operacao::MudarGrade(livre(SABADO, Conteudo::Revisao))])?;
    let prendeu = t.gravar(vec![Operacao::Agendar(presa(3001, SABADO, 1))])?;
    t.gravar(vec![mover(3002, None)])?;
    let domingo = d(2027, 1, 10).at(12, 0, 0, 0);
    t.recusa(folga, domingo, Impedimento::JaPassou)?;
    t.recusa(so_nesta, domingo, Impedimento::JaPassou)?;
    t.recusa(prendeu, domingo, Impedimento::JaPassou)?;
    assert_eq!(t.linha(sempre, domingo)?.impedimento, None);
    Ok(())
}

#[test]
fn criou_o_plano() -> R {
    let mut t = novo()?;
    assert_eq!(t.linha(1, segunda())?.acao, Acao::CriouPlano);
    assert_eq!(t.linha(1, segunda())?.impedimento, None);
    let folga = t.tipo_do_dia(SABADO, TipoDia::Folga, segunda())?;
    t.recusa(1, segunda(), Impedimento::CriouOPlano)?;
    t.banco.desfazer_lote(folga, segunda())?;
    t.banco.desfazer_lote(1, segunda())?;
    assert_eq!(t.banco.estado(), &Estado::default());
    Ok(())
}

/// Uma conclusão de um dia que passou, presa a ele: desfeita, a tarefa volta para a fila.
#[test]
fn conclusao_antiga_volta_para_a_fila() -> R {
    let mut t = novo()?;
    let hoje = segunda().date();
    t.gravar(vec![Operacao::Agendar(presa(1001, hoje, 0))])?;
    let (concluiu, feita) = t.concluir(segunda())?;
    assert_eq!(feita.assunto, AssuntoId(1001));
    t.concluir(segunda())?;
    assert_eq!(t.banco.estado().dias_completos, [hoje]);
    let quarta = d(2027, 1, 6).at(5, 0, 0, 0);
    t.gravar(vec![Operacao::DefinirDiaResolvido(Some(d(2027, 1, 5)))])?;

    t.desfazer(concluiu, quarta)?;
    let p = t.banco.estado();
    assert_eq!(p.feitas.len(), 1, "a outra fica");
    assert_eq!(p.agendadas, []);
    assert_eq!(p.dias_completos, [], "o dourado sai junto");
    assert_eq!(
        aberta(p, quarta).map(|x| x.assunto),
        Some(AssuntoId(1001)),
        "oferecida de novo"
    );
    Ok(())
}

#[test]
fn desmarcada_volta_a_feita() -> R {
    let mut t = novo()?;
    let agora = segunda();
    let (_, x) = t.concluir(agora)?;
    let (_, y) = t.concluir(agora)?;
    assert_eq!(t.banco.estado().dias_completos, [agora.date()]);
    let feitas = t.banco.estado().feitas.clone();
    assert!(feitas.iter().all(|f| f.minutos > 0));
    let desmarcar = |t: &mut Teste, qual| {
        t.banco.aplicar_montando(Autor::Pessoa, |p| {
            Ok(operacoes::desmarcar_feita(p, qual, agora))
        })
    };
    let desmarcou = desmarcar(&mut t, x)?;
    t.gravar(vec![mover(3001, None)])?;
    t.desfazer(desmarcou, agora)?;
    assert_eq!(t.banco.estado().dias_completos, [agora.date()]);
    // com os minutos que tinha
    assert_eq!(t.banco.estado().feitas, feitas);
    // com outra do dia reaberta depois, o dourado não volta
    t.banco.desfazer()?;
    desmarcar(&mut t, y)?;
    t.desfazer(desmarcou, agora)?;
    assert_eq!(t.banco.estado().dias_completos, []);
    // marcada de novo depois, à parte
    t.banco.desfazer()?;
    t.concluir(agora)?;
    t.recusa(desmarcou, agora, Impedimento::TarefaMudou)
}

/// Com a fila mudada depois da desmarcação, outra tarefa entrou no dia: ele não volta a dourado.
#[test]
fn desmarcada_volta_sem_dourado_com_outra_aberta() -> R {
    let mut t = novo()?;
    let agora = segunda();
    let tudo_feito = |t: &Teste| motor::hoje(t.banco.estado(), agora).tudo_feito();
    let mut feita = None;
    while let Some(aberta) = aberta(t.banco.estado(), agora) {
        t.concluir(agora)?;
        feita = Some(aberta);
    }
    let feita = feita.ok_or("nada aberto hoje")?;
    assert_eq!(t.banco.estado().dias_completos, [agora.date()]);
    let desmarcou = t.banco.aplicar_montando(Autor::Pessoa, |p| {
        Ok(operacoes::desmarcar_feita(p, feita, agora))
    })?;
    let m = MudancaNaFila::Mover {
        assunto: feita.assunto,
        lugar: Lugar::Fim,
    };
    t.na_fila(&m, agora)?;
    t.desfazer(desmarcou, agora)?;
    assert!(t.banco.estado().esta_feita(&feita));
    assert!(!tudo_feito(&t));
    assert_eq!(t.banco.estado().dias_completos, []);
    Ok(())
}

/// O dia que passou foi completo: o dourado volta com a remarcação, mesmo com a fila mudada depois.
#[test]
fn dourado_de_ontem_volta_com_a_fila_mudada() -> R {
    let ontem = segunda().date();
    let terca = segunda().tomorrow()?;
    for caso in 0..3 {
        let mut t = novo()?;
        let mut ultima = None;
        while aberta(t.banco.estado(), segunda()).is_some() {
            ultima = Some(t.concluir(segunda())?.1);
        }
        assert_eq!(t.banco.estado().dias_completos, [ontem]);
        let x = ultima.ok_or("nada aberto na segunda")?;
        let desmarcou = t.banco.aplicar_montando(Autor::Pessoa, |p| {
            Ok(operacoes::desmarcar_feita(p, x, segunda()))
        })?;
        t.banco
            .aplicar_montando(Autor::Pessoa, |p| ontem::resolver(p, &[], terca))?;
        let filas = &t.banco.estado().filas;
        let (materia, fila) = filas
            .iter()
            .find(|(_, fila)| fila.iter().any(|a| a.id == x.assunto))
            .ok_or("sem o assunto")?;
        let m = match caso {
            0 => MudancaNaFila::Criar {
                dados: dados(&novo_assunto(0, *materia, "novo")),
                lugar: Lugar::Comeco,
            },
            1 => MudancaNaFila::Mover {
                assunto: fila.last().ok_or("fila vazia")?.id,
                lugar: Lugar::Comeco,
            },
            _ => MudancaNaFila::Mover {
                assunto: x.assunto,
                lugar: Lugar::Fim,
            },
        };
        t.na_fila(&m, terca)?;
        t.desfazer(desmarcou, terca)?;
        assert!(t.banco.estado().esta_feita(&x));
        assert_eq!(t.banco.estado().dias_completos, [ontem], "caso {caso}");
    }
    Ok(())
}

/// Com a mesma mudança gravada duas vezes, sai a da linha, e não a última igual.
#[test]
fn mudanca_repetida_na_grade() -> R {
    let m = livre(SABADO, Conteudo::Livre);
    let x = livre(SABADO, Conteudo::Revisao);
    let y = livre(d(2027, 1, 8), Conteudo::Revisao);
    let mut t = novo()?;
    let primeira = t.gravar(vec![Operacao::MudarGrade(m.clone())])?;
    t.gravar(vec![Operacao::MudarGrade(x.clone())])?;
    let segunda_igual = t.gravar(vec![Operacao::MudarGrade(m.clone())])?;
    t.gravar(vec![Operacao::MudarGrade(y.clone())])?;

    let desfez = t.desfazer(primeira, segunda())?;
    assert_eq!(t.banco.estado().mudancas, [x.clone(), m.clone(), y.clone()]);
    // e o desfazer do desfazer a põe de volta antes, sem trocar as duas
    t.gravar(vec![mover(3001, None)])?;
    t.desfazer(desfez, segunda())?;
    assert_eq!(
        t.banco.estado().mudancas,
        [m.clone(), x.clone(), m.clone(), y.clone()]
    );
    t.gravar(vec![mover(3001, Some(3002))])?;
    t.desfazer(segunda_igual, segunda())?;
    assert_eq!(t.banco.estado().mudancas, [m, x, y]);
    Ok(())
}

/// Lotes da versão 5, que não gravavam o lugar: o apagado volta no fim, mesmo com a fila
/// reordenada, e a mudança na grade também.
#[test]
fn lotes_da_versao_5() -> R {
    let mut t = novo()?;
    let m = livre(SABADO, Conteudo::Livre);
    let x = livre(SABADO, Conteudo::Revisao);
    t.gravar(vec![
        Operacao::MudarGrade(m.clone()),
        Operacao::MudarGrade(x.clone()),
    ])?;
    let apagou = t.gravar(vec![apagar(3002)])?;
    let tirou = t.gravar(vec![Operacao::DesfazerMudancaNaGrade(m.clone())])?;
    t.gravar(vec![mover(3004, Some(3001))])?;
    t.inversa_antiga(
        apagou,
        &Operacao::CriarAssunto(novo_assunto(3002, QUI, "Química 2")),
    )?;
    t.inversa_antiga(tirou, &Operacao::MudarGrade(m.clone()))?;
    t.desfazer(apagou, segunda())?;
    assert_eq!(t.fila(QUI), [3004, 3001, 3003, 3002]);
    t.desfazer(tirou, segunda())?;
    assert_eq!(t.banco.estado().mudancas, [x, m]);
    Ok(())
}

/// O que as regras de hoje não aceitam mais é recusado com motivo, sem falha no meio.
#[test]
fn assunto_antigo_invalido() -> R {
    let mut t = novo()?;
    let apagou = t.gravar(vec![apagar(3002)])?;
    t.gravar(vec![mover(3004, Some(3001))])?;
    let antiga = Operacao::CriarAssunto(Assunto {
        blocos: 0,
        ..novo_assunto(3002, QUI, "Química 2")
    });
    t.inversa_antiga(apagou, &antiga)?;
    t.recusa(apagou, segunda(), Impedimento::AssuntoMudou)
}

/// A troca de matéria volta para a fila de antes, e a presa que ela soltou volta a ser presa.
#[test]
fn troca_de_materia() -> R {
    let mut t = novo()?;
    let antes = t.gravar(vec![Operacao::Agendar(presa(3002, SABADO, 1))])?;
    let trocou = t.gravar(vec![
        Operacao::Desagendar(presa(3002, SABADO, 1)),
        apagar(3002),
        inserir(3002, MAT, "Química 2", None),
    ])?;
    t.concluir(segunda())?;
    assert_eq!(
        t.linha(trocou, segunda())?.acao,
        Acao::MudouDeMateria {
            nome: "Química 2".into(),
            materia: "Matemática".into()
        }
    );
    t.recusa(antes, segunda(), Impedimento::TarefaMudou)?;
    t.desfazer(trocou, segunda())?;
    assert_eq!(t.fila(QUI), [3001, 3002, 3003, 3004]);
    assert_eq!(t.fila(MAT), [1001, 1002, 1003, 1004]);
    assert_eq!(t.banco.estado().agendadas, [presa(3002, SABADO, 1)]);
    Ok(())
}

/// Apagar solta a presa; a que voltaria a um dia que virou folga fica na fila.
#[test]
fn apagado_volta_com_a_presa() -> R {
    let mut t = novo()?;
    t.gravar(vec![Operacao::Agendar(presa(3002, SABADO, 1))])?;
    let apagou = t.gravar(vec![
        Operacao::Desagendar(presa(3002, SABADO, 1)),
        apagar(3002),
    ])?;
    t.gravar(vec![inserir(3002, QUI, "outro", None)])?;
    t.desfazer(apagou, segunda())?;
    let id = t.banco.estado().filas[&QUI][1].id;
    assert_ne!(id, AssuntoId(3002));
    assert_eq!(t.banco.estado().agendadas, [presa(id.0, SABADO, 1)]);

    t.banco.desfazer()?;
    t.tipo_do_dia(SABADO, TipoDia::Folga, segunda())?;
    t.desfazer(apagou, segunda())?;
    assert_eq!(t.banco.estado().agendadas, []);
    Ok(())
}

/// Desfazer o "prender no bloco" solta a tarefa; feita ou presa em outro lugar depois, não dá.
#[test]
fn prendeu_tarefa() -> R {
    let mut t = novo()?;
    let prendeu = t.gravar(vec![Operacao::Agendar(presa(3002, SABADO, 1))])?;
    let outra = t.gravar(vec![
        Operacao::Desagendar(presa(3002, SABADO, 1)),
        Operacao::Agendar(presa(3002, SABADO, 0)),
    ])?;
    t.gravar(vec![mover(3001, None)])?;
    t.recusa(prendeu, segunda(), Impedimento::TarefaMudou)?;
    t.desfazer(outra, segunda())?;
    assert_eq!(t.banco.estado().agendadas, [presa(3002, SABADO, 1)]);
    t.desfazer(prendeu, segunda())?;
    assert_eq!(t.banco.estado().agendadas, []);
    t.banco.desfazer()?;
    t.gravar(vec![Operacao::MarcarFeita(
        Tarefa {
            dia: segunda().date(),
            bloco: 1,
            assunto: AssuntoId(3002),
            parte: 1,
        }
        .into(),
    )])?;
    t.recusa(prendeu, segunda(), Impedimento::TarefaMudou)
}

/// Marcar de volta uma tarefa de ontem trocaria o que o "Ficou de ontem" vai perguntar.
#[test]
fn desmarcada_de_ontem_sem_resposta() -> R {
    let mut t = novo()?;
    let (_, feita) = t.concluir(segunda())?;
    let desmarcou = t.gravar(vec![Operacao::DesmarcarFeita(feita.into())])?;
    t.gravar(vec![mover(3001, None)])?;
    let terca = segunda().tomorrow()?;
    let antes = t.banco.estado().clone();
    assert!(matches!(
        t.banco.desfazer_lote(desmarcou, terca),
        Err(Erro::OntemSemResposta)
    ));
    assert_eq!(t.banco.recarregar()?, &antes);
    Ok(())
}

/// O lote gravado por cada comando do app e do conector dá a ação esperada: os que criam.
#[test]
fn um_de_cada() -> R {
    let agora = segunda();
    let mut t = novo()?;
    let b = &mut t.banco;
    let materia = String::from("Química");
    b.criar_assunto(Autor::Pessoa, QUI, "Sais", TipoAssunto::Aula, 1, agora)?;
    b.colar_assuntos(Autor::Pessoa, QUI, "a\nb\nc", TipoAssunto::Aula, 1, agora)?;
    b.criar_assuntos(Autor::IaMcp, "Química", vec!["da IA".into()], 1, agora)?;
    let linhas = b.linhas_do_historico(50, agora)?.linhas;
    let achadas: Vec<_> = linhas
        .into_iter()
        .rev()
        .map(|l| (l.autor, l.acao))
        .collect();
    let criou = |nome: &str| Acao::CriouAssunto {
        nome: nome.into(),
        materia: materia.clone(),
    };
    let importou = Acao::ImportouAssuntos {
        quantos: 3,
        materia: materia.clone(),
    };
    assert_eq!(
        achadas,
        [
            (Autor::Pessoa, Acao::CriouPlano),
            (Autor::Pessoa, criou("Sais")),
            (Autor::Pessoa, importou),
            (Autor::IaMcp, criou("da IA")),
        ]
    );

    // o Começar do assistente
    let pasta = pasta()?;
    let banco = Banco::abrir(&pasta.join("bosco.db"))?;
    let mut t = Teste { banco, pasta };
    t.banco
        .criar_plano(&Rascunho::novo(Modelo::Enem, agora.date()))?;
    assert_eq!(t.linha(1, agora)?.acao, Acao::CriouPlano);
    Ok(())
}

#[test]
fn um_de_cada_da_semana() -> R {
    let agora = segunda();
    let mut t = novo()?;
    let mudancas = [
        MudancaNaSemana::Troca {
            troca: Troca::Celula {
                dia: SABADO,
                bloco: 0,
                conteudo: Conteudo::Materia(QUI),
            },
            alcance: Alcance::AteOFimDaFase,
        },
        MudancaNaSemana::Troca {
            troca: Troca::Dias {
                a: d(2027, 1, 7),
                b: d(2027, 1, 8),
            },
            alcance: Alcance::SoEstaSemana,
        },
        MudancaNaSemana::TipoDoDia {
            dia: SABADO,
            tipo: TipoDia::Simulado,
        },
    ];
    for m in &mudancas {
        t.banco
            .aplicar_montando(Autor::Pessoa, |p| Ok(semana::mudar(p, m, agora)?.0))?;
    }
    let grade = t.banco.estado().mudancas.clone();
    assert_eq!(
        t.acoes(3)?,
        [
            Acao::MudouGrade {
                mudanca: grade[0].clone(),
                materia: Some("Química".into()),
                bloco: Some("Manhã".into()),
                fase: Some("Base".into()),
            },
            Acao::MudouGrade {
                mudanca: grade[1].clone(),
                materia: None,
                bloco: None,
                fase: None,
            },
            Acao::MudouDia {
                dia: SABADO,
                tipo: TipoDia::Simulado,
                livre: false,
            },
        ]
    );
    Ok(())
}

#[test]
fn um_de_cada_do_dia() -> R {
    let agora = segunda();
    let terca = agora.tomorrow()?;
    let mut t = novo()?;
    let feita = aberta(t.banco.estado(), agora).ok_or("nada aberto")?;
    let sabado = Destino::Dia {
        dia: SABADO,
        bloco: 1,
    };
    let b = &mut t.banco;
    let eu = Autor::Pessoa;
    b.aplicar_montando(eu, |p| Ok(operacoes::marcar_feita(p, feita, agora)))?;
    b.aplicar_montando(eu, |p| Ok(operacoes::desmarcar_feita(p, feita, agora)))?;
    b.aplicar_montando(eu, |p| Ok(operacoes::prender_no_bloco(p, feita)))?;
    b.aplicar_montando(eu, |p| ontem::resolver(p, &[(feita, sabado)], terca))?;
    // só "a fila anda"
    b.aplicar_montando(eu, |p| ontem::resolver(p, &[], terca))?;
    let nome = String::from("Matemática 1");
    assert_eq!(
        t.acoes(5)?,
        [
            Acao::Concluiu { nome: nome.clone() },
            Acao::Desmarcou { nome: nome.clone() },
            Acao::PrendeuTarefa {
                nome,
                dia: agora.date(),
            },
            Acao::RespondeuOntem,
            Acao::RespondeuOntem,
        ]
    );
    Ok(())
}

/// Plano 8, D2: o lote de "Estudar neste dia" leva o dia respondido logo antes das tarefas; o do
/// "Ficou de ontem", no fim.
#[test]
fn planejou_o_dia() -> R {
    let mut t = novo()?;
    let agora = segunda();
    let dia = SABADO.tomorrow()?;
    let planejar = |t: &mut Teste, bloco, assunto: Option<u32>, agora| {
        let assunto = assunto.map(AssuntoId);
        t.banco.aplicar_montando(Autor::Pessoa, |p| {
            Ok(dia_livre::mudar(p, dia, &[Escolha { bloco, assunto }], agora)?.0)
        })
    };
    let planejou = Acao::PlanejouDia { dia };
    // a primeira responde até ontem; nas outras, ele já está respondido
    planejar(&mut t, 0, Some(3002), agora)?;
    planejar(&mut t, 1, Some(3003), agora)?;
    let tirou = planejar(&mut t, 0, None, agora)?;
    assert_eq!(
        t.acoes(3)?,
        [planejou.clone(), planejou.clone(), planejou.clone()]
    );

    // segunda ficou aberta, e a tarefa escolhida não mexe nela
    let terca = agora.tomorrow()?;
    assert!(ontem::ficou_de_ontem(t.banco.estado(), terca).is_some());
    let aberto = planejar(&mut t, 2, Some(3004), terca)?;
    assert_eq!(t.linha(aberto, terca)?.acao, planejou);

    // desfazer a que esvaziou o bloco prende de novo
    let volta = t.desfazer(tirou, terca)?;
    assert!(
        gravadas(&t, volta)?
            .iter()
            .any(|op| matches!(op, Operacao::Agendar(_)))
    );
    assert_eq!(
        t.linha(volta, terca)?.acao,
        Acao::Desfez(Box::new(planejou))
    );

    // no domingo, uma fica aberta: respondê-la solta a presa e a prende de novo
    let seguinte = dia.tomorrow()?.at(5, 0, 0, 0);
    let respondeu = t.banco.aplicar_montando(Autor::Pessoa, |p| {
        let abertas = ontem::ficou_de_ontem(p, seguinte).map(|f| f.tarefas);
        let abertas = abertas.unwrap_or_default().into_iter();
        let destino = Destino::Dia {
            dia: seguinte.date(),
            bloco: 2,
        };
        let escolhas: Vec<_> = abertas.map(|a| (a.tarefa, destino)).collect();
        ontem::resolver(p, &escolhas, seguinte)
    })?;
    assert!(gravadas(&t, respondeu)?.len() > 2);
    assert_eq!(t.linha(respondeu, seguinte)?.acao, Acao::RespondeuOntem);
    Ok(())
}

/// Plano 8, D8: tirar a folga de um domingo, fora dos dias de estudo, volta a ser dia livre.
#[test]
fn voltou_a_ser_dia_livre() -> R {
    let mut t = novo()?;
    let domingo = SABADO.tomorrow()?;
    let tipo = TipoDia::Normal;
    for (dia, livre) in [(SABADO, false), (domingo, true)] {
        t.tipo_do_dia(dia, TipoDia::Folga, segunda())?;
        t.tipo_do_dia(dia, tipo, segunda())?;
        assert_eq!(t.acoes(1)?, [Acao::MudouDia { dia, tipo, livre }]);
    }
    Ok(())
}

#[test]
fn um_de_cada_da_fila() -> R {
    let mut t = novo()?;
    let agora = segunda();
    let (id, nome) = (AssuntoId(3002), String::from);
    let mut sais = dados(&t.banco.estado().filas[&QUI][1]);
    sais.nome = nome("Sais");
    let editar = |dados: &DadosDoAssunto, lugar| MudancaNaFila::Editar {
        assunto: id,
        dados: dados.clone(),
        lugar,
    };
    let em_mat = DadosDoAssunto {
        materia: MAT,
        ..sais.clone()
    };
    let mudancas = [
        MudancaNaFila::Mover {
            assunto: AssuntoId(3003),
            lugar: Lugar::Comeco,
        },
        editar(&sais, None),
        editar(&em_mat, None),
        MudancaNaFila::Apagar { assunto: id },
        MudancaNaFila::Criar {
            dados: em_mat,
            lugar: Lugar::Comeco,
        },
        MudancaNaFila::Importar {
            materia: QUI,
            texto: nome("a\nb"),
            blocos: 1,
            lugar: Lugar::Fim,
        },
    ];
    for m in &mudancas {
        t.na_fila(m, agora)?;
    }
    let (mat, qui) = (nome("Matemática"), nome("Química"));
    assert_eq!(
        t.acoes(6)?,
        [
            Acao::ReordenouFila {
                materia: qui.clone()
            },
            Acao::EditouAssunto { nome: nome("Sais") },
            Acao::MudouDeMateria {
                nome: nome("Sais"),
                materia: mat.clone()
            },
            Acao::ApagouAssunto {
                nome: nome("Sais"),
                materia: mat.clone()
            },
            Acao::CriouAssunto {
                nome: nome("Sais"),
                materia: mat
            },
            Acao::ImportouAssuntos {
                quantos: 2,
                materia: qui
            },
        ]
    );
    assert!(t.banco.linhas_do_historico(6, agora)?.tem_mais);
    assert!(!t.banco.linhas_do_historico(7, agora)?.tem_mais);
    Ok(())
}

/// Regra 2: o bloco de hoje que já começou fica com a tarefa dele quando a ordem volta.
#[test]
fn bloco_comecado_fica() -> R {
    let mut t = novo()?;
    let moveu = t.na_fila(
        &MudancaNaFila::Mover {
            assunto: AssuntoId(1003),
            lugar: Lugar::Comeco,
        },
        segunda(),
    )?;
    t.gravar(vec![mover(3001, None)])?;
    let tarde = segunda().date().at(21, 0, 0, 0);
    let antes = nos_comecados(t.banco.estado(), tarde);
    assert!(antes.iter().any(|x| x.1 == AssuntoId(1003)), "{antes:?}");
    t.desfazer(moveu, tarde)?;
    assert_eq!(t.fila(MAT), [1001, 1002, 1003, 1004]);
    assert_eq!(nos_comecados(t.banco.estado(), tarde), antes);
    Ok(())
}

/// Às 8:00, outro assunto vai para o começo da fila, e a tarefa da Manhã fica presa nela. Desfeito na
/// hora, a presa de hoje sai junto: é apoio da linha, e não um pedido da pessoa.
#[test]
fn desfazer_na_hora_solta_a_de_apoio() -> R {
    let mut t = novo()?;
    let agora = segunda().date().at(8, 0, 0, 0);
    let antes = nos_comecados(t.banco.estado(), agora);
    let moveu = t.na_fila(
        &MudancaNaFila::Mover {
            assunto: AssuntoId(1002),
            lugar: Lugar::Comeco,
        },
        agora,
    )?;
    let presas = t.banco.estado().agendadas.iter();
    let presas: Vec<_> = presas.map(|a| (a.assunto.0, a.dia, a.bloco)).collect();
    assert_eq!(presas, [(1001, agora.date(), 0)]);
    t.outra()?;
    t.desfazer(moveu, agora)?;
    assert_eq!(t.banco.estado().agendadas, []);
    assert_eq!(t.fila(MAT), [1001, 1002, 1003, 1004]);
    assert_eq!(nos_comecados(t.banco.estado(), agora), antes);
    Ok(())
}

/// Desfazer a troca de matéria depois que o bloco de hoje começou: hoje fica como está, os outros
/// dias voltam, e a linha de desfazer ainda pode ser desfeita amanhã.
#[test]
fn grade_volta_sem_mexer_no_bloco_comecado() -> R {
    let mut t = novo()?;
    let hoje = segunda().date();
    let celula = |alcance| MudancaNaSemana::Troca {
        troca: Troca::Celula {
            dia: hoje,
            bloco: 0,
            conteudo: Conteudo::Materia(QUI),
        },
        alcance,
    };
    let mudar = |t: &mut Teste, alcance| {
        t.banco.aplicar_montando(Autor::Pessoa, |p| {
            semana::operacoes(p, &celula(alcance), segunda())
        })
    };
    let sempre = mudar(&mut t, Alcance::DaquiPraFrente)?;
    t.gravar(vec![Operacao::DefinirAssunto(novo_assunto(
        2002,
        MateriaId(2),
        "outro",
    ))])?;
    let manha = hoje.at(8, 0, 0, 0);
    let antes = nos_comecados(t.banco.estado(), manha);
    assert_eq!(antes, [(0, AssuntoId(3001), 1)]);
    let na_outra_segunda = |t: &Teste| {
        let tarefas = motor::encaixar(t.banco.estado(), hoje).tarefas;
        let dia = hoje.saturating_add(jiff::Span::new().days(7));
        tarefas
            .iter()
            .find(|x| (x.dia, x.bloco) == (dia, 0))
            .map(|x| x.assunto.0 / 1000)
    };
    assert_eq!(na_outra_segunda(&t), Some(3));
    let desfez = t.desfazer(sempre, manha)?;
    assert_eq!(nos_comecados(t.banco.estado(), manha), antes);
    // a fila curta de Matemática já acabou até lá
    assert_eq!(na_outra_segunda(&t), None);

    // amanhã, com hoje respondido
    let terca = manha.tomorrow()?;
    t.banco
        .aplicar_montando(Autor::Pessoa, |p| ontem::resolver(p, &[], terca))?;
    t.desfazer(desfez, terca)?;
    assert_eq!(na_outra_segunda(&t), Some(3));

    // só hoje, com o bloco começado: não sobra o que voltar
    let mut t = novo()?;
    let so_hoje = mudar(&mut t, Alcance::SoEstaSemana)?;
    t.gravar(vec![mover(4001, None)])?;
    t.recusa(so_hoje, manha, Impedimento::BlocoComecou)?;
    // a tarefa dele já feita, ali ou, atrasada, no bloco seguinte
    for (bloco, hora) in [(0, 8), (1, 15)] {
        let agora = hoje.at(hora, 0, 0, 0);
        let feita = Tarefa {
            dia: hoje,
            bloco,
            assunto: AssuntoId(3001),
            parte: 1,
        };
        t.gravar(vec![Operacao::MarcarFeita(feita.into())])?;
        t.recusa(so_hoje, agora, Impedimento::BlocoComecou)?;
        t.banco.desfazer()?;
    }
    Ok(())
}

/// A Atrasada da Manhã, feita na Tarde e presa na Manhã por uma mudança na fila (D3), continua
/// ocupando a Manhã: desfazer a troca de matéria dela não põe outra tarefa ali.
#[test]
fn atrasada_feita_e_presa_segura_o_bloco() -> R {
    let hoje = segunda().date();
    let tarde = hoje.at(15, 0, 0, 0);
    for alcance in [Alcance::SoEstaSemana, Alcance::DaquiPraFrente] {
        let mut t = novo()?;
        t.gravar(vec![Operacao::Agendar(presa(3001, SABADO, 1))])?;
        let trocou = t.banco.aplicar_montando(Autor::Pessoa, |p| {
            let m = MudancaNaSemana::Troca {
                troca: Troca::Celula {
                    dia: hoje,
                    bloco: 0,
                    conteudo: Conteudo::Materia(QUI),
                },
                alcance,
            };
            semana::operacoes(p, &m, segunda())
        })?;
        let feita = Tarefa {
            dia: hoje,
            bloco: 1,
            assunto: AssuntoId(3002),
            parte: 1,
        };
        t.banco.aplicar_montando(Autor::Pessoa, |p| {
            Ok(operacoes::marcar_feita(p, feita, tarde))
        })?;
        let m = MudancaNaFila::Mover {
            assunto: AssuntoId(3003),
            lugar: Lugar::Comeco,
        };
        t.na_fila(&m, tarde)?;
        let mut presas = t.banco.estado().agendadas.iter();
        assert!(presas.any(|a| (a.assunto, a.dia, a.bloco) == (AssuntoId(3002), hoje, 0)));
        let antes = no_hoje(&t, tarde);
        if alcance == Alcance::SoEstaSemana {
            t.recusa(trocou, tarde, Impedimento::BlocoComecou)?;
        } else {
            t.desfazer(trocou, tarde)?;
        }
        assert_eq!(no_hoje(&t, tarde), antes, "{alcance:?}");
    }
    Ok(())
}

/// O bloco cuja tarefa foi feita no seguinte também não recebe a presa que outra linha soltou dele.
#[test]
fn presa_nao_volta_ao_bloco_da_atrasada_feita() -> R {
    let mut t = novo()?;
    let hoje = segunda().date();
    let tarde = hoje.at(15, 0, 0, 0);
    t.gravar(vec![Operacao::Agendar(presa(3001, hoje, 0))])?;
    let moveu = t.gravar(vec![
        mover(3002, None),
        Operacao::Desagendar(presa(3001, hoje, 0)),
    ])?;
    let feita = Tarefa {
        dia: hoje,
        bloco: 1,
        assunto: AssuntoId(1001),
        parte: 1,
    };
    t.banco.aplicar_montando(Autor::Pessoa, |p| {
        Ok(operacoes::marcar_feita(p, feita, tarde))
    })?;
    let antes = no_hoje(&t, tarde);
    t.desfazer(moveu, tarde)?;
    assert_eq!(t.fila(QUI), [3001, 3002, 3003, 3004]);
    assert_eq!(no_hoje(&t, tarde), antes);
    Ok(())
}

/// D5: o bloco de hoje já começado, mas vazio, recebe a matéria de volta, seja qual for o alcance.
#[test]
fn livre_de_hoje_volta_no_bloco_vazio() -> R {
    for alcance in [Alcance::SoEstaSemana, Alcance::DaquiPraFrente] {
        let mut t = novo()?;
        let hoje = segunda().date();
        let livre = t.banco.aplicar_montando(Autor::Pessoa, |p| {
            let m = MudancaNaSemana::Troca {
                troca: Troca::Celula {
                    dia: hoje,
                    bloco: 0,
                    conteudo: Conteudo::Livre,
                },
                alcance,
            };
            semana::operacoes(p, &m, segunda())
        })?;
        t.gravar(vec![mover(3001, None)])?;
        let manha = hoje.at(8, 0, 0, 0);
        assert_eq!(nos_comecados(t.banco.estado(), manha), []);
        t.desfazer(livre, manha)?;
        assert_eq!(
            nos_comecados(t.banco.estado(), manha),
            [(0, AssuntoId(1001), 1)]
        );
    }
    Ok(())
}

/// A presa que a folga soltou caiu num bloco de hoje que já começou: a folga sai, e ela fica hoje.
#[test]
fn presa_que_esta_em_andamento_nao_volta() -> R {
    let mut t = novo()?;
    t.gravar(vec![Operacao::Agendar(presa(1001, SABADO, 1))])?;
    let folga = t.tipo_do_dia(SABADO, TipoDia::Folga, segunda())?;
    t.gravar(vec![mover(3001, None)])?;
    let manha = segunda().date().at(8, 0, 0, 0);
    let antes = nos_comecados(t.banco.estado(), manha);
    assert!(antes.contains(&(0, AssuntoId(1001), 1)), "{antes:?}");
    t.desfazer(folga, manha)?;
    assert_eq!(t.banco.estado().dias_especiais, []);
    assert_eq!(t.banco.estado().agendadas, []);
    assert_eq!(nos_comecados(t.banco.estado(), manha), antes);
    Ok(())
}

/// Terça e quinta trocadas levaram a presa da terça; destrocar numa terça que já começou não a
/// põe no bloco em andamento.
#[test]
fn destrocar_nao_prende_em_bloco_comecado() -> R {
    let mut t = novo()?;
    let terca = segunda().date().tomorrow()?;
    t.gravar(vec![Operacao::Agendar(presa(4003, terca, 0))])?;
    let trocou = t.banco.aplicar_montando(Autor::Pessoa, |p| {
        let m = MudancaNaSemana::Troca {
            troca: Troca::Dias {
                a: terca,
                b: d(2027, 1, 7),
            },
            alcance: Alcance::SoEstaSemana,
        };
        semana::operacoes(p, &m, segunda())
    })?;
    let manha = terca.at(8, 0, 0, 0);
    t.banco
        .aplicar_montando(Autor::Pessoa, |p| ontem::resolver(p, &[], manha))?;
    let antes = nos_comecados(t.banco.estado(), manha);
    assert_eq!(antes, [(0, AssuntoId(1003), 1)]);
    t.desfazer(trocou, manha)?;
    assert_eq!(nos_comecados(t.banco.estado(), manha), antes);
    Ok(())
}

/// A de ontem volta a ficar feita: a fila anda, mas não no bloco de hoje que já começou.
#[test]
fn remarcar_ontem_nao_mexe_no_bloco_comecado() -> R {
    let mut t = novo()?;
    t.gravar(vec![
        inserir(9000, MAT, "Matrizes", None),
        inserir(9001, MAT, "Polinômios", None),
    ])?;
    let (_, feita) = t.concluir(segunda())?;
    let desmarcou = t.gravar(vec![Operacao::DesmarcarFeita(feita.into())])?;
    let manha = segunda().date().tomorrow()?.at(8, 0, 0, 0);
    // terça e quinta trocadas: a terça vem depois na fila
    t.banco.aplicar_montando(Autor::Pessoa, |p| {
        let m = MudancaNaSemana::Troca {
            troca: Troca::Dias {
                a: manha.date(),
                b: d(2027, 1, 7),
            },
            alcance: Alcance::SoEstaSemana,
        };
        semana::operacoes(p, &m, segunda())
    })?;
    t.banco
        .aplicar_montando(Autor::Pessoa, |p| ontem::resolver(p, &[], manha))?;
    let antes = nos_comecados(t.banco.estado(), manha);
    assert_eq!(antes, [(0, AssuntoId(1003), 1)]);
    t.desfazer(desmarcou, manha)?;
    assert_eq!(nos_comecados(t.banco.estado(), manha), antes);

    // o mesmo com a de hoje já feita: o bloco dela não ganha outra
    t.banco.desfazer()?;
    t.concluir(manha)?;
    let antes = no_hoje(&t, manha);
    t.desfazer(desmarcou, manha)?;
    assert_eq!(no_hoje(&t, manha), antes);

    // sem blocos gravados (banco do plano 1) não há o que segurar, e a lista não promete à toa
    t.banco.desfazer()?;
    rusqlite::Connection::open(t.pasta.join("bosco.db"))?
        .execute("DELETE FROM bloco_inicial", [])?;
    t.banco.recarregar()?;
    t.desfazer(desmarcou, manha)?;
    Ok(())
}

/// Segunda às 9:00, com Matemática na Manhã e na Tarde e as duas tarefas já feitas.
fn duas_feitas_hoje() -> Result<(Teste, DateTime), Box<dyn Error>> {
    let mut t = novo()?;
    let agora = segunda().date().at(9, 0, 0, 0);
    t.gravar(vec![Operacao::MudarGrade(MudancaNaGrade::Celula {
        desde: agora.date(),
        ate: Ate::Sempre,
        bloco: Linha(1),
        conteudo: Conteudo::Materia(MAT),
    })])?;
    for (bloco, id) in [(0, 1001), (1, 1002)] {
        let (_, feita) = t.concluir(agora)?;
        assert_eq!((feita.bloco, feita.assunto), (bloco, AssuntoId(id)));
    }
    Ok((t, agora))
}

/// O Hoje: por bloco, o assunto e se está feito.
fn no_hoje(t: &Teste, agora: DateTime) -> Vec<(u8, u32, bool)> {
    let blocos = motor::hoje(t.banco.estado(), agora).blocos;
    let tarefas = blocos.iter().flat_map(|b| &b.tarefas);
    tarefas.map(|x| (x.bloco, x.assunto.0, x.feita)).collect()
}

/// A Tarde, já feita, virou Livre e volta a ser de Matemática: não ganha outra tarefa.
#[test]
fn livre_desfeita_nao_enche_o_bloco_feito() -> R {
    let (mut t, agora) = duas_feitas_hoje()?;
    let antes = no_hoje(&t, agora);
    let livre = t.banco.aplicar_montando(Autor::Pessoa, |p| {
        let m = MudancaNaSemana::Troca {
            troca: Troca::Celula {
                dia: agora.date(),
                bloco: 1,
                conteudo: Conteudo::Livre,
            },
            alcance: Alcance::SoEstaSemana,
        };
        semana::operacoes(p, &m, agora)
    })?;
    t.gravar(vec![mover(3001, None)])?;
    t.desfazer(livre, agora)?;
    assert_eq!(no_hoje(&t, agora), antes);
    Ok(())
}

/// O mesmo com "Hoje vai ser folga" desfeita.
#[test]
fn folga_de_hoje_desfeita_nao_enche_o_bloco_feito() -> R {
    let (mut t, agora) = duas_feitas_hoje()?;
    let antes = no_hoje(&t, agora);
    let folga = t.tipo_do_dia(agora.date(), TipoDia::Folga, agora)?;
    t.gravar(vec![mover(3001, None)])?;
    t.desfazer(folga, agora)?;
    assert_eq!(no_hoje(&t, agora), antes);
    Ok(())
}

/// Hoje volta a ser folga: como em "Hoje vai ser folga", nada aberto fica preso nele.
#[test]
fn hoje_volta_a_ser_folga() -> R {
    let mut t = novo()?;
    let hoje = segunda().date();
    t.tipo_do_dia(hoje, TipoDia::Folga, segunda())?;
    let normal = t.tipo_do_dia(hoje, TipoDia::Normal, segunda())?;
    t.gravar(vec![mover(3001, None)])?;
    t.desfazer(normal, hoje.at(15, 0, 0, 0))?;
    assert_eq!(t.banco.estado().agendadas, []);
    Ok(())
}

/// O dia que volta a ser folga solta a tarefa aberta que alguém prendeu nele depois.
#[test]
fn dia_volta_a_ser_folga_e_solta_a_presa() -> R {
    let mut t = novo()?;
    t.tipo_do_dia(SABADO, TipoDia::Folga, segunda())?;
    let normal = t.tipo_do_dia(SABADO, TipoDia::Normal, segunda())?;
    t.gravar(vec![Operacao::Agendar(presa(3002, SABADO, 1))])?;
    t.desfazer(normal, segunda())?;
    assert_eq!(t.banco.estado().agendadas, []);
    Ok(())
}

/// O dia de revisão grava, reabre, desfaz, refaz e volta pela linha, com a tarefa feita depois.
#[test]
fn dia_de_revisao_no_historico() -> R {
    let domingo = d(2027, 1, 10);
    let mut t = novo()?;
    let antes = t.banco.estado().clone();
    let revisao = t.tipo_do_dia(domingo, TipoDia::Revisao, segunda())?;
    let marcado = t.banco.estado().clone();
    assert_eq!(tipo_do_dia(&marcado, domingo), Some(TipoDia::Revisao));
    let reaberto = Banco::abrir(&t.pasta.join("bosco.db"))?;
    assert_eq!(reaberto.estado(), &marcado);
    t.banco.desfazer()?;
    assert_eq!(t.banco.estado(), &antes);
    t.banco.refazer()?;
    assert_eq!(t.banco.estado(), &marcado);
    assert_eq!(
        t.linha(revisao, segunda())?.acao,
        Acao::MudouDia {
            dia: domingo,
            tipo: TipoDia::Revisao,
            livre: true,
        }
    );

    // pela linha, sem levar o que veio depois
    t.concluir(segunda())?;
    t.desfazer(revisao, segunda())?;
    assert_eq!(t.banco.estado().dias_especiais, []);
    assert_eq!(t.banco.estado().feitas.len(), 1);
    Ok(())
}

/// O dia que volta a ser de revisão solta a tarefa presa nele, como a folga.
#[test]
fn dia_volta_a_ser_de_revisao_e_solta_a_presa() -> R {
    let domingo = d(2027, 1, 10);
    let mut t = novo()?;
    t.tipo_do_dia(domingo, TipoDia::Revisao, segunda())?;
    let normal = t.tipo_do_dia(domingo, TipoDia::Normal, segunda())?;
    t.gravar(vec![Operacao::Agendar(presa(3002, domingo, 1))])?;
    t.desfazer(normal, segunda())?;
    assert_eq!(t.banco.estado().agendadas, []);
    assert_eq!(
        tipo_do_dia(t.banco.estado(), domingo),
        Some(TipoDia::Revisao)
    );
    Ok(())
}

/// D4: com ontem por responder, a fila não volta; respondido, volta e não abre nada em ontem.
#[test]
fn fila_com_ontem_sem_resposta() -> R {
    let mut t = novo()?;
    let moveu = t.na_fila(
        &MudancaNaFila::Mover {
            assunto: AssuntoId(1003),
            lugar: Lugar::Comeco,
        },
        segunda(),
    )?;
    t.gravar(vec![mover(3001, None)])?;
    let terca = segunda().tomorrow()?;
    let antes = t.banco.estado().clone();
    assert!(ontem::ficou_de_ontem(&antes, terca).is_some());
    assert_eq!(t.linha(moveu, terca)?.impedimento, None);
    assert!(matches!(
        t.banco.desfazer_lote(moveu, terca),
        Err(Erro::OntemSemResposta)
    ));
    assert_eq!(t.banco.recarregar()?, &antes);

    t.banco
        .aplicar_montando(Autor::Pessoa, |p| ontem::resolver(p, &[], terca))?;
    t.desfazer(moveu, terca)?;
    assert_eq!(t.fila(MAT), [1001, 1002, 1003, 1004]);
    assert!(ontem::ficou_de_ontem(t.banco.estado(), terca).is_none());
    Ok(())
}

/// Soltar a tarefa que a pessoa prendeu em hoje a devolveria a ontem, ainda sem resposta.
#[test]
fn soltar_muda_ontem_sem_resposta() -> R {
    let mut t = novo()?;
    let terca = segunda().date().tomorrow()?.at(8, 0, 0, 0);
    let prendeu = t.gravar(vec![Operacao::Agendar(presa(2001, terca.date(), 0))])?;
    t.gravar(vec![Operacao::DefinirAssunto(novo_assunto(
        4001,
        MateriaId(4),
        "outro",
    ))])?;
    let antes = t.banco.estado().clone();
    assert!(ontem::ficou_de_ontem(&antes, terca).is_some());
    assert!(matches!(
        t.banco.desfazer_lote(prendeu, terca),
        Err(Erro::OntemSemResposta)
    ));
    assert_eq!(t.banco.recarregar()?, &antes);
    Ok(())
}

/// Ontem passou sem nada aberto e ninguém respondeu nada: a fila que volta não abre ontem.
#[test]
fn ontem_sem_aberta_continua_fechado() -> R {
    let mut t = novo()?;
    let moveu = t.na_fila(
        &MudancaNaFila::Mover {
            assunto: AssuntoId(1003),
            lugar: Lugar::Fim,
        },
        segunda(),
    )?;
    while aberta(t.banco.estado(), segunda()).is_some() {
        t.concluir(segunda())?;
    }
    let terca = segunda().tomorrow()?;
    assert!(ontem::ficou_de_ontem(t.banco.estado(), terca).is_none());
    assert!(t.banco.estado().dia_resolvido < Some(segunda().date()));
    t.desfazer(moveu, terca)?;
    assert_eq!(t.banco.estado().dia_resolvido, Some(segunda().date()));
    assert!(ontem::ficou_de_ontem(t.banco.estado(), terca).is_none());
    Ok(())
}

/// Copia o banco gravado por uma versão antiga e desfaz cada linha: ou se desfaz ou recusa, e o
/// Ctrl+Z volta.
fn historico_antigo(
    fixture: &str,
    agora: DateTime,
) -> Result<Vec<LinhaDoHistorico>, Box<dyn Error>> {
    let pasta = pasta()?;
    let caminho = pasta.join("bosco.db");
    std::fs::copy(fixture, &caminho)?;
    let mut banco = Banco::abrir(&caminho)?;
    let h = banco.linhas_do_historico(50, agora)?;
    assert!(!h.tem_mais);
    let antes = banco.estado().clone();
    for l in &h.linhas[1..] {
        match (banco.desfazer_lote(u64::from(l.lote), agora), l.impedimento) {
            (Ok(_), None) => {
                banco.desfazer()?;
            }
            (Err(Erro::NaoDesfaz(i)), Some(esperado)) => assert_eq!(i, esperado),
            outro => return Err(format!("{}: {outro:?}", l.lote).into()),
        }
        assert_eq!(banco.recarregar()?, &antes);
    }
    drop(banco);
    let _ = std::fs::remove_dir_all(&pasta);
    Ok(h.linhas)
}

#[test]
fn historico_da_versao_5() -> R {
    let linhas = historico_antigo("tests/fixtures/banco_v5.db", segunda())?;
    assert_eq!(linhas.len(), 11);
    // o 11 tira uma mudança do meio da grade, o que nenhum comando do app faz
    let outras = linhas.iter().filter(|l| l.acao == Acao::Outra);
    assert_eq!(outras.map(|l| l.lote).collect::<Vec<_>>(), [11]);
    Ok(())
}

#[test]
fn historico_da_versao_6() -> R {
    let linhas = historico_antigo("tests/fixtures/banco_v6.db", d(2026, 12, 15).at(5, 0, 0, 0))?;
    assert_eq!(linhas.len(), 20);
    let linha = |lote: u32| {
        let mut linhas = linhas.iter();
        let linha = linhas.find(|l| l.lote == lote);
        linha.map(|l| (l.acao.clone(), l.impedimento))
    };
    assert_eq!(linha(2), Some((Acao::MudouPerfil, None)));
    let nome = String::from("Redação");
    assert_eq!(
        linha(7),
        Some((Acao::CriouMateria { nome }, Some(Impedimento::MateriaEmUso)))
    );
    // as outras, como o app da versão 6 as mostrava
    assert!(!linhas.iter().any(|l| l.acao == Acao::Outra));
    let impedidas = linhas.iter().filter_map(|l| Some((l.lote, l.impedimento?)));
    assert_eq!(
        impedidas.collect::<Vec<_>>(),
        [
            (16, Impedimento::AssuntoMudou),
            (10, Impedimento::JaDesfeita),
            (7, Impedimento::MateriaEmUso),
            (6, Impedimento::TarefaMudou),
            (3, Impedimento::AssuntoMudou),
            (1, Impedimento::CriouOPlano),
        ]
    );
    Ok(())
}

// ---------- a rotina (tarefa 4 do plano 6) ----------

/// Na segunda, na tarde de segunda, na noite de quarta e na tarde de sábado.
const FIS: MateriaId = MateriaId(2);
/// A primeira matéria criada.
const NOVA: MateriaId = MateriaId(6);

fn criar(nome: &str) -> MudancaNaRotina {
    MudancaNaRotina::CriarMateria {
        nome: nome.into(),
        icone: "pen".into(),
        cor: "materia/lin".into(),
    }
}

fn editar(id: MateriaId, nome: &str) -> MudancaNaRotina {
    MudancaNaRotina::EditarMateria {
        id,
        nome: nome.into(),
        icone: "atom".into(),
        cor: "materia/fis".into(),
    }
}

fn perfil(nome: &str) -> MudancaNaRotina {
    MudancaNaRotina::Perfil(Perfil {
        nome: nome.into(),
        aniversario: None,
    })
}

fn grade(celulas: &[(Weekday, u8)], conteudo: Conteudo) -> MudancaNaRotina {
    let celulas = celulas
        .iter()
        .map(|&(dia, bloco)| LugarNaGrade { dia, bloco })
        .collect();
    MudancaNaRotina::Grade { celulas, conteudo }
}

/// A terça à tarde (Química) toda semana.
fn terca_a_tarde(m: MateriaId) -> MudancaNaRotina {
    grade(&[(Weekday::Tuesday, 1)], Conteudo::Materia(m))
}

const APAGAR_FIS: MudancaNaRotina = MudancaNaRotina::ApagarMateria { id: FIS };

impl Teste {
    /// Muda a rotina como a Configuração.
    fn na_rotina(&mut self, m: &MudancaNaRotina, agora: DateTime) -> Result<u64, Erro> {
        self.banco
            .aplicar_montando(Autor::Pessoa, |p| Ok(rotina::mudar(p, m, agora)?.0))
    }

    /// Uma linha qualquer por cima, para a de antes não ser a mais nova.
    fn outra(&mut self) -> R {
        let quando = d(2027, 3, 6);
        let folga = self.banco.estado().dias_especiais.is_empty();
        let tipo = if folga {
            TipoDia::Folga
        } else {
            TipoDia::Normal
        };
        self.tipo_do_dia(quando, tipo, segunda())?;
        Ok(())
    }

    /// O que a Grade semanal mostra na célula.
    fn na_tabela(&self, dia: Weekday, bloco: u8) -> Option<Conteudo> {
        let tabela = rotina::tabela(self.banco.estado());
        let mut celulas = tabela.into_iter();
        celulas.find(|c| (c.0, c.1) == (dia, bloco)).map(|c| c.2)
    }

    /// Sem perguntar nada: tudo o que ficou aberto antes de `agora` anda na fila.
    fn responder(&mut self, agora: DateTime) -> R {
        self.banco
            .aplicar_montando(Autor::Pessoa, |p| ontem::resolver(p, &[], agora))?;
        Ok(())
    }
}

#[test]
fn um_de_cada_da_rotina() -> R {
    let agora = segunda();
    let mut t = novo()?;
    let treino = Conteudo::AtividadeFixa("Treino".into());
    let tres = [Weekday::Monday, Weekday::Wednesday, Weekday::Friday].map(|dia| (dia, 1));
    for m in [
        perfil("Ana"),
        criar("Redação"),
        editar(NOVA, "Redação e leitura"),
        terca_a_tarde(FIS),
        grade(&[(Weekday::Thursday, 0)], treino.clone()),
        grade(&tres, treino.clone()),
        MudancaNaRotina::ApagarMateria { id: NOVA },
    ] {
        t.na_rotina(&m, agora)?;
    }
    let nome = String::from;
    assert_eq!(
        t.acoes(7)?,
        [
            Acao::MudouPerfil,
            Acao::CriouMateria {
                nome: nome("Redação")
            },
            Acao::EditouMateria {
                nome: nome("Redação e leitura")
            },
            Acao::MudouRotina {
                dia: Weekday::Tuesday,
                bloco: nome("Tarde"),
                conteudo: Conteudo::Materia(FIS),
                materia: Some(nome("Física")),
            },
            Acao::MudouRotina {
                dia: Weekday::Thursday,
                bloco: nome("Manhã"),
                conteudo: treino.clone(),
                materia: None,
            },
            Acao::PosNaGrade {
                conteudo: treino,
                materia: None,
                dias: 3,
            },
            Acao::ApagouMateria {
                nome: nome("Redação e leitura")
            },
        ]
    );
    Ok(())
}

/// A mesma célula, gravada pelo Calendário, continua com a linha dele.
#[test]
fn grade_do_calendario_nao_e_da_rotina() -> R {
    let mut t = novo()?;
    let terca = segunda().tomorrow()?.date();
    let m = MudancaNaSemana::Troca {
        troca: Troca::Celula {
            dia: terca,
            bloco: 1,
            conteudo: Conteudo::Materia(FIS),
        },
        alcance: Alcance::DaquiPraFrente,
    };
    let lote = t
        .banco
        .aplicar_montando(Autor::Pessoa, |p| semana::operacoes(p, &m, segunda()))?;
    assert!(matches!(
        t.linha(lote, segunda())?.acao,
        Acao::MudouGrade { .. }
    ));
    Ok(())
}

#[test]
fn desfaz_a_exclusao_antiga() -> R {
    let mut t = novo()?;
    t.gravar(vec![Operacao::Agendar(presa(2003, SABADO, 0))])?;
    let antes = t.banco.estado().clone();
    let apagou = t.na_rotina(&APAGAR_FIS, segunda())?;
    assert_eq!(t.banco.estado().agendadas, []);
    // a de Química de terça, com Física ainda apagada
    let terca = segunda().tomorrow()?;
    t.responder(terca)?;
    let feita = Tarefa {
        dia: terca.date(),
        bloco: 1,
        assunto: AssuntoId(3001),
        parte: 1,
    };
    t.banco.aplicar_montando(Autor::Pessoa, |p| {
        Ok(operacoes::marcar_feita(p, feita, terca))
    })?;
    let desfez = t.desfazer(apagou, terca)?;
    let p = t.banco.estado();
    assert_eq!(p.materias, antes.materias);
    assert_eq!(p.filas, antes.filas);
    assert_eq!(p.agendadas, antes.agendadas);
    assert_eq!(p.mudancas, antes.mudancas);
    // com os minutos da Tarde, que o Hoje mostrava
    let feita = Feita {
        tarefa: feita,
        minutos: 150,
    };
    assert_eq!(p.feitas, [feita]);
    assert_eq!(
        t.na_tabela(Weekday::Monday, 1),
        Some(Conteudo::Materia(FIS))
    );
    let nome = String::from("Física");
    assert_eq!(
        t.linha(desfez, terca)?.acao,
        Acao::Desfez(Box::new(Acao::ApagouMateria { nome }))
    );
    Ok(())
}

/// Desfazer o Desfazer apaga de novo, na data de agora: o que passou com ela ativa fica como era.
#[test]
fn apaga_de_novo() -> R {
    let mut t = novo()?;
    let apagou = t.na_rotina(&APAGAR_FIS, segunda())?;
    t.outra()?;
    let voltou = t.desfazer(apagou, segunda())?;
    let quarta = d(2027, 1, 6).at(5, 0, 0, 0);
    t.responder(quarta)?;
    t.gravar(vec![Operacao::Agendar(presa(2003, SABADO, 0))])?;
    let refez = t.desfazer(voltou, quarta)?;
    let p = t.banco.estado();
    assert_eq!(p.materias[&FIS].apagada, Some(quarta.date()));
    assert_eq!(p.agendadas, [], "a que a pessoa prendeu nesse meio-tempo");
    assert!(sem_apagada_aberta(p, quarta.date()));
    t.outra()?;
    // apagada outra vez, a linha de apagar volta a poder
    t.recusa(voltou, quarta, Impedimento::JaDesfeita)?;
    assert_eq!(t.linha(refez, quarta)?.impedimento, None);
    t.desfazer(apagou, quarta)?;
    assert_eq!(t.banco.estado().materias[&FIS].apagada, None);
    Ok(())
}

/// Com as outras apagadas depois, apagar de novo deixaria o plano sem matéria.
#[test]
fn a_unica_materia_nao_sai() -> R {
    let mut t = novo()?;
    let criou = t.na_rotina(&criar("Redação"), segunda())?;
    let apagou = t.na_rotina(&APAGAR_FIS, segunda())?;
    t.outra()?;
    let voltou = t.desfazer(apagou, segunda())?;
    for id in [MAT, QUI, MateriaId(4), MateriaId(5)] {
        t.na_rotina(&MudancaNaRotina::ApagarMateria { id }, segunda())?;
    }
    assert_eq!(t.linha(criou, segunda())?.impedimento, None);
    let so_fisica = t.na_rotina(&MudancaNaRotina::ApagarMateria { id: NOVA }, segunda())?;
    t.outra()?;
    t.recusa(voltou, segunda(), Impedimento::MateriaEmUso)?;
    t.desfazer(so_fisica, segunda())?;
    t.na_rotina(&APAGAR_FIS, segunda())?;
    t.recusa(criou, segunda(), Impedimento::MateriaEmUso)
}

/// Às 8h, com Física na Manhã: apagada, a tarefa em andamento sai; de volta, o bloco vazio a
/// recebe (D5). Ocupado por outra, não ganha uma segunda.
#[test]
fn materia_volta_no_bloco_comecado() -> R {
    let manha = segunda().date().at(8, 0, 0, 0);
    for ocupado in [false, true] {
        let mut t = novo()?;
        t.na_rotina(
            &grade(&[(Weekday::Monday, 0)], Conteudo::Materia(FIS)),
            segunda(),
        )?;
        assert_eq!(
            nos_comecados(t.banco.estado(), manha),
            [(0, AssuntoId(2001), 1)]
        );
        let apagou = t.na_rotina(&APAGAR_FIS, manha)?;
        assert_eq!(nos_comecados(t.banco.estado(), manha), []);
        if ocupado {
            t.gravar(vec![Operacao::Agendar(presa(3001, manha.date(), 0))])?;
        } else {
            t.outra()?;
        }
        let voltou = t.desfazer(apagou, manha)?;
        let fica = if ocupado { 3001 } else { 2001 };
        assert_eq!(
            nos_comecados(t.banco.estado(), manha),
            [(0, AssuntoId(fica), 1)]
        );
        // o que segurou o bloco de hoje não prende a linha: amanhã ela ainda se desfaz
        let terca = manha.tomorrow()?;
        t.responder(terca)?;
        t.desfazer(voltou, terca)?;
        assert!(t.banco.estado().materias[&FIS].apagada.is_some());
    }
    Ok(())
}

/// Às 12h30, com Física feita na Manhã: apagada e de volta, o bloco é dela de novo. Segurá-lo como
/// Livre gastaria o tempo livre da semana, e o sábado receberia assuntos.
#[test]
fn materia_volta_sem_gastar_o_tempo_livre() -> R {
    let agora = segunda().date().at(12, 30, 0, 0);
    let mut t = com_tempo_livre(240)?;
    t.na_rotina(
        &grade(&[(Weekday::Monday, 0)], Conteudo::Materia(FIS)),
        segunda(),
    )?;
    t.concluir(agora)?;
    let antes = t.banco.estado().clone();
    assert_eq!(antes.feitas[0].tarefa.assunto, AssuntoId(2001));
    let apagou = t.na_rotina(&APAGAR_FIS, agora)?;
    t.outra()?;
    t.desfazer(apagou, agora)?;
    let depois = t.banco.estado();
    let livres = |p| motor::livres_da_semana(p, agora.date());
    assert_eq!(livres(depois), livres(&antes));
    let previsao = |p| motor::encaixar(p, agora.date()).previsao;
    assert_eq!(previsao(depois), previsao(&antes));
    Ok(())
}

/// Física na Manhã e na Tarde. Às 14h30 a da Manhã, Atrasada, é feita na Tarde: apagada a matéria
/// e de volta, a Tarde, que já começou, não ganha outra tarefa.
#[test]
fn materia_volta_e_a_atrasada_feita_conta_no_bloco_dela() -> R {
    let agora = segunda().date().at(14, 30, 0, 0);
    let mut t = com_tempo_livre(240)?;
    t.na_rotina(
        &grade(
            &[(Weekday::Monday, 0), (Weekday::Monday, 1)],
            Conteudo::Materia(FIS),
        ),
        segunda(),
    )?;
    let blocos = motor::hoje(t.banco.estado(), agora).blocos;
    let mut tarefas = blocos.into_iter().flat_map(|b| b.tarefas);
    let atrasada = tarefas.find(|t| t.origem.is_some()).ok_or("sem Atrasada")?;
    assert_eq!(atrasada.bloco, 1);
    let feita = Tarefa {
        dia: agora.date(),
        bloco: atrasada.bloco,
        assunto: atrasada.assunto,
        parte: atrasada.parte,
    };
    t.banco.aplicar_montando(Autor::Pessoa, |p| {
        Ok(operacoes::marcar_feita(p, feita, agora))
    })?;
    let abertas = |p: &Plano| -> Vec<(u8, AssuntoId)> {
        let blocos = motor::hoje(p, agora).blocos;
        let tarefas = blocos.into_iter().flat_map(|b| b.tarefas);
        tarefas
            .filter(|t| !t.feita)
            .map(|t| (t.bloco, t.assunto))
            .collect()
    };
    let antes = abertas(t.banco.estado());
    let apagou = t.na_rotina(&APAGAR_FIS, agora)?;
    t.outra()?;
    t.desfazer(apagou, agora)?;
    let depois = abertas(t.banco.estado());
    assert!(depois.iter().all(|t| antes.contains(t)));
    Ok(())
}

/// Voltar Física traria de volta as abertas dela de ontem, que ninguém respondeu.
#[test]
fn materia_volta_com_ontem_sem_resposta() -> R {
    let mut t = novo()?;
    let apagou = t.na_rotina(&APAGAR_FIS, segunda())?;
    t.outra()?;
    let terca = segunda().tomorrow()?;
    assert!(ontem::ficou_de_ontem(t.banco.estado(), terca).is_some());
    assert!(matches!(
        t.banco.desfazer_lote(apagou, terca),
        Err(Erro::OntemSemResposta)
    ));
    t.responder(terca)?;
    t.desfazer(apagou, terca)?;
    Ok(())
}

#[test]
fn materia_mudou_depois() -> R {
    let mut t = novo()?;
    let criou = t.na_rotina(&criar("Redação"), segunda())?;
    let primeira = t.na_rotina(&editar(FIS, "Física A"), segunda())?;
    let segunda_vez = t.na_rotina(&editar(FIS, "Física B"), segunda())?;
    t.na_rotina(&editar(NOVA, "Texto"), segunda())?;
    t.recusa(primeira, segunda(), Impedimento::MateriaMudou)?;
    t.recusa(criou, segunda(), Impedimento::MateriaMudou)?;
    let de_novo = t.na_rotina(&editar(FIS, "Física A"), segunda())?;
    t.outra()?;
    t.recusa(primeira, segunda(), Impedimento::MateriaMudou)?;
    t.desfazer(de_novo, segunda())?;
    t.desfazer(segunda_vez, segunda())?;
    assert_eq!(t.banco.estado().materias[&FIS].nome, "Física A");
    // voltou a ficar como a linha a deixou
    assert_eq!(t.linha(primeira, segunda())?.impedimento, None);
    let apagou = t.na_rotina(&APAGAR_FIS, segunda())?;
    t.outra()?;
    t.recusa(primeira, segunda(), Impedimento::MateriaMudou)?;
    t.desfazer(apagou, segunda())?;
    t.desfazer(primeira, segunda())?;
    assert_eq!(t.banco.estado().materias[&FIS].nome, "Física");
    Ok(())
}

#[test]
fn desfaz_a_criacao_sem_uso() -> R {
    let mut t = novo()?;
    let antes = t.banco.estado().clone();
    let criou = t.na_rotina(&criar("Redação"), segunda())?;
    t.outra()?;
    t.desfazer(criou, segunda())?;
    assert_eq!(t.banco.estado().materias, antes.materias);
    t.banco.desfazer()?;

    let nome = vec!["Crase".to_owned()];
    t.banco
        .criar_assuntos(Autor::IaMcp, "Redação", nome, 1, segunda())?;
    t.recusa(criou, segunda(), Impedimento::MateriaEmUso)?;
    t.banco.desfazer()?;
    assert_eq!(t.linha(criou, segunda())?.impedimento, None);
    // com bloco, mesmo por baixo de outra mudança: tirar aquela a mostraria de novo
    t.na_rotina(&terca_a_tarde(NOVA), segunda())?;
    t.recusa(criou, segunda(), Impedimento::MateriaEmUso)?;
    t.na_rotina(&terca_a_tarde(FIS), segunda())?;
    t.recusa(criou, segunda(), Impedimento::MateriaEmUso)?;

    // e só na grade de uma fase, sem assunto nem mudança
    let mut t = novo()?;
    let criou = t.na_rotina(&criar("Redação"), segunda())?;
    let p = t.banco.estado().clone();
    let mut fases = p.fases;
    let celula = fases[0].grade.iter_mut().flatten().next();
    celula.ok_or("fase sem grade")?.conteudo = Conteudo::Materia(NOVA);
    t.gravar(vec![Operacao::DefinirPlano {
        nome: p.nome,
        inicio: p.inicio,
        limite: p.limite,
        fases,
        blocos: p.blocos,
        dias_ativos: p.dias_ativos,
        tempo_livre_minutos_semana: p.tempo_livre_minutos_semana,
    }])?;
    t.recusa(criou, segunda(), Impedimento::MateriaEmUso)
}

/// Física sai da grade pelo Histórico e depois é apagada: refazer a célula é recusado, como
/// escolhê-la na Configuração. Vale para a Grade semanal e para o Calendário.
#[test]
fn refazer_nao_poe_materia_apagada_na_grade() -> R {
    let fisica = Conteudo::Materia(FIS);
    let no_calendario = Operacao::MudarGrade(MudancaNaGrade::Celula {
        desde: d(2027, 1, 5),
        ate: Ate::Sempre,
        bloco: Linha(1),
        conteudo: fisica.clone(),
    });
    for da_rotina in [true, false] {
        let mut t = novo()?;
        let pos = if da_rotina {
            t.na_rotina(&terca_a_tarde(FIS), segunda())?
        } else {
            t.gravar(vec![no_calendario.clone()])?
        };
        t.outra()?;
        let tirou = t.desfazer(pos, segunda())?;
        let apagou = t.na_rotina(&APAGAR_FIS, segunda())?;
        t.outra()?;
        t.recusa(tirou, segunda(), Impedimento::MateriaApagada)?;
        // com Física de volta, a linha se refaz
        t.desfazer(apagou, segunda())?;
        t.outra()?;
        t.desfazer(tirou, segunda())?;
        assert_eq!(t.na_tabela(Weekday::Tuesday, 1), Some(fisica.clone()));
    }
    Ok(())
}

/// O número da matéria que saiu passa para outra: as linhas da antiga não mexem na nova.
#[test]
fn numero_de_materia_reusado() -> R {
    let mut t = novo()?;
    let criou = t.na_rotina(&criar("Redação"), segunda())?;
    let na_grade = t.na_rotina(&terca_a_tarde(NOVA), segunda())?;
    let id = AssuntoId(9000);
    let com_assunto = t.gravar(vec![inserir(id.0, NOVA, "Crase", None)])?;
    let sem_assunto = t.gravar(vec![Operacao::RemoverAssunto(id)])?;
    let tirou_da_grade = t.desfazer(na_grade, segunda())?;
    let tirou = t.desfazer(criou, segunda())?;
    t.outra()?;
    t.recusa(tirou_da_grade, segunda(), Impedimento::MateriaMudou)?;
    t.na_rotina(&criar("Filosofia"), segunda())?;
    assert_eq!(t.banco.estado().materias[&NOVA].nome, "Filosofia");
    t.outra()?;
    t.recusa(tirou_da_grade, segunda(), Impedimento::MateriaMudou)?;
    t.recusa(tirou, segunda(), Impedimento::MateriaMudou)?;
    t.recusa(sem_assunto, segunda(), Impedimento::AssuntoMudou)?;
    assert_eq!(
        t.linha(com_assunto, segunda())?.acao,
        Acao::CriouAssunto {
            nome: "Crase".into(),
            materia: "Redação".into()
        }
    );
    Ok(())
}

#[test]
fn linha_de_materia_apagada() -> R {
    let agora = segunda();
    let mut t = novo()?;
    let criou = t.gravar(vec![inserir(9000, FIS, "Ondas", None)])?;
    let moveu = t.gravar(vec![mover(2003, Some(2002))])?;
    let editou = t.gravar(vec![Operacao::DefinirAssunto(novo_assunto(
        2003, FIS, "Calor",
    ))])?;
    let trocou = t.gravar(vec![apagar(2004), inserir(2004, QUI, "Física 4", None)])?;
    let tirou = t.gravar(vec![apagar(2002)])?;
    let prendeu = t.gravar(vec![Operacao::Agendar(presa(2003, SABADO, 0))])?;
    let feita = Tarefa {
        dia: agora.date(),
        bloco: 1,
        assunto: AssuntoId(2001),
        parte: 1,
    };
    let concluiu = t.gravar(vec![Operacao::MarcarFeita(feita.into())])?;
    let de_outra = t.gravar(vec![mover(3001, None)])?;
    let apagou = t.na_rotina(&APAGAR_FIS, agora)?;
    t.outra()?;
    for lote in [criou, moveu, editou, trocou, tirou, prendeu, concluiu] {
        t.recusa(lote, agora, Impedimento::MateriaApagada)?;
    }
    assert_eq!(t.linha(de_outra, agora)?.impedimento, None);
    t.desfazer(apagou, agora)?;
    for lote in [criou, editou, tirou, prendeu, concluiu] {
        assert_eq!(t.linha(lote, agora)?.impedimento, None);
    }
    Ok(())
}

/// A folga soltou a presa de Física, apagada depois: o dia volta, e ela não.
#[test]
fn folga_desfeita_nao_prende_a_apagada() -> R {
    let mut t = novo()?;
    t.gravar(vec![Operacao::Agendar(presa(2003, SABADO, 0))])?;
    let folga = t.tipo_do_dia(SABADO, TipoDia::Folga, segunda())?;
    t.na_rotina(&APAGAR_FIS, segunda())?;
    t.desfazer(folga, segunda())?;
    assert_eq!(t.banco.estado().dias_especiais, []);
    assert_eq!(t.banco.estado().agendadas, []);
    Ok(())
}

#[test]
fn nome_de_materia_ja_usado() -> R {
    let mut t = novo()?;
    let apagou = t.na_rotina(&APAGAR_FIS, segunda())?;
    let criou = t.na_rotina(&criar("FÍSICA"), segunda())?;
    t.outra()?;
    t.recusa(apagou, segunda(), Impedimento::NomeDeMateriaRepetido)?;
    t.desfazer(criou, segunda())?;
    t.desfazer(apagou, segunda())?;
    // e a que mudou de nome
    let editou = t.na_rotina(&editar(FIS, "Mecânica"), segunda())?;
    t.na_rotina(&criar("Física"), segunda())?;
    t.recusa(editou, segunda(), Impedimento::NomeDeMateriaRepetido)
}

#[test]
fn perfil_mudou_depois() -> R {
    let mut t = novo()?;
    let ana = t.na_rotina(&perfil("Ana"), segunda())?;
    let bia = t.na_rotina(&perfil("Bia"), segunda())?;
    t.outra()?;
    t.recusa(ana, segunda(), Impedimento::PerfilMudou)?;
    // de novo o mesmo: tirar a primeira tiraria a escolha de depois
    let de_novo = t.na_rotina(&perfil("Ana"), segunda())?;
    t.outra()?;
    t.recusa(ana, segunda(), Impedimento::PerfilMudou)?;
    t.desfazer(de_novo, segunda())?;
    t.desfazer(bia, segunda())?;
    assert_eq!(t.banco.estado().perfil.nome, "Ana");
    t.desfazer(ana, segunda())?;
    assert_eq!(t.banco.estado().perfil, Perfil::default());
    Ok(())
}

#[test]
fn desfaz_a_grade_do_meio() -> R {
    let mut t = novo()?;
    let celulas = [
        (Weekday::Tuesday, 1, FIS),
        (Weekday::Thursday, 0, QUI),
        (Weekday::Friday, 1, MAT),
    ];
    let mut lotes = Vec::new();
    for (dia, bloco, m) in celulas {
        let m = grade(&[(dia, bloco)], Conteudo::Materia(m));
        lotes.push(t.na_rotina(&m, segunda())?);
    }
    let mostra = |t: &Teste| celulas.map(|(dia, bloco, _)| t.na_tabela(dia, bloco));
    let com = |ids: [MateriaId; 3]| ids.map(|m| Some(Conteudo::Materia(m)));
    assert_eq!(mostra(&t), com([FIS, QUI, MAT]));
    let desfez = t.desfazer(lotes[1], segunda())?;
    assert_eq!(mostra(&t), com([FIS, MAT, MAT]));
    t.outra()?;
    t.desfazer(desfez, segunda())?;
    assert_eq!(mostra(&t), com([FIS, QUI, MAT]));
    Ok(())
}

#[test]
fn mudanca_igual_depois() -> R {
    let mut t = novo()?;
    let primeira = t.na_rotina(&terca_a_tarde(FIS), segunda())?;
    let do_meio = t.na_rotina(&terca_a_tarde(MAT), segunda())?;
    let ultima = t.na_rotina(&terca_a_tarde(FIS), segunda())?;
    t.outra()?;
    t.recusa(primeira, segunda(), Impedimento::GradeMudou)?;
    let mostra = |t: &Teste| t.na_tabela(Weekday::Tuesday, 1);
    t.desfazer(do_meio, segunda())?;
    assert_eq!(mostra(&t), Some(Conteudo::Materia(FIS)));
    t.desfazer(ultima, segunda())?;
    assert_eq!(mostra(&t), Some(Conteudo::Materia(FIS)));
    t.desfazer(primeira, segunda())?;
    assert_eq!(mostra(&t), Some(Conteudo::Materia(QUI)));
    Ok(())
}

/// A posição gravada anda quando outras entram ou saem: a que volta fica por baixo das mais novas.
#[test]
fn mudanca_volta_ao_lugar() -> R {
    let calendario = |m| Operacao::MudarGrade(livre(SABADO, Conteudo::Materia(m)));
    let mut t = novo()?;
    let a = t.gravar(vec![calendario(FIS)])?;
    let b = t.gravar(vec![calendario(QUI)])?;
    t.gravar(vec![calendario(MateriaId(4))])?;
    let certo = t.banco.estado().mudancas.clone();
    let sem_b = t.desfazer(b, segunda())?;
    let sem_a = t.desfazer(a, segunda())?;
    t.outra()?;
    t.desfazer(sem_b, segunda())?;
    assert_eq!(t.banco.estado().mudancas, certo[1..]);
    t.desfazer(sem_a, segunda())?;
    assert_eq!(t.banco.estado().mudancas, certo);

    // da Grade semanal, com outra da mesma célula gravada enquanto ela estava fora
    let mut t = novo()?;
    t.na_rotina(
        &grade(&[(Weekday::Friday, 0)], Conteudo::Revisao),
        segunda(),
    )?;
    let fisica = t.na_rotina(&terca_a_tarde(FIS), segunda())?;
    t.outra()?;
    let sem_fisica = t.desfazer(fisica, segunda())?;
    t.na_rotina(&terca_a_tarde(MAT), segunda())?;
    t.desfazer(sem_fisica, segunda())?;
    assert_eq!(
        t.na_tabela(Weekday::Tuesday, 1),
        Some(Conteudo::Materia(MAT))
    );
    Ok(())
}

/// Uma troca só de 19/1 fica entre duas sem fim da mesma célula: a Grade semanal grava Física em
/// dois pontos da lista, no mesmo lote. É uma célula só, e o Desfazer tira e devolve as duas.
#[test]
fn uma_celula_em_dois_pontos_da_lista() -> R {
    let [terca, com_fim, depois] = [d(2027, 1, 5), d(2027, 1, 19), d(2027, 2, 2)];
    let na_tarde = |desde, ate, conteudo| MudancaNaGrade::Celula {
        desde,
        ate,
        bloco: Linha(1),
        conteudo,
    };
    let fisica = |desde, posicao| Operacao::InserirMudancaNaGrade {
        mudanca: na_tarde(desde, Ate::Sempre, Conteudo::Materia(FIS)),
        posicao,
    };
    let uma_semana = na_tarde(com_fim, Ate::Dia(com_fim), Conteudo::Revisao);
    let bio = na_tarde(depois, Ate::Sempre, Conteudo::Materia(MateriaId(4)));
    // a segunda lista tem duas que começam no mesmo dia: Física entra duas vezes igual
    for listas in [
        vec![uma_semana.clone(), bio.clone()],
        vec![bio.clone(), uma_semana.clone(), bio.clone()],
    ] {
        let mut t = novo()?;
        for m in &listas {
            t.gravar(vec![Operacao::MudarGrade(m.clone())])?;
        }
        let antes = t.banco.estado().mudancas.clone();
        let mut ops = vec![fisica(terca, 0)];
        for (i, _) in listas.iter().enumerate().filter(|(_, m)| **m == bio) {
            let ja_postas = ops.len();
            ops.push(fisica(depois, u32::try_from(i + 1 + ja_postas)?));
        }
        let lote = t.gravar(ops)?;
        let com_fisica = t.banco.estado().mudancas.clone();
        let acao = Acao::MudouRotina {
            dia: Weekday::Tuesday,
            bloco: "Tarde".into(),
            conteudo: Conteudo::Materia(FIS),
            materia: Some("Física".into()),
        };
        assert_eq!(t.linha(lote, segunda())?.acao, acao);
        t.outra()?;
        // as inserções do próprio lote não são uma mudança de depois
        let saiu = t.desfazer(lote, segunda())?;
        assert_eq!(t.banco.estado().mudancas, antes);
        t.outra()?;
        let voltou = t.desfazer(saiu, segunda())?;
        assert_eq!(t.banco.estado().mudancas.len(), com_fisica.len());
        for (dia, fica) in [
            (terca, Conteudo::Materia(FIS)),
            (com_fim, Conteudo::Revisao),
            (d(2027, 1, 26), Conteudo::Materia(FIS)),
            (depois, Conteudo::Materia(FIS)),
        ] {
            // com duas de Biologia no mesmo dia, a troca com fim fica entre elas
            assert_eq!(na_tarde_de(&t, dia), Some(fica), "{dia}");
        }
        t.outra()?;
        t.desfazer(voltou, segunda())?;
        assert_eq!(t.banco.estado().mudancas, antes);
        // a mesma escolha feita de novo, com outro começo, é uma mudança de depois
        t.banco.desfazer()?;
        t.na_rotina(&terca_a_tarde(MAT), segunda())?;
        t.gravar(vec![Operacao::InserirMudancaNaGrade {
            mudanca: na_tarde(d(2027, 1, 12), Ate::Sempre, Conteudo::Materia(FIS)),
            posicao: 99,
        }])?;
        t.outra()?;
        t.recusa(lote, segunda(), Impedimento::GradeMudou)?;
    }
    Ok(())
}

/// Já era Física de 2/2 em diante: a Grade semanal põe uma só, antes dela na lista. Desfeita e
/// refeita, ela volta para lá, e a troca só de 19/1 continua por cima.
#[test]
fn volta_por_baixo_da_que_comeca_depois() -> R {
    let [com_fim, depois] = [d(2027, 1, 19), d(2027, 2, 2)];
    let na_tarde = |desde, ate, conteudo| MudancaNaGrade::Celula {
        desde,
        ate,
        bloco: Linha(1),
        conteudo,
    };
    let fisica = |desde| na_tarde(desde, Ate::Sempre, Conteudo::Materia(FIS));
    let mut t = novo()?;
    let uma_semana = na_tarde(com_fim, Ate::Dia(com_fim), Conteudo::Revisao);
    for m in [uma_semana, fisica(depois)] {
        t.gravar(vec![Operacao::MudarGrade(m)])?;
    }
    let lote = t.gravar(vec![Operacao::InserirMudancaNaGrade {
        mudanca: fisica(d(2027, 1, 5)),
        posicao: 0,
    }])?;
    let com_fisica = t.banco.estado().mudancas.clone();
    t.outra()?;
    let saiu = t.desfazer(lote, segunda())?;
    t.outra()?;
    t.desfazer(saiu, segunda())?;
    assert_eq!(t.banco.estado().mudancas, com_fisica);
    assert_eq!(na_tarde_de(&t, com_fim), Some(Conteudo::Revisao));
    Ok(())
}

/// A Grade semanal mais nova tem uma entrada antes e outra depois do lugar da que volta: basta a de
/// depois para vencer, e a que volta não vai para baixo do que já era mais velho que ela.
#[test]
fn volta_entre_duas_entradas_da_grade_semanal() -> R {
    let livre = |desde| MudancaNaGrade::Celula {
        desde,
        ate: Ate::Sempre,
        bloco: Linha(1),
        conteudo: Conteudo::Livre,
    };
    let na_semana = |segunda, quarta| MudancaNaGrade::Troca {
        desde: segunda,
        ate: Ate::Dia(quarta),
        a: Weekday::Monday,
        b: Weekday::Wednesday,
    };
    let quimica = |desde| MudancaNaGrade::Celula {
        desde,
        ate: Ate::Sempre,
        bloco: Linha(1),
        conteudo: Conteudo::Materia(QUI),
    };
    let mut t = novo()?;
    t.gravar(vec![Operacao::MudarGrade(na_semana(
        d(2027, 1, 11),
        d(2027, 1, 13),
    ))])?;
    let volta = t.gravar(vec![Operacao::MudarGrade(quimica(d(2027, 1, 18)))])?;
    t.outra()?;
    let saiu = t.desfazer(volta, segunda())?;
    for m in [
        na_semana(d(2027, 1, 18), d(2027, 1, 20)),
        quimica(d(2027, 1, 11)),
    ] {
        t.gravar(vec![Operacao::MudarGrade(m)])?;
    }
    let entra = |desde, posicao| Operacao::InserirMudancaNaGrade {
        mudanca: livre(desde),
        posicao,
    };
    t.gravar(vec![entra(d(2027, 1, 4), 0), entra(d(2027, 1, 11), 4)])?;
    t.outra()?;
    t.desfazer(saiu, segunda())?;
    assert_eq!(
        t.banco.estado().mudancas,
        [
            livre(d(2027, 1, 4)),
            na_semana(d(2027, 1, 11), d(2027, 1, 13)),
            quimica(d(2027, 1, 18)),
            na_semana(d(2027, 1, 18), d(2027, 1, 20)),
            quimica(d(2027, 1, 11)),
            livre(d(2027, 1, 11)),
        ]
    );
    Ok(())
}

/// Em três células de dois dias, conta os dias.
#[test]
fn pos_na_grade_conta_dias() -> R {
    let mut t = novo()?;
    let celulas = [
        (Weekday::Monday, 1),
        (Weekday::Monday, 2),
        (Weekday::Friday, 1),
    ];
    let lote = t.na_rotina(&grade(&celulas, Conteudo::Revisao), segunda())?;
    let acao = Acao::PosNaGrade {
        conteudo: Conteudo::Revisao,
        materia: None,
        dias: 2,
    };
    assert_eq!(t.linha(lote, segunda())?.acao, acao);
    Ok(())
}

/// O que o Calendário mostra na tarde do dia.
fn na_tarde_de(t: &Teste, dia: Date) -> Option<Conteudo> {
    let semana = semana::semana(t.banco.estado(), dia, segunda());
    let mut dias = semana.dias.into_iter();
    let celulas = dias.find(|x| x.dia == dia)?.celulas;
    let mut celulas = celulas.into_iter();
    celulas.find(|c| c.bloco == 1).map(|c| c.conteudo)
}

/// Uma troca só desta semana sai e volta: a da Grade semanal, feita nesse meio-tempo, fica por
/// baixo dela, como ficaria sem o vai e volta.
#[test]
fn troca_com_fim_volta_por_cima() -> R {
    let terca = segunda().tomorrow()?.date();
    let mut t = novo()?;
    t.na_rotina(&terca_a_tarde(MAT), segunda())?;
    let so_esta = t.banco.aplicar_montando(Autor::Pessoa, |p| {
        let m = MudancaNaSemana::Troca {
            troca: Troca::Celula {
                dia: terca,
                bloco: 1,
                conteudo: Conteudo::Revisao,
            },
            alcance: Alcance::SoEstaSemana,
        };
        semana::operacoes(p, &m, segunda())
    })?;
    t.outra()?;
    let saiu = t.desfazer(so_esta, segunda())?;
    t.na_rotina(&terca_a_tarde(FIS), segunda())?;
    assert_eq!(na_tarde_de(&t, terca), Some(Conteudo::Materia(FIS)));
    t.desfazer(saiu, segunda())?;
    assert_eq!(na_tarde_de(&t, terca), Some(Conteudo::Revisao));
    assert_eq!(
        t.na_tabela(Weekday::Tuesday, 1),
        Some(Conteudo::Materia(FIS))
    );
    Ok(())
}

/// Nada aberto de matéria apagada aparece de `hoje` em diante.
fn sem_apagada_aberta(p: &Plano, hoje: Date) -> bool {
    let apagada = |t: &Tarefa| {
        p.materias.iter().any(|(id, m)| {
            m.apagada.is_some()
                && p.filas
                    .get(id)
                    .into_iter()
                    .flatten()
                    .any(|a| a.id == t.assunto)
        })
    };
    let feita = |t: &Tarefa| {
        let mut feitas = p.feitas.iter();
        feitas.any(|f| (f.tarefa.assunto, f.tarefa.parte) == (t.assunto, t.parte))
    };
    let tarefas = motor::encaixar(p, hoje).tarefas;
    !tarefas.iter().any(|t| apagada(t) && !feita(t))
}

/// Uma ação sorteada; os números escolhem entre o que existe na hora.
#[derive(Debug, Clone)]
enum Passo {
    Inserir(u8, u8),
    Importar(u8, u8),
    Mover(u8, u8),
    Editar(u8, u8),
    Apagar(u8),
    Trocar(u8, u8),
    Tipo(u8, u8),
    Celula(u8, u8),
    Dias(u8, u8),
    /// Uma troca que começa de uma a quatro semanas adiante, quase sempre sem fim: a Grade semanal
    /// entra antes e depois dela na lista.
    Adiante(u8, u8),
    Marcar,
    Desmarcar(u8),
    Prender(u8, u8),
    /// Passam horas; se o dia vira, o "Ficou de ontem" é respondido.
    Tempo(u8),
    /// Um bloco de hoje troca de matéria, passam horas, a próxima é feita e a fila anda: a feita
    /// atrasada acaba presa no bloco de origem (D3). Solto, o sorteio quase nunca chega lá.
    Atrasar(u8, u8),
    Desfazer(u8),
    /// "Estudar neste dia": o dia livre e o que vai em cada bloco dele.
    Estudar(u8, u8, u8),
    Perfil(u8),
    CriarMateria(u8),
    EditarMateria(u8, u8),
    ApagarMateria(u8),
    /// De uma a três células da Grade semanal.
    Grade(u8, u8, u8),
    /// Cria, edita, apaga, conclui ou desmarca um lembrete, ou mexe numa categoria.
    Lembrete(u8, u8, u8),
}

fn passo() -> impl Strategy<Value = Passo> {
    let n = || any::<u8>();
    prop_oneof![
        2 => (n(), n()).prop_map(|(a, b)| Passo::Inserir(a, b)),
        1 => (n(), n()).prop_map(|(a, b)| Passo::Importar(a, b)),
        3 => (n(), n()).prop_map(|(a, b)| Passo::Mover(a, b)),
        2 => (n(), n()).prop_map(|(a, b)| Passo::Editar(a, b)),
        2 => n().prop_map(Passo::Apagar),
        1 => (n(), n()).prop_map(|(a, b)| Passo::Trocar(a, b)),
        2 => (n(), n()).prop_map(|(a, b)| Passo::Tipo(a, b)),
        2 => (n(), n()).prop_map(|(a, b)| Passo::Celula(a, b)),
        1 => (n(), n()).prop_map(|(a, b)| Passo::Dias(a, b)),
        2 => (n(), n()).prop_map(|(a, b)| Passo::Adiante(a, b)),
        3 => Just(Passo::Marcar),
        1 => n().prop_map(Passo::Desmarcar),
        2 => (n(), n()).prop_map(|(a, b)| Passo::Prender(a, b)),
        2 => n().prop_map(Passo::Tempo),
        1 => (n(), n()).prop_map(|(a, b)| Passo::Atrasar(a, b)),
        4 => n().prop_map(Passo::Desfazer),
        6 => (n(), n(), n()).prop_map(|(a, b, c)| Passo::Estudar(a, b, c)),
        6 => da_rotina(),
        6 => (n(), n(), n()).prop_map(|(a, b, c)| Passo::Lembrete(a, b, c)),
    ]
}

fn da_rotina() -> impl Strategy<Value = Passo> {
    let n = || any::<u8>();
    prop_oneof![
        1 => n().prop_map(Passo::Perfil),
        1 => n().prop_map(Passo::CriarMateria),
        1 => (n(), n()).prop_map(|(a, b)| Passo::EditarMateria(a, b)),
        2 => n().prop_map(Passo::ApagarMateria),
        4 => (n(), n(), n()).prop_map(|(a, b, c)| Passo::Grade(a, b, c)),
    ]
}

fn escolher<T: Clone>(de: &[T], n: u8) -> Option<T> {
    (!de.is_empty()).then(|| de[usize::from(n) % de.len()].clone())
}

fn ativas(p: &Plano) -> Vec<MateriaId> {
    p.materias_ativas().map(|(id, _)| id).collect()
}

/// Os assuntos sem parte feita das matérias que a pessoa ainda vê.
fn soltos(p: &Plano) -> Vec<Assunto> {
    let com_feita = |id: AssuntoId| p.feitas.iter().any(|f| f.tarefa.assunto == id);
    let ativas = ativas(p);
    let todos = p.filas.values().flatten();
    todos
        .filter(|a| !com_feita(a.id) && ativas.contains(&a.materia))
        .cloned()
        .collect()
}

/// A mudança da rotina do passo. Poucos nomes, para repetirem.
fn mudanca_na_rotina(p: &Plano, passo: &Passo) -> Option<MudancaNaRotina> {
    let nome = |n: u8| escolher(&["Física", "Química", "Redação", "Lógica"], n);
    Some(match *passo {
        Passo::Perfil(n) => perfil(escolher(&["", "Ana", "Bia"], n)?),
        Passo::CriarMateria(n) => criar(nome(n)?),
        Passo::EditarMateria(a, n) => editar(escolher(&ativas(p), a)?, nome(n)?),
        Passo::ApagarMateria(a) => MudancaNaRotina::ApagarMateria {
            id: escolher(&ativas(p), a)?,
        },
        Passo::Grade(a, b, c) => {
            let celulas = (0..=usize::from(b % 4 / 2 * (b % 3)))
                .map(|i| {
                    let dia = i8::try_from((usize::from(a) + i) % 6)?;
                    Ok((Weekday::from_monday_zero_offset(dia)?, b / 16 % 3))
                })
                .collect::<Result<Vec<_>, Box<dyn Error>>>();
            let conteudo = match c % 8 {
                0 => Conteudo::Livre,
                1 => Conteudo::AtividadeFixa("Treino".into()),
                _ => Conteudo::Materia(escolher(&ativas(p), c / 8)?),
            };
            grade(&celulas.ok()?, conteudo)
        }
        _ => return None,
    })
}

/// A mudança na fila do passo; `None` se não há o que mudar.
fn mudanca_na_fila(p: &Plano, passo: &Passo) -> Option<MudancaNaFila> {
    let livres = soltos(p);
    let materias = ativas(p);
    let lugar = |m: MateriaId, n: u8| match n % 4 {
        0 => Lugar::Comeco,
        1 => Lugar::Fim,
        // um concluído é recusado, e tudo bem
        _ => {
            let fila = p.filas.get(&m).map_or(&[][..], Vec::as_slice);
            escolher(fila, n / 4).map_or(Lugar::Fim, |a| Lugar::DepoisDe(a.id))
        }
    };
    Some(match *passo {
        Passo::Inserir(m, n) => {
            let materia = escolher(&materias, m)?;
            let nome = format!("novo {} {n}", operacoes::proximo_assunto(p).0);
            MudancaNaFila::Criar {
                dados: dados(&novo_assunto(0, materia, &nome)),
                lugar: lugar(materia, n),
            }
        }
        Passo::Importar(m, n) => {
            let materia = escolher(&materias, m)?;
            MudancaNaFila::Importar {
                materia,
                texto: format!("lista {n} a\nlista {n} b"),
                blocos: n % 2 + 1,
                lugar: lugar(materia, n),
            }
        }
        Passo::Mover(a, n) => {
            let a = escolher(&livres, a)?;
            MudancaNaFila::Mover {
                assunto: a.id,
                lugar: lugar(a.materia, n),
            }
        }
        Passo::Editar(a, n) => {
            let todos: Vec<Assunto> = p.filas.values().flatten().cloned().collect();
            let mut a = escolher(&todos, a)?;
            a.nome = format!("editado {n}");
            a.blocos = n % 3 + 1;
            MudancaNaFila::Editar {
                assunto: a.id,
                lugar: (n % 5 == 0).then(|| lugar(a.materia, n / 5)),
                dados: dados(&a),
            }
        }
        Passo::Trocar(a, m) => {
            let mut a = escolher(&livres, a)?;
            a.materia = escolher(&materias, m).filter(|m| *m != a.materia)?;
            MudancaNaFila::Editar {
                assunto: a.id,
                lugar: (m % 2 == 0).then(|| lugar(a.materia, m / 2)),
                dados: dados(&a),
            }
        }
        Passo::Apagar(a) => MudancaNaFila::Apagar {
            // o último é o que libera o número
            assunto: if a % 2 == 0 {
                livres.iter().map(|a| a.id).max()?
            } else {
                escolher(&livres, a)?.id
            },
        },
        _ => return None,
    })
}

/// A janela "Estudar neste dia" de um dia livre das próximas duas semanas.
struct Janela<'a> {
    p: &'a Plano,
    dia: Date,
    agora: DateTime,
}

impl Janela<'_> {
    fn ler(&self, escolhas: &[Escolha]) -> DiaLivre {
        let lido = dia_livre::ler(self.p, self.dia, escolhas, self.agora);
        lido.unwrap_or_else(|e| panic!("{e:?} em {escolhas:?}"))
    }

    fn mudar(
        &self,
        escolhas: &[Escolha],
    ) -> Result<(Vec<Operacao>, Vec<fila::EfeitoNaFila>), Erro> {
        dia_livre::mudar(self.p, self.dia, escolhas, self.agora)
    }

    /// Bloco a bloco: deixar como está, esvaziar ou pôr um dos assuntos oferecidos.
    fn sortear(&self, b: u8, c: u8) -> Vec<Escolha> {
        let mut escolhas = Vec::new();
        for bloco in 0..3u8 {
            let n = b
                .wrapping_mul(31)
                .wrapping_add(c.rotate_left(u32::from(bloco) * 3));
            let d = self.ler(&escolhas);
            if d.blocos[usize::from(bloco)].estado != EstadoDoBloco::Aberto || n.is_multiple_of(4) {
                continue;
            }
            let ofertas: Vec<_> = d.materias.iter().flat_map(|m| &m.assuntos).collect();
            let assunto = escolher(&ofertas, n / 4).filter(|_| n % 4 > 1);
            escolhas.push(Escolha {
                bloco,
                assunto: assunto.map(|x| x.assunto),
            });
        }
        escolhas
    }

    /// O plano em que as tarefas que as escolhas mexeram já voltaram para a fila: tirar é vontade
    /// da pessoa. `None` se nenhuma estava no dia.
    fn sem_as_tiradas(&self, escolhas: &[Escolha]) -> Option<Result<Plano, Erro>> {
        let d = self.ler(&[]);
        let cheio = |e: &&Escolha| !d.blocos[usize::from(e.bloco)].tarefas.is_empty();
        let vazias: Vec<Escolha> = escolhas
            .iter()
            .filter(cheio)
            .map(|e| Escolha {
                assunto: None,
                ..*e
            })
            .collect();
        (!vazias.is_empty()).then(|| Ok(com_lote(self.p, &self.mudar(&vazias)?.0)))
    }

    /// Nenhuma matéria termina mais tarde e nenhuma outra tarefa vai para depois. A matéria de uma
    /// tarefa tirada pode terminar no próprio dia, se ela voltou para ele.
    fn ninguem_vai_para_depois(&self, antes: &Plano, depois: &Plano, tirou: bool) {
        let [era, ficou] = [antes, depois].map(|p| motor::encaixar(p, self.agora.date()));
        for (m, d) in &era.previsao {
            let termina = ficou.previsao.get(m);
            assert!(
                termina.is_some_and(|f| f <= d || (tirou && *f == self.dia)),
                "a matéria {m:?} ia até {d} e vai até {termina:?}"
            );
        }
        // na semana de dois dias trocados, a fila segue a ordem de antes da troca
        let trocada = |d: Date| {
            let fim = d.saturating_add(jiff::Span::new().days(6));
            let mut mudancas = self.p.mudancas.iter();
            mudancas.any(|m| matches!(m, MudancaNaGrade::Troca { desde, .. } if *desde <= fim))
        };
        for t in &era.tarefas {
            let mut tarefas = ficou.tarefas.iter();
            let x = tarefas.find(|x| (x.assunto, x.parte) == (t.assunto, t.parte));
            let x = x.unwrap_or_else(|| panic!("sumiu {t:?}"));
            // a que já estava no dia pode mudar de bloco (regra 2)
            let nele = t.dia == self.dia && x.dia == self.dia;
            let fora = nele || trocada(t.dia) || trocada(x.dia) || (tirou && x.dia == self.dia);
            assert!(
                fora || (x.dia, x.bloco) <= (t.dia, t.bloco),
                "{t:?} foi para {x:?}"
            );
        }
    }

    /// A tarefa tirada do bloco continua na lista, e devolvê-la não muda nada.
    fn a_tirada_continua(&self) {
        for (bloco, b) in (0..).zip(self.ler(&[]).blocos) {
            let Some(t) = b.tarefas.first() else { continue };
            if b.estado != EstadoDoBloco::Aberto {
                continue;
            }
            let com = |assunto| self.ler(&[Escolha { bloco, assunto }]);
            let sem = com(None);
            let mut ofertas = sem.materias.iter().flat_map(|m| &m.assuntos);
            assert!(ofertas.any(|a| a.assunto == t.assunto), "sumiu {t:?}");
            assert!(!com(Some(t.assunto)).muda, "devolver {t:?} mudou");
        }
    }

    /// Escolhas quaisquer, oferecidas ou não: ler nunca falha, e o que sobra delas é o que se grava.
    fn tolera_qualquer(&self, n: u8) {
        let todos: Vec<AssuntoId> = self.p.filas.values().flatten().map(|a| a.id).collect();
        let mut escolhas: Vec<Escolha> = (0..3u8)
            .map(|bloco| Escolha {
                bloco,
                assunto: escolher(&todos, n.wrapping_add(bloco * 7)),
            })
            .collect();
        let d = self.ler(&escolhas);
        escolhas.retain(|e| !d.cairam.contains(&e.bloco));
        match self.mudar(&escolhas) {
            Ok((_, efeitos)) => assert_eq!(efeitos, d.efeitos),
            Err(Erro::LoteVazio) => assert!(!d.muda),
            Err(Erro::OntemSemResposta) => assert!(d.ontem_sem_resposta),
            Err(e) => panic!("sobrou {e:?} em {escolhas:?}"),
        }
    }
}

fn com_lote(p: &Plano, ops: &[Operacao]) -> Plano {
    let mut depois = p.clone();
    for op in ops {
        let foi = op.validar(&depois).and_then(|()| op.aplicar(&mut depois));
        foi.unwrap_or_else(|e| panic!("{e:?} em {op:?}"));
    }
    depois
}

/// O lote de "Estudar neste dia", já conferido.
fn estudar(p: &Plano, sorte: [u8; 3], agora: DateTime) -> Option<Vec<Operacao>> {
    let [qual_dia, blocos, assuntos] = sorte;
    let dias: Vec<Date> = (0..14)
        .map(|n| agora.date().saturating_add(jiff::Span::new().days(n)))
        .filter(|d| dia_livre::ler(p, *d, &[], agora).is_ok())
        .collect();
    let dia = escolher(&dias, qual_dia)?;
    let janela = Janela { p, dia, agora };
    assert!(!janela.ler(&[]).muda, "abrir já muda {dia}");
    janela.a_tirada_continua();
    janela.tolera_qualquer(assuntos);

    let mut escolhas = janela.sortear(blocos, assuntos);
    // a oferecida só cai se a pessoa devolveu ao dia uma que tinha tirado dele (D5)
    let cairam = janela.ler(&escolhas).cairam;
    let do_dia: Vec<(u8, AssuntoId)> = (0..)
        .zip(janela.ler(&[]).blocos)
        .flat_map(|(bloco, b)| b.tarefas.into_iter().map(move |t| (bloco, t.assunto)))
        .collect();
    let escolheu = |bloco: u8| escolhas.iter().find(|e| e.bloco == bloco);
    // saiu do bloco dela e voltou em outro
    let devolveu = |e: &Escolha| {
        do_dia.iter().any(|(era, a)| {
            *era != e.bloco
                && e.assunto == Some(*a)
                && escolheu(*era).is_some_and(|x| x.assunto != Some(*a))
        })
    };
    assert!(
        cairam.is_empty() || escolhas.iter().any(devolveu),
        "{cairam:?} de {escolhas:?}"
    );
    escolhas.retain(|e| !cairam.contains(&e.bloco));
    let (ops, efeitos) = match janela.mudar(&escolhas) {
        Ok(x) => x,
        Err(Erro::LoteVazio | Erro::OntemSemResposta) => return None,
        Err(e) => panic!("{e:?} em {escolhas:?}"),
    };
    let depois = com_lote(p, &ops);
    let mostrado = janela.ler(&escolhas);
    assert_eq!(mostrado.efeitos, efeitos);
    let no_dia = |d: &DiaLivre| -> Vec<Vec<(AssuntoId, u8)>> {
        let blocos = d.blocos.iter().map(|b| b.tarefas.iter());
        blocos
            .map(|t| t.map(|t| (t.assunto, t.parte)).collect())
            .collect()
    };
    let gravado = Janela {
        p: &depois,
        ..janela
    }
    .ler(&[]);
    assert_eq!(no_dia(&mostrado), no_dia(&gravado), "o dia");
    match janela.sem_as_tiradas(&escolhas) {
        None => janela.ninguem_vai_para_depois(p, &depois, false),
        Some(Ok(sem)) => janela.ninguem_vai_para_depois(&sem, &depois, true),
        // só tirar mexeria no "Ficou de ontem": não há com o que comparar
        Some(Err(_)) => {}
    }
    Some(ops)
}

/// As operações do passo, como o app as montaria; `None` se não há o que fazer.
fn operacoes_do_passo(p: &Plano, passo: &Passo, agora: DateTime) -> Option<Vec<Operacao>> {
    let hoje = agora.date();
    let dia = |n: u8| hoje.saturating_add(jiff::Span::new().days(i64::from(n % 6)));
    let materias = ativas(p);
    let na_semana = |m: &MudancaNaSemana| semana::mudar(p, m, agora).ok().map(|(ops, _)| ops);
    match *passo {
        Passo::Tipo(n, t) => na_semana(&MudancaNaSemana::TipoDoDia {
            dia: dia(n),
            tipo: escolher(&[TipoDia::Normal, TipoDia::Folga, TipoDia::Simulado], t)?,
        }),
        Passo::Celula(n, c) => na_semana(&MudancaNaSemana::Troca {
            troca: Troca::Celula {
                dia: dia(n),
                bloco: c % 3,
                conteudo: if c % 5 == 0 {
                    Conteudo::Livre
                } else {
                    Conteudo::Materia(escolher(&materias, c)?)
                },
            },
            // `n / 6`: com `n % 2`, hoje só teria um dos dois
            alcance: if n / 6 % 2 == 0 {
                Alcance::SoEstaSemana
            } else {
                Alcance::DaquiPraFrente
            },
        }),
        Passo::Dias(a, b) => na_semana(&MudancaNaSemana::Troca {
            troca: Troca::Dias {
                a: dia(a),
                b: dia(b),
            },
            alcance: Alcance::SoEstaSemana,
        }),
        // só dois dias da semana, para caírem nas mesmas células
        Passo::Adiante(n, c) => {
            let quando = |dias: u8| {
                let semanas = i64::from(1 + n / 2 % 4);
                dia(n % 2 + dias).saturating_add(jiff::Span::new().weeks(semanas))
            };
            na_semana(&MudancaNaSemana::Troca {
                troca: if n / 24 % 5 == 0 {
                    Troca::Dias {
                        a: quando(0),
                        b: quando(1 + c % 4),
                    }
                } else {
                    Troca::Celula {
                        dia: quando(0),
                        bloco: c % 3,
                        conteudo: Conteudo::Materia(escolher(&materias, c / 3)?),
                    }
                },
                alcance: if n / 8 % 3 == 0 {
                    Alcance::SoEstaSemana
                } else {
                    Alcance::DaquiPraFrente
                },
            })
        }
        Passo::Estudar(a, b, c) => estudar(p, [a, b, c], agora),
        Passo::Lembrete(a, b, c) => com_lembrete(p, [a, b, c], hoje),
        // como no Hoje: a Atrasada é marcada no bloco em que aparece, e não no de origem
        Passo::Marcar => {
            let blocos = motor::hoje(p, agora).blocos;
            let mut tarefas = blocos.iter().flat_map(|b| &b.tarefas);
            let t = tarefas.find(|t| !t.feita)?;
            let t = Tarefa {
                dia: hoje,
                bloco: t.bloco,
                assunto: t.assunto,
                parte: t.parte,
            };
            Some(operacoes::marcar_feita(p, t, agora))
        }
        Passo::Desmarcar(n) => {
            let de_hoje: Vec<Tarefa> = p
                .feitas
                .iter()
                .map(|f| f.tarefa)
                .filter(|t| t.dia == hoje)
                .collect();
            Some(operacoes::desmarcar_feita(p, escolher(&de_hoje, n)?, agora))
        }
        Passo::Prender(a, n) => {
            let a = escolher(&soltos(p), a)?;
            Some(operacoes::prender_no_bloco(
                p,
                Tarefa {
                    dia: dia(n),
                    // `n / 36`: só com `n % 3`, cada dia teria sempre o mesmo bloco
                    bloco: (n % 3 + n / 36) % 3,
                    assunto: a.id,
                    parte: n / 6 % a.blocos + 1,
                },
            ))
        }
        _ => {
            if let Some(m) = mudanca_na_rotina(p, passo) {
                return rotina::mudar(p, &m, agora).ok().map(|(ops, _)| ops);
            }
            let m = mudanca_na_fila(p, passo)?;
            fila::mudar(p, &m, agora).ok().map(|(ops, _)| ops)
        }
    }
}

/// As abertas dos blocos de hoje que já começaram, no bloco para o qual foram planejadas: a
/// Atrasada presa aparece no de origem.
fn nos_comecados(p: &Plano, agora: DateTime) -> Vec<(u8, AssuntoId, u8)> {
    motor::encaixar(p, agora.date())
        .tarefas
        .into_iter()
        .filter(|t| t.dia == agora.date() && !p.esta_feita(t))
        .filter(|t| {
            let blocos = sorteado::rotina_em(p, t.dia).map(|r| r.blocos);
            blocos.is_ok_and(|b| b[usize::from(t.bloco)].bloco.inicio <= agora.time())
        })
        .map(|t| (t.bloco, t.assunto, t.parte))
        .collect()
}

/// As operações do lote, lidas do banco.
fn gravadas(t: &Teste, lote: u64) -> Result<Vec<Operacao>, Box<dyn Error>> {
    let c = rusqlite::Connection::open(t.pasta.join("bosco.db"))?;
    let mut q = c.prepare("SELECT dados FROM operacao WHERE lote = ?1 ORDER BY id")?;
    let linhas = q.query_map([i64::try_from(lote)?], |l| l.get::<_, String>(0))?;
    linhas.map(|l| Ok(serde_json::from_str(&l?)?)).collect()
}

/// O que não pode acontecer depois de um desfazer, seja qual for a linha.
fn coerente(p: &Plano) -> R {
    let assunto = |id: AssuntoId| p.filas.values().flatten().find(|a| a.id == id);
    for a in &p.agendadas {
        let existe = assunto(a.assunto).is_some_and(|x| (1..=x.blocos).contains(&a.parte));
        if !existe {
            return Err(format!("presa órfã: {a:?}").into());
        }
    }
    for t in p.feitas.iter().map(|f| f.tarefa) {
        if assunto(t.assunto).is_none_or(|x| t.parte > x.blocos) {
            return Err(format!("feita órfã: {t:?}").into());
        }
    }
    let ids: std::collections::BTreeSet<_> = p.filas.values().flatten().map(|a| a.id).collect();
    if ids.len() != p.filas.values().flatten().count() {
        return Err("número repetido".into());
    }
    for (id, l) in &p.lembretes {
        let materia = l.materia.is_none_or(|m| p.materias.contains_key(&m));
        if !materia || categoria_do(l).is_some_and(|c| !p.categorias.contains_key(&c)) {
            return Err(format!("lembrete órfão: {id:?} {l:?}").into());
        }
    }
    let mut feitos = p.lembretes_feitos.iter();
    if feitos.any(|f| !p.lembretes.contains_key(&f.lembrete)) {
        return Err("vez feita órfã".into());
    }
    Ok(())
}

/// O lote põe, move, edita ou tira o assunto.
fn mexe(ops: &[Operacao], id: AssuntoId) -> bool {
    ops.iter().any(|op| match op {
        Operacao::InserirAssunto { assunto: a, .. } | Operacao::DefinirAssunto(a) => a.id == id,
        Operacao::RemoverAssunto(x) | Operacao::MoverAssunto { assunto: x, .. } => *x == id,
        _ => false,
    })
}

/// O lote marca ou desmarca a parte; os blocos podem ter mudado depois, e com eles a posição.
fn da_linha(ops: &[Operacao], assunto: AssuntoId, parte: u8) -> bool {
    ops.iter().any(|op| {
        matches!(op, Operacao::MarcarFeita(x) | Operacao::DesmarcarFeita(x)
            if (x.tarefa.assunto, x.tarefa.parte) == (assunto, parte))
    })
}

fn muda_o_plano(ops: &[Operacao]) -> bool {
    let muda = |op: &Operacao| {
        matches!(
            op,
            Operacao::DefinirRotinas(_) | Operacao::DefinirDatas { .. }
        )
    };
    ops.iter().any(muda)
}

/// O que vale com os blocos e as datas mudando: nenhuma tarefa sem bloco; os dias que passaram ficam
/// como foram; e nenhuma feita muda de linha nem de minutos, fora a que a linha marcou ou desmarcou.
fn dias_ficam(ops: &[Operacao], antes: &Plano, depois: &Plano, agora: DateTime) -> R {
    let hoje = agora.date();
    sorteado::vale(depois, hoje)?;
    let [era, ficou] = [antes, depois].map(|p| sorteado::fotos(p, hoje));
    let (era, ficou) = (era?, ficou?);
    let do_plano = muda_o_plano(ops);
    for (dia, mut foto) in era {
        // adiado o início, os dias de antes dele saem
        let Some(outra) = ficou.get(&dia) else {
            assert!(antes.inicio > hoje || depois.inicio > hoje, "{dia} saiu");
            continue;
        };
        let mut feitas = outra.feitas.clone();
        if !do_plano {
            feitas.retain(|f| !da_linha(ops, f.1, f.2));
            foto.feitas.retain(|f| !da_linha(ops, f.1, f.2));
        }
        assert_eq!(feitas, foto.feitas, "as feitas de {dia}");
        let atividade = |op: &Operacao| {
            matches!(
                op,
                Operacao::MarcarAtividade(_) | Operacao::DesmarcarAtividade(_)
            )
        };
        if do_plano || !ops.iter().any(atividade) {
            assert_eq!(outra.atividades, foto.atividades, "as atividades de {dia}");
        }
        if (antes.inicio..=hoje).contains(&dia) {
            // a célula de um dia que passou não aparece, e volta com a troca da grade ou a matéria
            let mut blocos = outra.blocos.clone();
            if !do_plano || dia == hoje {
                for (nova, velha) in blocos.iter_mut().zip(&foto.blocos) {
                    nova.3 = velha.3.clone();
                }
            }
            assert_eq!(blocos, foto.blocos, "os blocos de {dia}");
            assert!(
                !do_plano || dia == hoje || outra.de_estudo == foto.de_estudo,
                "{dia}"
            );
        }
    }
    Ok(())
}

/// Desfeita a mudança dos blocos ou das datas, só isso volta: a fila, as matérias e a grade ficam,
/// fora o "até o fim da fase" e o que só vale hoje.
fn so_o_plano_mudou(ops: &[Operacao], antes: &Plano, depois: &Plano, hoje: Date) {
    assert_eq!(depois.filas, antes.filas);
    assert_eq!(depois.materias, antes.materias);
    assert_eq!(depois.perfil, antes.perfil);
    assert_eq!(depois.dias_completos, antes.dias_completos);
    if blocos_e_dias(ops) {
        let datas = |p: &Plano| (p.nome.clone(), p.inicio, p.limite, p.fases.clone());
        assert_eq!(datas(depois), datas(antes));
        assert_eq!(depois.dias_especiais, antes.dias_especiais);
    } else {
        assert_eq!(depois.rotinas, antes.rotinas);
    }
    let grade = |p: &Plano| -> Vec<MudancaNaGrade> {
        let mut mudancas = p.mudancas.clone();
        mudancas.retain(|m| {
            !matches!(m, MudancaNaGrade::Celula { desde, ate: Ate::Dia(fim), .. }
                if (*desde, *fim) == (hoje, hoje))
        });
        for m in &mut mudancas {
            let (MudancaNaGrade::Celula { ate, .. } | MudancaNaGrade::Troca { ate, .. }) = m;
            if !blocos_e_dias(ops) {
                *ate = Ate::Sempre;
            }
        }
        mudancas
    };
    assert_eq!(grade(depois), grade(antes), "a grade");
}

fn blocos_e_dias(ops: &[Operacao]) -> bool {
    ops.iter()
        .any(|op| matches!(op, Operacao::DefinirRotinas(_)))
}

/// As feitas, a fila, a grade e os dias que não são do lote ficam iguais.
fn so_ela_mudou(ops: &[Operacao], antes: &Plano, depois: &Plano, hoje: Date) {
    let feitas = |p: &Plano| -> Vec<Feita> {
        p.feitas
            .iter()
            .filter(|f| !da_linha(ops, f.tarefa.assunto, f.tarefa.parte))
            .copied()
            .collect()
    };
    assert_eq!(feitas(depois), feitas(antes), "as outras feitas");
    let outros = |p: &Plano, de: &Plano| -> Vec<Assunto> {
        let existe = |id| de.filas.values().flatten().any(|a| a.id == id);
        p.filas
            .values()
            .flatten()
            .filter(|a| !mexe(ops, a.id) && existe(a.id))
            .cloned()
            .collect()
    };
    assert_eq!(outros(depois, antes), outros(antes, antes), "a fila");
    let grade = |p: &Plano| -> Vec<MudancaNaGrade> {
        let da_linha = |m: &MudancaNaGrade| {
            ops.iter().any(|op| {
                matches!(op, Operacao::MudarGrade(x)
                    | Operacao::DesfazerMudancaNaGrade(x)
                    | Operacao::InserirMudancaNaGrade { mudanca: x, .. } if x == m)
            })
        };
        p.mudancas
            .iter()
            .filter(|m| !da_linha(m))
            .cloned()
            .collect()
    };
    let (era, mut ficou) = (grade(antes), grade(depois));
    // no fim, só as que seguram um bloco de hoje já começado, mesmo iguais a uma de antes
    let seguram = ficou.split_off(era.len().min(ficou.len()));
    assert_eq!(ficou, era, "a grade");
    let so_hoje = |m: &MudancaNaGrade| {
        matches!(m, MudancaNaGrade::Celula { desde, ate: Ate::Dia(fim), .. }
            if (*desde, *fim) == (hoje, hoje))
    };
    assert!(seguram.iter().all(so_hoje), "a grade: {seguram:?}");
    let dias = |p: &Plano| -> Vec<_> {
        let da_linha = |d| {
            ops.iter()
                .any(|op| matches!(op, Operacao::DefinirTipoDia { dia, .. } if *dia == d))
        };
        p.dias_especiais
            .iter()
            .filter(|e| !da_linha(e.dia))
            .copied()
            .collect()
    };
    assert_eq!(dias(depois), dias(antes), "os dias");
    let materias = |p: &Plano| {
        let mut materias = p.materias.clone();
        materias.retain(|id, _| {
            !ops.iter().any(|op| {
                matches!(op, Operacao::CriarMateria(x, _)
                    | Operacao::DefinirMateria(x, _)
                    | Operacao::RemoverMateria(x) if x == id)
            })
        });
        materias
    };
    assert_eq!(materias(depois), materias(antes), "as matérias");
    if !ops
        .iter()
        .any(|op| matches!(op, Operacao::DefinirPerfil(_)))
    {
        assert_eq!(depois.perfil, antes.perfil);
    }
}

/// Regra 2: nos blocos de hoje que já começaram, só entra ou sai a tarefa da própria linha.
fn blocos_comecados_ficam(ops: &[Operacao], antes: &Plano, depois: &Plano, agora: DateTime) {
    let so_presas = ops.iter().all(|op| {
        matches!(
            op,
            Operacao::Agendar(_)
                | Operacao::Desagendar(_)
                | Operacao::DefinirDiaResolvido(_)
                | Operacao::DesfezLote(_)
        )
    });
    // a que a linha marcou ou prendeu, e a que não existe mais ou é de outra matéria
    let materia = |p: &Plano, id: AssuntoId, parte: u8| {
        let mut todos = p.filas.values().flatten();
        let a = todos.find(|a| a.id == id && parte <= a.blocos);
        a.map(|a| a.materia)
    };
    let ativa = |p: &Plano, m: Option<MateriaId>| m.is_some_and(|m| ativas(p).contains(&m));
    let propria = |id: AssuntoId, parte: u8| {
        let [era, ficou] = [antes, depois].map(|p| materia(p, id, parte));
        era != ficou
            || (ativa(antes, era) && !ativa(depois, ficou))
            // a matéria voltou, e com ela a que já estava presa hoje, escondida
            || (!ativa(antes, era)
                && ativa(depois, ficou)
                && antes.agendadas.iter().any(|a| {
                    (a.assunto, a.parte, a.dia) == (id, parte, agora.date())
                }))
            || ops.iter().any(|op| match op {
                Operacao::MarcarFeita(f) | Operacao::DesmarcarFeita(f) => {
                    (f.tarefa.assunto, f.tarefa.parte) == (id, parte)
                }
                Operacao::Agendar(a) | Operacao::Desagendar(a) => {
                    so_presas && (a.assunto, a.parte) == (id, parte)
                }
                _ => false,
            })
    };
    let (era, ficou) = (nos_comecados(antes, agora), nos_comecados(depois, agora));
    for x in era.iter().filter(|x| !propria(x.1, x.2)) {
        assert!(ficou.contains(x), "saiu {x:?} de {era:?}, ficou {ficou:?}");
    }
    // o próximo da fila entra no lugar da que a linha tirou; e a folga desfeita traz a grade do dia
    let hoje = agora.date();
    if era.iter().any(|x| !ficou.contains(x)) || tipo_do_dia(antes, hoje).is_some() {
        return;
    }
    // só entra tarefa em bloco vazio, ou na célula que já era da matéria e não tinha assunto
    let ocupadas = ocupadas(antes, hoje);
    let dias = semana::semana(antes, hoje, agora).dias;
    let celula = |bloco: u8, m: MateriaId| {
        let mut hoje = dias.iter().filter(|d| d.hoje).flat_map(|d| &d.celulas);
        hoje.any(|c| c.bloco == bloco && c.conteudo == Conteudo::Materia(m))
    };
    for x in ficou.iter().filter(|x| !propria(x.1, x.2)) {
        let pode = materia(depois, x.1, x.2).is_some_and(|m| {
            !ocupadas.iter().any(|o| o.0 == x.0)
                || (celula(x.0, m) && !ocupadas.contains(&(x.0, m)))
        });
        assert!(era.contains(x) || pode, "entrou {x:?} em {era:?}");
    }
}

fn tipo_do_dia(p: &Plano, dia: Date) -> Option<TipoDia> {
    let mut dias = p.dias_especiais.iter();
    dias.find(|e| e.dia == dia).map(|e| e.tipo)
}

/// As células (bloco, matéria) de hoje que tinham tarefa; a feita, no bloco para o qual foi
/// planejada.
fn ocupadas(p: &Plano, hoje: Date) -> Vec<(u8, MateriaId)> {
    let mut comeco = p.clone();
    comeco.feitas.retain(|f| f.tarefa.dia < hoje);
    let feita = |t: &Tarefa| {
        let mut feitas = p.feitas.iter();
        feitas.any(|f| (f.tarefa.assunto, f.tarefa.parte) == (t.assunto, t.parte))
    };
    let mut tarefas = motor::encaixar(&comeco, hoje).tarefas;
    tarefas.retain(&feita);
    let abertas = motor::encaixar(p, hoje).tarefas;
    tarefas.extend(abertas.into_iter().filter(|t| !feita(t)));
    let materia = |id| {
        let mut todos = p.filas.values().flatten();
        todos.find(|a| a.id == id).map(|a| a.materia)
    };
    tarefas
        .iter()
        .filter(|t| t.dia == hoje)
        .filter_map(|t| Some((t.bloco, materia(t.assunto)?)))
        .collect()
}

/// Desfaz a linha `lote` e confere: ou recusa sem mudar nada, ou só ela mudou e o Ctrl+Z volta ao
/// estado idêntico. Os blocos de hoje que já começaram não ganham nem perdem tarefa.
fn desfazer_e_conferir(t: &mut Teste, lote: u64, agora: DateTime) -> R {
    let lotes = t.banco.historico()?;
    let antes = t.banco.estado().clone();
    let linha = t.linha(lote, agora)?;
    let ops = gravadas(t, lote)?;
    match t.banco.desfazer_lote(lote, agora) {
        Err(Erro::NaoDesfaz(i)) => {
            assert_eq!(linha.impedimento, Some(i));
            assert_eq!(t.banco.recarregar()?, &antes);
            assert_eq!(t.banco.historico()?, lotes);
            return Ok(());
        }
        Err(Erro::OntemSemResposta) => {
            assert!(!so_lembretes(&ops), "{ops:?}");
            assert_eq!(linha.impedimento, None);
            assert_eq!(t.banco.recarregar()?, &antes);
            assert_eq!(t.banco.historico()?, lotes);
            return Ok(());
        }
        Err(e) => return Err(format!("{lote}: {e:?}").into()),
        Ok(_) => assert_eq!(linha.impedimento, None),
    }
    let depois = t.banco.estado().clone();
    coerente(&depois)?;
    // desmarcada depois de apagar a matéria, a feita presa já estava aberta
    if sem_apagada_aberta(&antes, agora.date()) {
        assert!(sem_apagada_aberta(&depois, agora.date()), "apagada");
    }

    dias_ficam(&ops, &antes, &depois, agora)?;
    lembretes_ficam(&ops, &antes, &depois);
    if muda_o_plano(&ops) {
        so_o_plano_mudou(&ops, &antes, &depois, agora.date());
    } else {
        so_ela_mudou(&ops, &antes, &depois, agora.date());
    }

    // a mais nova é o Desfazer de sempre, que volta tudo, blocos de hoje inclusive
    if lote == *lotes.last().ok_or("sem lote")? {
        assert_eq!(t.banco.historico()?.len() + 1, lotes.len());
        t.banco.refazer()?;
        assert_eq!(t.banco.estado(), &antes);
        t.banco.desfazer()?;
        return Ok(());
    }
    // não põe de volta na grade a célula de uma matéria apagada
    for m in &depois.mudancas {
        let quantas = |p: &Plano| p.mudancas.iter().filter(|x| *x == m).count();
        if let MudancaNaGrade::Celula {
            conteudo: Conteudo::Materia(id),
            ..
        } = m
            && quantas(&depois) > quantas(&antes)
        {
            assert!(ativas(&depois).contains(id), "apagada na grade: {m:?}");
        }
    }
    // como na Semana, hoje virar folga ou simulado solta as abertas dele
    let tipo = tipo_do_dia(&depois, agora.date());
    if tipo.is_none() || tipo == tipo_do_dia(&antes, agora.date()) {
        blocos_comecados_ficam(&ops, &antes, &depois, agora);
    }
    let em_folga = |p: &Plano| -> Vec<Agendada> {
        let especial = |a: &Agendada| p.dias_especiais.iter().any(|e| e.dia == a.dia);
        let feita = |a: &Agendada| {
            let mut feitas = p.feitas.iter();
            feitas.any(|f| (f.tarefa.assunto, f.tarefa.parte) == (a.assunto, a.parte))
        };
        let mut presas = p.agendadas.clone();
        presas.retain(|a| a.dia >= agora.date() && especial(a) && !feita(a));
        presas
    };
    let era = em_folga(&antes);
    for a in em_folga(&depois) {
        // a que a linha reabriu fica onde estava, como ao desmarcar no Hoje
        let reaberta = ops.iter().any(|op| {
            matches!(op, Operacao::MarcarFeita(f) if (f.tarefa.assunto, f.tarefa.parte) == (a.assunto, a.parte))
        });
        assert!(
            era.contains(&a) || reaberta,
            "presa num dia de folga: {a:?}"
        );
    }
    let perguntas = |p| -> Vec<Tarefa> {
        let ontem = ontem::ficou_de_ontem(p, agora);
        ontem
            .into_iter()
            .flat_map(|f| f.tarefas)
            .map(|a| a.tarefa)
            .collect()
    };
    assert_eq!(perguntas(&depois), perguntas(&antes), "ontem");
    let hoje = agora.date();
    if depois.dias_completos.contains(&hoje) && !antes.dias_completos.contains(&hoje) {
        assert!(motor::hoje(&depois, agora).tudo_feito(), "dourado");
    }
    t.banco.desfazer()?;
    assert_eq!(t.banco.estado(), &antes, "o Ctrl+Z");
    t.banco.refazer()?;
    assert_eq!(t.banco.estado(), &depois);
    Ok(())
}

/// Nenhuma tarefa entra num bloco de hoje que já acabou, a não ser a presa e quando o tipo de hoje
/// muda.
fn acabados_nao_recebem(antes: &Plano, depois: &Plano, agora: DateTime) {
    let hoje = agora.date();
    let tipo = |p: &Plano| {
        p.dias_especiais
            .iter()
            .find(|e| e.dia == hoje)
            .map(|e| e.tipo)
    };
    if tipo(antes) != tipo(depois) {
        return;
    }
    let eram = motor::encaixar(antes, hoje).tarefas;
    for t in motor::encaixar(depois, hoje).tarefas {
        let acabou = t.dia == hoje && depois.blocos[usize::from(t.bloco)].fim <= agora.time();
        let presa = |a: &Agendada| (a.assunto, a.parte) == (t.assunto, t.parte);
        assert!(
            !acabou || eram.contains(&t) || depois.agendadas.iter().any(presa),
            "{t:?} entrou num bloco acabado"
        );
    }
}

fn sortear(passos: &[Passo], hora: i8) -> R {
    // nas horas ímpares, com as 4 h livres por semana do modelo do ENEM
    let mut t = com_tempo_livre(if hora % 2 == 0 { 0 } else { 240 })?;
    let mut agora = segunda().date().at(hora, 0, 0, 0);
    let passos = passos.iter().flat_map(|passo| match *passo {
        // cinco matérias com quatro assuntos: o primeiro da escolhida vai para outro dia, o
        // segundo é o atrasado e o último passa à frente dos dois
        Passo::Atrasar(a, b) => vec![
            Passo::Prender(b % 5 * 4, 5),
            Passo::Celula(a % 2 * 6, b),
            Passo::Tempo(a % 4 + 4),
            Passo::Marcar,
            Passo::Mover(b % 5 * 4 + 2, 0),
        ],
        _ => vec![passo.clone()],
    });
    for passo in passos {
        match &passo {
            Passo::Desfazer(n) => {
                // a importação fica
                if let Some(lote) = escolher(&t.banco.historico()?[1..], *n) {
                    desfazer_e_conferir(&mut t, lote, agora)?;
                }
            }
            Passo::Tempo(n) => {
                let depois = agora.saturating_add(jiff::Span::new().hours(i64::from(n % 20)));
                let virou = depois.date() != agora.date();
                agora = depois;
                // de vez em quando fica sem resposta
                if virou && n % 4 != 0 {
                    let abertas = ontem::ficou_de_ontem(t.banco.estado(), agora);
                    let escolhas: Vec<_> = abertas
                        .into_iter()
                        .flat_map(|f| f.tarefas)
                        .map(|a| (a.tarefa, a.padrao))
                        .collect();
                    t.banco.aplicar_montando(Autor::Pessoa, |p| {
                        ontem::resolver(p, &escolhas, agora)
                    })?;
                }
            }
            outro => {
                let antes = t.banco.estado().clone();
                if let Some(ops) = operacoes_do_passo(&antes, outro, agora) {
                    // um passo que não cabe na hora (dia fora do plano) é recusado, e tudo bem
                    let _ = t.gravar(ops);
                    if !matches!(
                        outro,
                        Passo::Marcar | Passo::Desmarcar(_) | Passo::Prender(..)
                    ) {
                        acabados_nao_recebem(&antes, t.banco.estado(), agora);
                    }
                }
            }
        }
    }
    // no fim, cada linha, uma por vez a partir do mesmo estado
    let fim = t.banco.estado().clone();
    let lotes = t.banco.historico()?;
    for lote in lotes.iter().skip(1) {
        desfazer_e_conferir(&mut t, *lote, agora)?;
        match t.banco.historico()?.len() {
            n if n > lotes.len() => t.banco.desfazer()?,
            n if n < lotes.len() => t.banco.refazer()?,
            _ => None,
        };
        assert_eq!(t.banco.estado(), &fim);
    }
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(60))]

    #[test]
    fn sorteio(passos in prop::collection::vec(passo(), 4..24), hora in 5..22i8) {
        if let Err(e) = sortear(&passos, hora) {
            return Err(TestCaseError::fail(e.to_string()));
        }
    }
}

/// Achado num sorteio longo: apagar de novo, pela linha do Desfazer, com o bloco de hoje já
/// começado. Ele não fica preso à matéria que sai.
#[test]
fn apagar_de_novo_nao_segura_o_bloco_com_a_apagada() -> R {
    use Passo::{ApagarMateria, Atrasar, Desfazer, Grade, Inserir, Prender, Tempo};
    let passos = [
        Grade(2, 10, 0),
        Atrasar(9, 25),
        Prender(0, 0),
        ApagarMateria(65),
        Inserir(0, 0),
        Desfazer(190),
        Tempo(173),
    ];
    sortear(&passos, 12)
}

/// Os passos feitos de verdade: o número de cada um, o lote e as operações.
struct Vida {
    t: Teste,
    agora: DateTime,
    feitos: Vec<(usize, u64, Vec<Operacao>)>,
}

/// Faz os passos, sem o `pula`. Depois do passo `quando`, desfaz o lote do passo `qual` pelo
/// Histórico; `None` se ele recusa.
fn viver(
    passos: &[Passo],
    pula: Option<usize>,
    desfaz: Option<(usize, usize)>,
) -> Result<Option<(Vida, u64)>, Box<dyn Error>> {
    let mut v = Vida {
        t: novo()?,
        agora: segunda(),
        feitos: Vec::new(),
    };
    let mut volta = 0;
    for (i, passo) in passos.iter().enumerate() {
        if let Passo::Tempo(n) = passo {
            let antes = v.agora.date();
            v.agora = v
                .agora
                .saturating_add(jiff::Span::new().hours(i64::from(n % 20)));
            if v.agora.date() != antes {
                v.t.responder(v.agora)?;
            }
        } else if pula != Some(i)
            && let Some(ops) = operacoes_do_passo(v.t.banco.estado(), passo, v.agora)
            && let Ok(lote) = v.t.gravar(ops.clone())
        {
            v.feitos.push((i, lote, ops));
        }
        if let Some((qual, quando)) = desfaz
            && quando == i
        {
            let Some(feito) = v.feitos.iter().find(|f| f.0 == qual) else {
                return Ok(None);
            };
            // para a linha não ser a mais nova, que é o Desfazer de sempre
            v.t.gravar(vec![Operacao::DefinirDiaResolvido(
                v.t.banco.estado().dia_resolvido,
            )])?;
            match v.t.banco.desfazer_lote(feito.1, v.agora) {
                Ok(lote) => volta = lote,
                Err(Erro::NaoDesfaz(_) | Erro::OntemSemResposta) => return Ok(None),
                Err(e) => return Err(e.into()),
            }
        }
    }
    Ok(Some((v, volta)))
}

/// O que a pessoa pediu em cada passo, sem as presas de apoio nem a posição na lista, que mudam com
/// o que veio antes.
fn pedidos(v: &Vida, menos: usize) -> Vec<(usize, Vec<Operacao>)> {
    let de_apoio = |op: &Operacao| {
        matches!(
            op,
            Operacao::Agendar(_)
                | Operacao::Desagendar(_)
                | Operacao::DefinirDiaResolvido(_)
                | Operacao::MarcarDiaCompleto(_)
                | Operacao::DesmarcarDiaCompleto(_)
        )
    };
    let outros = v.feitos.iter().filter(|f| f.0 != menos);
    outros
        .map(|(i, _, ops)| {
            let mut ops = ops.clone();
            if !ops.iter().all(de_apoio) {
                ops.retain(|op| !de_apoio(op));
            }
            for op in &mut ops {
                if let Operacao::InserirMudancaNaGrade { posicao, .. } = op {
                    *posicao = 0;
                }
            }
            (*i, ops)
        })
        .collect()
}

/// O que a pessoa vê e fez, menos o que a proteção de cada dia prende: a grade de amanhã em diante
/// e as presas dos próximos dias.
fn igual_a_nunca_ter_feito(ficou: &Vida, nunca: &Vida) {
    let [a, b] = [ficou, nunca].map(|v| v.t.banco.estado());
    // apagada de novo pelo Histórico, ela sai do dia em que isso foi feito em diante
    let materias = |p: &Plano| {
        let mut materias = p.materias.clone();
        for m in materias.values_mut() {
            m.apagada = m.apagada.map(|_| Date::MIN);
        }
        materias
    };
    assert_eq!(materias(a), materias(b));
    assert_eq!(a.perfil, b.perfil);
    assert_eq!(a.filas, b.filas);
    assert_eq!(a.feitas, b.feitas);
    assert_eq!(a.dias_especiais, b.dias_especiais);
    let hoje = nunca.agora.date();
    let presas = |p: &Plano| -> Vec<Agendada> {
        let presas = p.agendadas.iter().filter(|x| x.dia > hoje);
        presas.copied().collect()
    };
    assert_eq!(presas(a), presas(b));
    assert_eq!(rotina::tabela(a), rotina::tabela(b), "a Grade semanal");
    let semanas = |p: &Plano| -> Vec<(Date, u8, Conteudo)> {
        let segundas = (0..4).map(|n| hoje.saturating_add(jiff::Span::new().weeks(n)));
        segundas
            .flat_map(|dia| semana::semana(p, dia, nunca.agora).dias)
            .filter(|d| d.dia > hoje)
            .flat_map(|d| {
                let celulas = d.celulas.into_iter();
                celulas.map(move |c| (d.dia, c.bloco, c.conteudo))
            })
            .collect()
    };
    assert_eq!(semanas(a), semanas(b), "o Calendário");
}

/// A Grade semanal entra por cima do que já vale na lista. Tirada, ou posta de volta, uma "Daqui pra
/// frente" que estava por baixo dela, as outras mudanças ficam na ordem em que estão, e sem ela desde
/// o começo a ordem seria outra: é o caso raro que a spec aceita. Só vale se são as mesmas mudanças.
fn caso_raro(ficou: &Vida, nunca: &Vida, qual: usize) -> bool {
    let do_meio = ficou.feitos.iter().filter(|f| f.0 == qual);
    let mut do_meio = do_meio.flat_map(|f| &f.2);
    let Some(Operacao::MudarGrade(tirada)) = do_meio.find(|op| {
        matches!(op, Operacao::MudarGrade(
            MudancaNaGrade::Celula { ate, .. } | MudancaNaGrade::Troca { ate, .. }
        ) if *ate == Ate::Sempre)
    }) else {
        return false;
    };
    // outro passo pediu a mesma mudança: ela também é uma das outras
    let iguais = nunca.t.banco.estado().mudancas.iter();
    let iguais = iguais.filter(|m| *m == tirada).count();
    let repetida = iguais > usize::from(nunca.feitos.iter().any(|f| f.0 == qual));
    let [mut a, mut b] = [ficou, nunca].map(|v| {
        let mudancas = v.t.banco.estado().mudancas.iter();
        let outras = mudancas.filter(|m| repetida || *m != tirada);
        outras.map(|m| format!("{m:?}")).collect::<Vec<_>>()
    });
    let outra_ordem = a != b;
    a.sort();
    b.sort();
    outra_ordem && a == b
}

/// Desfazer a linha de um passo dá no mesmo que nunca o ter feito; e desfazer esse Desfazer, em que
/// nunca se desfez nada. `false` se não há o que comparar: a linha recusa, ou sem ela os outros
/// passos seriam outros.
fn comparar_vidas(passos: &[Passo], qual: usize, quando: usize) -> Result<bool, Box<dyn Error>> {
    let fim = passos.len() - 1;
    let (qual, quando) = (qual % passos.len(), quando % passos.len());
    // as outras linhas olham só o estado de agora: na segunda folga do mesmo dia, desfazer a primeira
    // tira as duas (Plano 5)
    if !matches!(
        passos[qual],
        Passo::Perfil(_)
            | Passo::CriarMateria(_)
            | Passo::EditarMateria(..)
            | Passo::ApagarMateria(_)
            | Passo::Grade(..)
            | Passo::Celula(..)
            | Passo::Dias(..)
            | Passo::Adiante(..)
            | Passo::Estudar(..)
    ) {
        return Ok(false);
    }
    let mut comparou = false;
    if let Some((desfeita, _)) = viver(passos, None, Some((qual, fim)))?
        && let Some((nunca, _)) = viver(passos, Some(qual), None)?
        && pedidos(&desfeita, qual) == pedidos(&nunca, qual)
        && !caso_raro(&desfeita, &nunca, qual)
    {
        igual_a_nunca_ter_feito(&desfeita, &nunca);
        comparou = true;
    }
    if let Some((mut refeita, desfez)) = viver(passos, None, Some((qual, quando.max(qual))))?
        && let Some((sempre, _)) = viver(passos, None, None)?
        && pedidos(&refeita, usize::MAX) == pedidos(&sempre, usize::MAX)
    {
        let feito = refeita.t.banco.desfazer_lote(desfez, refeita.agora);
        if feito.is_ok() && !caso_raro(&refeita, &sempre, qual) {
            igual_a_nunca_ter_feito(&refeita, &sempre);
            comparou = true;
        }
    }
    Ok(comparou)
}

/// O caso raro com a mesma mudança pedida duas vezes, na Semana e na Grade semanal (sorteio do CI).
#[test]
fn caso_raro_com_a_mudanca_repetida() -> R {
    let passos = [
        Passo::Adiante(0, 1),
        Passo::Adiante(152, 16),
        Passo::Adiante(154, 7),
        Passo::Tempo(9),
        Passo::Grade(0, 16, 2),
    ];
    comparar_vidas(&passos, 1, 0)?;
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(60))]

    #[test]
    fn como_nunca_ter_feito(
        passos in prop::collection::vec(
            prop_oneof![
                4 => da_rotina(),
                2 => passo(),
                1 => (any::<u8>(), any::<u8>()).prop_map(|(a, b)| Passo::Adiante(a, b)),
            ],
            2..9,
        ),
        qual in 0..8usize,
        quando in 0..8usize,
    ) {
        if let Err(e) = comparar_vidas(&passos, qual, quando) {
            return Err(TestCaseError::fail(e.to_string()));
        }
    }

    /// Só na tarde de segunda, para a Grade semanal entrar em mais de um ponto da lista.
    #[test]
    fn como_nunca_ter_feito_na_mesma_celula(
        passos in prop::collection::vec(
            prop_oneof![
                3 => (any::<u8>(), any::<u8>()).prop_map(|(a, b)| Passo::Adiante(a / 2 * 2, b / 3 * 3 % 252 + 1)),
                2 => any::<u8>().prop_map(|c| Passo::Grade(0, 16, c)),
                1 => any::<u8>().prop_map(Passo::Tempo),
            ],
            3..9,
        ),
        qual in 0..8usize,
        quando in 0..8usize,
    ) {
        if let Err(e) = comparar_vidas(&passos, qual, quando) {
            return Err(TestCaseError::fail(e.to_string()));
        }
    }
}

/// Passo 5: rodar com `--release -- --ignored --nocapture tempo_da_lista`.
#[test]
#[ignore = "medida de tempo, só na versão otimizada"]
fn tempo_da_lista() -> R {
    let plano: Plano = serde_json::from_str(include_str!("fixtures/enem_medicina.json"))?;
    let assuntos: Vec<Assunto> = plano.filas.values().flatten().cloned().collect();
    let pasta = pasta()?;
    let mut banco = Banco::abrir(&pasta.join("bosco.db"))?;
    let agora = plano.inicio.at(5, 0, 0, 0);
    banco.importar(Autor::Pessoa, plano)?;
    let mut t = Teste { banco, pasta };
    // os outros dias da semana: hoje ainda precisa de tarefas para concluir
    let dias = [1, 2, 3, 4, 5].map(|n| {
        let dia = agora.saturating_add(jiff::Span::new().days(n));
        dia.weekday()
    });
    for n in 0..1900_usize {
        let a = &assuntos[n % assuntos.len()];
        t.gravar(vec![if n % 2 == 0 {
            mover(a.id.0, None)
        } else {
            Operacao::DefinirAssunto(Assunto {
                nome: format!("nome {n}"),
                ..a.clone()
            })
        }])?;
    }
    // as mais novas: a Grade semanal, em três células por vez, e linhas dela desfeitas e refeitas
    for n in 0..40_usize {
        let celulas = [0, 1, 2].map(|i| (dias[(n + i) % 5], 1));
        let conteudo = [
            Conteudo::Livre,
            Conteudo::Revisao,
            Conteudo::Materia(assuntos[0].materia),
        ][n % 3]
            .clone();
        let pos = t.na_rotina(&grade(&celulas, conteudo), agora)?;
        t.gravar(vec![mover(assuntos[0].id.0, None)])?;
        if n % 4 == 0 {
            let tirou = t.desfazer(pos, agora)?;
            t.gravar(vec![mover(assuntos[1].id.0, None)])?;
            t.desfazer(tirou, agora)?;
        }
    }
    let linhas = t.banco.linhas_do_historico(50, agora)?.linhas;
    let quantas = |quais: fn(&Acao) -> bool| linhas.iter().filter(|l| quais(&l.acao)).count();
    assert!(quantas(|a| matches!(a, Acao::PosNaGrade { .. })) >= 10);
    assert!(quantas(|a| matches!(a, Acao::Desfez(_))) >= 5);
    // a segunda metade: 50 trocas só de hoje, com o dia começado e tarefas já feitas
    let hoje = agora.date();
    let noite = hoje.at(23, 0, 0, 0);
    for volta in 0..6_u8 {
        if volta == 3 {
            t.concluir(agora)?;
            t.concluir(agora)?;
            for bloco in (0..3).cycle().take(50) {
                t.gravar(vec![Operacao::MudarGrade(MudancaNaGrade::Celula {
                    desde: hoje,
                    ate: Ate::Dia(hoje),
                    bloco: Linha(bloco),
                    conteudo: Conteudo::Livre,
                })])?;
            }
        }
        let agora = if volta < 3 { agora } else { noite };
        let inicio = std::time::Instant::now();
        let h = t.banco.linhas_do_historico(50, agora)?;
        let gasto = inicio.elapsed();
        println!(
            "{} assuntos, {} lotes, {} linhas: {gasto:?}",
            assuntos.len(),
            t.banco.historico()?.len(),
            h.linhas.len()
        );
        assert!(gasto.as_millis() < 200);
    }
    Ok(())
}

/// Plano 6, D11: "Fez Treino" e "Desmarcou Treino" se desfazem sozinhas.
#[test]
fn atividade_fixa() -> R {
    let mut t = novo()?;
    let agora = segunda();
    let hoje = agora.date();
    t.gravar(vec![Operacao::MudarGrade(MudancaNaGrade::Celula {
        desde: hoje,
        ate: Ate::Sempre,
        bloco: Linha(2),
        conteudo: Conteudo::AtividadeFixa("Treino".into()),
    })])?;
    let marcar = |t: &mut Teste| {
        t.banco.aplicar_montando(Autor::Pessoa, |p| {
            operacoes::marcar_atividade(p, hoje, 2, agora)
        })
    };
    let desmarcar = |t: &mut Teste| {
        t.banco.aplicar_montando(Autor::Pessoa, |p| {
            operacoes::desmarcar_atividade(p, hoje, 2, agora)
        })
    };
    let fez = marcar(&mut t)?;
    t.concluir(agora)?;
    let feitas = t.banco.estado().feitas.clone();
    let nome = || "Treino".to_owned();
    assert_eq!(
        t.linha(fez, agora)?.acao,
        Acao::FezAtividade { nome: nome() }
    );

    // desfeita com outra coisa feita depois, mantém a outra
    let volta = t.desfazer(fez, agora)?;
    assert!(t.banco.estado().atividades_feitas.is_empty());
    assert_eq!(t.banco.estado().feitas, feitas);
    assert_eq!(
        t.linha(volta, agora)?.acao,
        Acao::Desfez(Box::new(Acao::FezAtividade { nome: nome() }))
    );
    t.recusa(fez, agora, Impedimento::JaDesfeita)?;

    // a marcação mudou de novo: o motivo da tarefa feita
    let fez = marcar(&mut t)?;
    let desmarcou = desmarcar(&mut t)?;
    t.concluir(agora)?;
    assert_eq!(
        t.linha(desmarcou, agora)?.acao,
        Acao::DesmarcouAtividade { nome: nome() }
    );
    t.recusa(fez, agora, Impedimento::TarefaMudou)?;
    t.desfazer(desmarcou, agora)?;
    assert_eq!(t.banco.estado().atividades_feitas.len(), 1);
    t.recusa(desmarcou, agora, Impedimento::JaDesfeita)?;

    // marcada, desmarcada e marcada de novo: a primeira linha volta a valer, como na tarefa feita
    t.banco.desfazer()?;
    let de_novo = marcar(&mut t)?;
    t.outra()?;
    t.recusa(desmarcou, agora, Impedimento::TarefaMudou)?;
    t.desfazer(fez, agora)?;
    assert!(t.banco.estado().atividades_feitas.is_empty());
    t.recusa(de_novo, agora, Impedimento::TarefaMudou)
}

/// O dia vira folga com o Treino feito: desmarcado, some do Hoje, e a linha desfeita o devolve.
#[test]
fn atividade_desmarcada_na_folga() -> R {
    let mut t = novo()?;
    let agora = segunda();
    let hoje = agora.date();
    let treino = Conteudo::AtividadeFixa("Treino".into());
    t.na_rotina(&grade(&[(Weekday::Monday, 2)], treino), agora)?;
    t.banco.aplicar_montando(Autor::Pessoa, |p| {
        operacoes::marcar_atividade(p, hoje, 2, agora)
    })?;
    t.tipo_do_dia(hoje, TipoDia::Folga, agora)?;
    let marcada = t.banco.estado().clone();
    let no_hoje = |t: &Teste| {
        let blocos = motor::hoje(t.banco.estado(), agora).blocos;
        blocos.into_iter().filter(|b| b.atividade.is_some()).count()
    };
    assert_eq!(no_hoje(&t), 1);

    let desmarcou = t.banco.aplicar_montando(Autor::Pessoa, |p| {
        operacoes::desmarcar_atividade(p, hoje, 2, agora)
    })?;
    assert_eq!(no_hoje(&t), 0);
    t.banco.desfazer()?;
    assert_eq!(t.banco.estado(), &marcada);
    t.banco.refazer()?;
    t.na_rotina(&perfil("Ana"), agora)?;
    t.desfazer(desmarcou, agora)?;
    assert_eq!(
        t.banco.estado().atividades_feitas,
        marcada.atividades_feitas
    );
    assert_eq!(no_hoje(&t), 1);
    Ok(())
}

// Plano 7: o nome, as datas e os blocos do plano.

const TERCA: Date = d(2027, 1, 5);
const QUARTA: Date = d(2027, 1, 6);
const QUINTA: Date = d(2027, 1, 7);
/// A sexta antes de o plano começar.
const ANTES: Date = d(2027, 1, 1);

fn as_h(dia: Date, hora: i8) -> DateTime {
    dia.at(hora, 0, 0, 0)
}

fn com_bloco(nome: &str, inicio: i8, fim: i8) -> impl Fn(&mut PedidoDeHorarios) {
    let bloco = Bloco {
        nome: nome.into(),
        inicio: time(inicio, 0, 0, 0),
        fim: time(fim, 0, 0, 0),
    };
    move |p| {
        p.blocos.push(BlocoPedido {
            linha: None,
            bloco: bloco.clone(),
        });
    }
}

fn sem_bloco(nome: &str) -> impl Fn(&mut PedidoDeHorarios) {
    move |p| p.blocos.retain(|b| b.bloco.nome != nome)
}

fn renomear(de: &str, para: &str) -> impl Fn(&mut PedidoDeHorarios) {
    move |p| {
        for b in p.blocos.iter_mut().filter(|b| b.bloco.nome == de) {
            b.bloco.nome = para.into();
        }
    }
}

fn nome_do_plano(nome: &str) -> MudancaNoPlano {
    MudancaNoPlano::Nome(nome.into())
}

impl Teste {
    /// Muda os blocos, os dias ou o tempo livre como o cartão.
    fn nos_blocos(
        &mut self,
        desde: ValeDesde,
        agora: DateTime,
        mexe: impl Fn(&mut PedidoDeHorarios),
    ) -> Result<u64, Box<dyn Error>> {
        let lido = horarios::ler(self.banco.estado(), agora).ok_or("sem plano")?;
        let mut pedido = PedidoDeHorarios {
            blocos: lido.blocos,
            dias_ativos: lido.dias_ativos,
            tempo_livre_minutos_semana: lido.tempo_livre_minutos_semana,
            desde,
        };
        mexe(&mut pedido);
        let mudar = |p: &Plano| Ok(horarios::mudar(p, &pedido, agora)?.0);
        Ok(self.banco.aplicar_montando(Autor::Pessoa, mudar)?)
    }

    fn no_plano(&mut self, m: &MudancaNoPlano, agora: DateTime) -> Result<u64, Erro> {
        self.banco
            .aplicar_montando(Autor::Pessoa, |p| Ok(datas::mudar(p, m, agora)?.0))
    }

    /// Muda a data limite e a reta final.
    fn no_fim(&mut self, limite: Date, reta_final: Reta, agora: DateTime) -> Result<u64, Erro> {
        let inicio = self.banco.estado().inicio;
        let m = MudancaNoPlano::Datas {
            inicio,
            limite,
            reta_final,
        };
        self.no_plano(&m, agora)
    }

    /// Muda só o início.
    fn no_inicio(&mut self, inicio: Date, agora: DateTime) -> Result<u64, Erro> {
        let m = MudancaNoPlano::Datas {
            inicio,
            limite: self.banco.estado().limite,
            reta_final: Reta::Junto,
        };
        self.no_plano(&m, agora)
    }

    fn na_semana(
        &mut self,
        dia: Date,
        bloco: u8,
        conteudo: Conteudo,
        alcance: Alcance,
        agora: DateTime,
    ) -> Result<u64, Erro> {
        let troca = Troca::Celula {
            dia,
            bloco,
            conteudo,
        };
        let m = MudancaNaSemana::Troca { troca, alcance };
        self.banco
            .aplicar_montando(Autor::Pessoa, |p| semana::operacoes(p, &m, agora))
    }

    fn acao(&mut self, lote: u64) -> Result<Acao, Box<dyn Error>> {
        Ok(self.linha(lote, segunda())?.acao)
    }

    /// Os blocos do dia, com o que cada um recebe.
    fn no_dia(&self, dia: Date) -> Vec<(String, Conteudo)> {
        let p = self.banco.estado();
        let semana = semana::semana(p, dia, p.inicio.at(0, 0, 0, 0));
        let mut rotinas = p.rotinas.iter();
        let blocos: Vec<String> = match rotinas.rfind(|r| r.desde <= dia).or(p.rotinas.first()) {
            Some(r) => r.blocos.iter().map(|b| b.bloco.nome.clone()).collect(),
            None => p.blocos.iter().map(|b| b.nome.clone()).collect(),
        };
        let dela = semana.dias.into_iter().filter(|d| d.dia == dia);
        let celulas = dela.flat_map(|d| d.celulas).map(|c| c.conteudo);
        blocos.into_iter().zip(celulas).collect()
    }

    fn recebe(&self, dia: Date, bloco: &str) -> Option<Conteudo> {
        let blocos = self.no_dia(dia).into_iter();
        blocos.filter(|b| b.0 == bloco).map(|b| b.1).next()
    }
}

/// O tempo livre novo vale da próxima segunda: até a véspera, dá para desfazer.
#[test]
fn so_o_tempo_livre_se_desfaz_ate_domingo() -> R {
    let mut t = novo()?;
    let livre = t.nos_blocos(ValeDesde::Amanha, segunda(), |p| {
        p.tempo_livre_minutos_semana = 240;
    })?;
    t.outra()?;
    for dia in [TERCA, d(2027, 1, 10)] {
        assert_eq!(t.linha(livre, as_h(dia, 8))?.impedimento, None, "{dia}");
    }
    t.recusa(livre, as_h(d(2027, 1, 11), 8), Impedimento::JaValendo)
}

/// A mudança das datas troca o fim gravado da "até o fim da fase", e ela continua a mais nova.
#[test]
fn a_mais_nova_fica_por_cima_com_as_datas_no_meio() -> R {
    let mut t = novo()?;
    let agora = as_h(ANTES, 8);
    let velha = t.na_semana(
        TERCA,
        1,
        Conteudo::Materia(FIS),
        Alcance::DaquiPraFrente,
        agora,
    )?;
    t.outra()?;
    let tirou = t.desfazer(velha, agora)?;
    let mat = Conteudo::Materia(MAT);
    t.na_semana(TERCA, 1, mat.clone(), Alcance::AteOFimDaFase, agora)?;
    t.no_inicio(d(2027, 1, 2), agora)?;
    t.outra()?;
    t.desfazer(tirou, agora)?;
    assert_eq!(t.recebe(TERCA, "Tarde"), Some(mat));
    Ok(())
}

/// Mudada antes de o plano começar, a Grade semanal vale também na semana que entra quando o
/// início é adiantado.
#[test]
fn a_grade_acompanha_o_inicio_adiantado() -> R {
    let mut t = novo()?;
    let agora = as_h(ANTES, 8);
    t.no_inicio(d(2027, 1, 11), agora)?;
    let m = grade(&[(Weekday::Tuesday, 1)], Conteudo::Materia(FIS));
    let (_, efeito) = rotina::mudar(t.banco.estado(), &m, agora)?;
    assert_eq!(efeito.desde, Some(d(2027, 1, 12)));
    let mudar = |p: &Plano| Ok(rotina::mudar(p, &m, agora)?.0);
    let lote = t.banco.aplicar_montando(Autor::Pessoa, mudar)?;
    t.no_inicio(d(2027, 1, 4), agora)?;
    assert_eq!(t.recebe(TERCA, "Tarde"), Some(Conteudo::Materia(FIS)));
    // e a linha dela ainda se desfaz
    assert_eq!(t.linha(lote, agora)?.impedimento, None);
    t.desfazer(lote, agora)?;
    assert_ne!(t.recebe(TERCA, "Tarde"), Some(Conteudo::Materia(FIS)));
    Ok(())
}

/// A primeira tabela da spec: o que cada mudança diz no Histórico.
#[test]
fn um_de_cada_do_plano() -> R {
    let mut t = novo()?;
    let agora = as_h(ANTES, 8);
    let nome = t.no_plano(&nome_do_plano("Medicina"), agora)?;
    assert_eq!(t.acao(nome)?, Acao::MudouNomeDoPlano);
    let inicio = t.no_inicio(d(2027, 1, 2), agora)?;
    let limite = t.no_fim(d(2027, 11, 21), Reta::Junto, agora)?;
    let reta = t.no_fim(d(2027, 11, 21), Reta::Sem, agora)?;
    for datas in [inicio, limite, reta] {
        assert_eq!(t.acao(datas)?, Acao::MudouDatas);
    }

    let mut t = novo()?;
    // com uma presa e uma feita que a mudança leva junto: não dão o nome à linha
    t.concluir(segunda())?;
    t.gravar(vec![Operacao::Agendar(presa(3002, QUINTA, 2))])?;
    let criou = t.nos_blocos(ValeDesde::Hoje, segunda(), com_bloco("Cedo", 5, 6))?;
    let so_nome = t.nos_blocos(ValeDesde::Amanha, segunda(), renomear("Cedo", "Aurora"))?;
    let dias = t.nos_blocos(ValeDesde::Amanha, segunda(), |p| {
        p.dias_ativos.retain(|d| *d != Weekday::Saturday);
    })?;
    let livre = t.nos_blocos(ValeDesde::Amanha, segunda(), |p| {
        p.tempo_livre_minutos_semana = 120;
    })?;
    for blocos in [criou, so_nome, dias, livre] {
        assert_eq!(t.acao(blocos)?, Acao::MudouBlocos);
    }
    Ok(())
}

/// "O plano mudou depois": o nome depois das datas, as datas depois do nome, e as datas de novo.
#[test]
fn plano_mudou_depois() -> R {
    let mut t = novo()?;
    let adiou = t.no_fim(d(2027, 11, 21), Reta::Junto, segunda())?;
    let nome = t.no_plano(&nome_do_plano("Medicina"), segunda())?;
    t.recusa(adiou, segunda(), Impedimento::PlanoMudou)?;
    let de_novo = t.no_fim(d(2027, 11, 28), Reta::Junto, segunda())?;
    t.recusa(nome, segunda(), Impedimento::PlanoMudou)?;
    // desfeita a de depois, a de antes volta a valer
    t.outra()?;
    t.desfazer(de_novo, segunda())?;
    t.desfazer(nome, segunda())?;
    t.desfazer(adiou, segunda())?;
    assert_eq!(t.banco.estado().limite, d(2027, 11, 7));
    Ok(())
}

/// "Os blocos mudaram depois": os blocos, os dias e o tempo livre.
#[test]
fn blocos_mudaram_depois() -> R {
    let mudancas: [fn(&mut PedidoDeHorarios); 3] = [
        |p| com_bloco("Almoço", 12, 13)(p),
        |p| p.dias_ativos.retain(|d| *d != Weekday::Saturday),
        |p| p.tempo_livre_minutos_semana = 120,
    ];
    for depois in mudancas {
        let mut t = novo()?;
        let antes = t.banco.estado().rotinas.clone();
        let cedo = t.nos_blocos(ValeDesde::Amanha, segunda(), com_bloco("Cedo", 4, 5))?;
        let outra = t.nos_blocos(ValeDesde::Amanha, segunda(), depois)?;
        t.recusa(cedo, segunda(), Impedimento::BlocosMudaram)?;
        t.outra()?;
        t.desfazer(outra, segunda())?;
        t.desfazer(cedo, segunda())?;
        assert_eq!(t.banco.estado().rotinas, antes);
    }
    Ok(())
}

/// "Já começou a valer": a de amanhã, no dia seguinte; e a de hoje, depois de outra mudança.
#[test]
fn blocos_ja_valendo() -> R {
    let mut t = novo()?;
    let amanha = t.nos_blocos(ValeDesde::Amanha, segunda(), com_bloco("Cedo", 4, 5))?;
    t.outra()?;
    assert_eq!(t.linha(amanha, segunda())?.impedimento, None);
    t.recusa(amanha, as_h(TERCA, 0), Impedimento::JaValendo)?;

    let mut t = novo()?;
    let hoje = t.nos_blocos(ValeDesde::Hoje, segunda(), com_bloco("Almoço", 12, 13))?;
    assert_eq!(t.linha(hoje, segunda())?.impedimento, None);
    t.outra()?;
    t.recusa(hoje, segunda(), Impedimento::JaValendo)
}

/// "Este dia já passou": a data de antes, o plano que começou e a reta final que começou.
#[test]
fn datas_que_ja_passaram() -> R {
    let mut t = novo()?;
    let adiou = t.no_fim(d(2027, 11, 21), Reta::Junto, segunda())?;
    t.outra()?;
    t.recusa(adiou, as_h(d(2027, 11, 8), 8), Impedimento::JaPassou)?;

    // às vésperas ainda dá; no primeiro dia, não
    let mut t = novo()?;
    let inicio = t.no_inicio(d(2027, 1, 3), as_h(ANTES, 8))?;
    t.outra()?;
    assert_eq!(t.linha(inicio, as_h(d(2027, 1, 2), 8))?.impedimento, None);
    t.recusa(inicio, as_h(d(2027, 1, 3), 8), Impedimento::JaPassou)?;
    // adiado: a data de antes passou, e a de agora ainda não
    let mut t = novo()?;
    let inicio = t.no_inicio(d(2027, 1, 11), as_h(ANTES, 8))?;
    t.outra()?;
    assert_eq!(t.linha(inicio, segunda())?.impedimento, None);
    t.recusa(inicio, as_h(TERCA, 8), Impedimento::JaPassou)?;

    let limite = d(2027, 11, 7);
    for (reta, hoje) in [
        (d(2027, 9, 8), d(2027, 9, 1)),
        (d(2027, 8, 20), d(2027, 8, 20)),
    ] {
        let mut t = novo()?;
        let mudou = t.no_fim(limite, Reta::Em(reta), segunda())?;
        t.outra()?;
        assert_eq!(
            t.linha(mudou, as_h(hoje.yesterday()?, 8))?.impedimento,
            None
        );
        t.recusa(mudou, as_h(hoje, 8), Impedimento::JaPassou)?;
    }
    Ok(())
}

/// O nome do plano e o dos blocos se desfazem em qualquer dia, com os outros já valendo.
#[test]
fn so_o_nome_se_desfaz_depois() -> R {
    let mut t = novo()?;
    t.nos_blocos(ValeDesde::Hoje, segunda(), com_bloco("Cedo", 5, 6))?;
    let antes = t.banco.estado().clone();
    let bloco = t.nos_blocos(ValeDesde::Hoje, segunda(), renomear("Cedo", "Aurora"))?;
    let plano = t.no_plano(&nome_do_plano("Medicina"), segunda())?;
    t.outra()?;
    let depois = as_h(d(2027, 2, 10), 8);
    t.desfazer(bloco, depois)?;
    t.desfazer(plano, depois)?;
    assert_eq!(t.banco.estado().rotinas, antes.rotinas);
    assert_eq!(t.banco.estado().nome, antes.nome);
    Ok(())
}

/// A mudança de amanhã sai; a troca da Semana feita depois fica no bloco dela, e a presa volta à
/// posição que o bloco tinha.
#[test]
fn blocos_de_amanha_com_a_semana_depois() -> R {
    let mut t = novo()?;
    t.gravar(vec![Operacao::Agendar(presa(3002, QUINTA, 2))])?;
    let blocos = t.nos_blocos(ValeDesde::Amanha, segunda(), com_bloco("Almoço", 12, 13))?;
    assert_eq!(t.banco.estado().agendadas, [presa(3002, QUINTA, 3)]);
    let fis = Conteudo::Materia(FIS);
    // a Tarde é a posição 2, e a presa nova está no Almoço, que vai sair
    t.na_semana(QUARTA, 2, fis.clone(), Alcance::DaquiPraFrente, segunda())?;
    t.gravar(vec![Operacao::Agendar(presa(3003, QUINTA, 1))])?;
    let mudancas = t.banco.estado().mudancas.clone();

    let volta = t.desfazer(blocos, segunda())?;
    assert_eq!(t.recebe(QUARTA, "Tarde"), Some(fis.clone()));
    assert_eq!(t.recebe(QUARTA, "Almoço"), None);
    assert_eq!(t.banco.estado().mudancas, mudancas);
    assert_eq!(t.banco.estado().agendadas, [presa(3002, QUINTA, 2)]);
    assert_eq!(t.acao(volta)?, Acao::Desfez(Box::new(Acao::MudouBlocos)));

    // refeita, com a presa que ela tinha soltado de volta
    t.outra()?;
    t.desfazer(volta, segunda())?;
    assert_eq!(t.recebe(QUARTA, "Tarde"), Some(fis));
    assert_eq!(
        t.banco.estado().agendadas,
        [presa(3002, QUINTA, 3), presa(3003, QUINTA, 1)]
    );
    Ok(())
}

/// O bloco que volta traz a presa que saiu com ele, menos a que a pessoa já prendeu em outro lugar.
#[test]
fn bloco_que_volta_traz_as_presas() -> R {
    let mut t = novo()?;
    for id in [3002, 3003] {
        t.gravar(vec![Operacao::Agendar(presa(id, QUINTA, 2))])?;
    }
    let tirou = t.nos_blocos(ValeDesde::Amanha, segunda(), sem_bloco("Noite"))?;
    assert_eq!(t.banco.estado().agendadas, []);
    t.gravar(vec![Operacao::Agendar(presa(3003, QUARTA, 1))])?;
    t.desfazer(tirou, segunda())?;
    assert_eq!(
        t.banco.estado().agendadas,
        [presa(3002, QUINTA, 2), presa(3003, QUARTA, 1)]
    );
    Ok(())
}

/// Os blocos mudaram ontem; uma troca antiga da grade sai. Hoje, às 15:00, a Tarde já começou e fica
/// com a matéria dela; as outras semanas voltam, e nenhum outro bloco muda.
#[test]
fn grade_antiga_com_os_blocos_mudados_ontem() -> R {
    let mut t = novo()?;
    let era = t.recebe(d(2027, 1, 12), "Tarde");
    let fis = Conteudo::Materia(FIS);
    let troca = t.na_semana(TERCA, 1, fis.clone(), Alcance::DaquiPraFrente, segunda())?;
    t.nos_blocos(ValeDesde::Amanha, segunda(), com_bloco("Cedo", 4, 5))?;
    let agora = as_h(TERCA, 15);
    t.responder(agora)?;
    let (hoje, tarefas) = (t.no_dia(TERCA), no_hoje(&t, agora));
    t.desfazer(troca, agora)?;
    assert_eq!(t.no_dia(TERCA), hoje);
    assert_eq!(no_hoje(&t, agora), tarefas);
    assert_eq!(t.recebe(TERCA, "Tarde"), Some(fis));
    assert_eq!(t.recebe(d(2027, 1, 12), "Tarde"), era);
    Ok(())
}

fn treino(t: &mut Teste) -> R {
    let treino = Conteudo::AtividadeFixa("Treino".into());
    t.na_rotina(&grade(&[(Weekday::Monday, 2)], treino), segunda())?;
    Ok(())
}

/// Marcada, desmarcada e presa hoje, antes de o Almoço entrar no meio do dia: cada linha antiga vale
/// no bloco dela, que mudou de posição.
#[test]
fn linha_antiga_no_bloco_que_mudou_de_lugar() -> R {
    let agora = as_h(segunda().date(), 8);
    let hoje = agora.date();
    // a Física da Tarde, adiantada
    let fisica = Tarefa {
        dia: hoje,
        bloco: 1,
        assunto: AssuntoId(2001),
        parte: 1,
    };
    let na_2 = |t: Tarefa| Tarefa { bloco: 2, ..t };
    let almoco = |t: &mut Teste| t.nos_blocos(ValeDesde::Hoje, agora, com_bloco("Almoço", 12, 13));

    let mut t = novo()?;
    treino(&mut t)?;
    let marcou = t.gravar(operacoes::marcar_feita(t.banco.estado(), fisica, agora))?;
    let fez = t.gravar(operacoes::marcar_atividade(
        t.banco.estado(),
        hoje,
        2,
        agora,
    )?)?;
    let prendeu = t.gravar(vec![Operacao::Agendar(presa(3002, hoje, 2))])?;
    almoco(&mut t)?;
    t.desfazer(marcou, agora)?;
    t.desfazer(fez, agora)?;
    t.desfazer(prendeu, agora)?;
    let p = t.banco.estado();
    assert!(p.feitas.is_empty() && p.atividades_feitas.is_empty() && p.agendadas.is_empty());

    let mut t = novo()?;
    treino(&mut t)?;
    t.gravar(operacoes::marcar_feita(t.banco.estado(), fisica, agora))?;
    t.gravar(operacoes::marcar_atividade(
        t.banco.estado(),
        hoje,
        2,
        agora,
    )?)?;
    t.gravar(vec![Operacao::Agendar(presa(3002, QUINTA, 2))])?;
    let desmarcou = t.gravar(operacoes::desmarcar_feita(t.banco.estado(), fisica, agora))?;
    let nao_fez = t.gravar(operacoes::desmarcar_atividade(
        t.banco.estado(),
        hoje,
        2,
        agora,
    )?)?;
    let soltou = t.gravar(vec![Operacao::Desagendar(presa(3002, QUINTA, 2))])?;
    almoco(&mut t)?;
    t.desfazer(desmarcou, agora)?;
    t.desfazer(nao_fez, agora)?;
    t.desfazer(soltou, agora)?;
    let p = t.banco.estado();
    let feita = Feita {
        tarefa: na_2(fisica),
        minutos: 150,
    };
    assert_eq!(p.feitas, [feita]);
    let atividades: Vec<_> = p
        .atividades_feitas
        .iter()
        .map(|a| (a.dia, a.bloco))
        .collect();
    assert_eq!(atividades, [(hoje, 3)]);
    assert_eq!(p.agendadas, [presa(3002, QUINTA, 3)]);
    Ok(())
}

/// O mesmo, com o bloco tirado do dia: não há onde pôr.
#[test]
fn linha_antiga_no_bloco_que_saiu() -> R {
    let agora = as_h(segunda().date(), 8);
    let hoje = agora.date();
    let mut t = novo()?;
    treino(&mut t)?;
    let fisica = Tarefa {
        dia: hoje,
        bloco: 1,
        assunto: AssuntoId(2001),
        parte: 1,
    };
    t.gravar(operacoes::marcar_feita(t.banco.estado(), fisica, agora))?;
    t.gravar(operacoes::marcar_atividade(
        t.banco.estado(),
        hoje,
        2,
        agora,
    )?)?;
    t.gravar(vec![Operacao::Agendar(presa(3002, QUINTA, 2))])?;
    let desmarcou = t.gravar(operacoes::desmarcar_feita(t.banco.estado(), fisica, agora))?;
    let nao_fez = t.gravar(operacoes::desmarcar_atividade(
        t.banco.estado(),
        hoje,
        2,
        agora,
    )?)?;
    let soltou = t.gravar(vec![Operacao::Desagendar(presa(3002, QUINTA, 2))])?;
    t.nos_blocos(ValeDesde::Hoje, agora, |p| {
        sem_bloco("Tarde")(p);
        sem_bloco("Noite")(p);
        com_bloco("Almoço", 12, 13)(p);
    })?;
    for lote in [desmarcou, nao_fez, soltou] {
        t.recusa(lote, agora, Impedimento::BlocosMudaram)?;
    }
    Ok(())
}

/// D2: o número da linha do Extra, que saiu, passou para o Outro. A troca do Extra não volta nele.
#[test]
fn linha_reusada_por_outro_bloco() -> R {
    let mut t = novo()?;
    let agora = segunda();
    t.nos_blocos(ValeDesde::Amanha, agora, com_bloco("Extra", 12, 13))?;
    let fis = Conteudo::Materia(FIS);
    let troca = t.na_semana(QUARTA, 1, fis, Alcance::DaquiPraFrente, agora)?;
    let prendeu = t.gravar(vec![Operacao::Agendar(presa(3002, QUINTA, 1))])?;
    t.nos_blocos(ValeDesde::Amanha, agora, sem_bloco("Extra"))?;
    // sem bloco em nenhuma rotina, o nome é o da época
    let bloco = |t: &mut Teste| -> Result<Option<String>, Box<dyn Error>> {
        match t.acao(troca)? {
            Acao::MudouGrade { bloco, .. } => Ok(bloco),
            outra => Err(format!("{outra:?}").into()),
        }
    };
    assert_eq!(bloco(&mut t)?.as_deref(), Some("Extra"));
    let volta = t.desfazer(troca, agora)?;
    t.recusa(prendeu, agora, Impedimento::BlocosMudaram)?;
    t.nos_blocos(ValeDesde::Amanha, agora, com_bloco("Outro", 12, 13))?;
    let linhas: Vec<Linha> = t.banco.estado().rotinas[1]
        .blocos
        .iter()
        .map(|b| b.linha)
        .collect();
    assert_eq!(linhas, [Linha(0), Linha(3), Linha(1), Linha(2)]);
    t.recusa(volta, agora, Impedimento::BlocosMudaram)?;
    t.recusa(prendeu, agora, Impedimento::BlocosMudaram)?;
    assert_eq!(bloco(&mut t)?.as_deref(), Some("Extra"));
    assert_eq!(t.recebe(QUARTA, "Outro"), Some(Conteudo::Livre));
    Ok(())
}

/// D14: a troca "até o fim da fase" seguiu a fase que mudou de início, e não é mais a que a linha
/// gravou. Desfeita a mudança das datas, ela volta a ser.
#[test]
fn ate_o_fim_da_fase_que_mudou() -> R {
    let mut t = novo()?;
    let agora = as_h(ANTES, 8);
    let fis = || Conteudo::Materia(FIS);
    // uma antes dela na lista, que sai: a posição dela anda
    let primeira = t.na_semana(QUINTA, 1, fis(), Alcance::DaquiPraFrente, agora)?;
    let troca = t.na_semana(TERCA, 1, fis(), Alcance::AteOFimDaFase, agora)?;
    let como_era = t.banco.estado().mudancas[1].clone();
    let datas = t.no_inicio(d(2027, 1, 2), agora)?;
    assert_ne!(t.banco.estado().mudancas[1], como_era);
    t.outra()?;
    t.recusa(troca, agora, Impedimento::GradeMudou)?;
    t.desfazer(primeira, agora)?;
    let volta = t.desfazer(datas, agora)?;
    assert_eq!(t.banco.estado().inicio, d(2027, 1, 4));
    assert_eq!(
        t.banco.estado().mudancas[..],
        *std::slice::from_ref(&como_era)
    );
    t.outra()?;
    // refeita e desfeita de novo: a posição é a da hora de cada uma
    let refez = t.desfazer(volta, agora)?;
    assert_eq!(t.banco.estado().inicio, d(2027, 1, 2));
    t.outra()?;
    t.desfazer(refez, agora)?;
    assert_eq!(t.banco.estado().mudancas, [como_era]);
    t.desfazer(troca, agora)?;
    assert_eq!(t.banco.estado().mudancas, []);
    Ok(())
}

/// A troca nova segue a fase no início novo: com o de antes, ninguém sabe que fase ela seguiria.
#[test]
fn datas_com_troca_nova_que_segue_a_fase() -> R {
    let mut t = novo()?;
    let agora = as_h(ANTES, 8);
    let datas = t.no_inicio(d(2027, 1, 2), agora)?;
    let fis = Conteudo::Materia(FIS);
    t.na_semana(TERCA, 1, fis, Alcance::AteOFimDaFase, agora)?;
    t.recusa(datas, agora, Impedimento::GradeMudou)
}

/// A reta final antecipada soltou uma presa e tirou uma folga: desfeita semanas depois, com uma feita
/// e uma troca no meio, as duas voltam, e o que a pessoa marcou no trecho que sai volta para a fila.
#[test]
fn datas_devolvem_o_que_soltaram() -> R {
    let mut t = novo()?;
    let (folga, dia) = (d(2027, 8, 28), d(2027, 8, 30));
    t.tipo_do_dia(folga, TipoDia::Folga, segunda())?;
    t.gravar(vec![Operacao::Agendar(presa(3002, dia, 2))])?;
    let limite = d(2027, 11, 7);
    let antes = t.banco.estado().clone();
    let cedo = t.no_fim(limite, Reta::Em(d(2027, 8, 20)), segunda())?;
    assert_eq!(t.banco.estado().agendadas, []);
    assert_eq!(t.banco.estado().dias_especiais, []);
    t.nos_blocos(ValeDesde::Amanha, segunda(), com_bloco("Almoço", 12, 13))?;
    t.concluir(segunda())?;
    let agora = as_h(d(2027, 2, 10), 8);
    t.responder(agora)?;
    let volta = t.desfazer(cedo, agora)?;
    let p = t.banco.estado();
    assert_eq!((&p.fases, p.limite), (&antes.fases, antes.limite));
    assert_eq!(p.dias_especiais, antes.dias_especiais);
    // no bloco dela, que agora é a posição 3
    assert_eq!(p.agendadas, [presa(3002, dia, 3)]);
    assert_eq!(p.feitas.len(), 1);

    t.tipo_do_dia(d(2027, 8, 25), TipoDia::Simulado, agora)?;
    t.desfazer(volta, agora)?;
    let p = t.banco.estado();
    assert_eq!(
        (&p.agendadas[..], &p.dias_especiais[..]),
        (&[][..], &[][..])
    );
    Ok(())
}

/// Depois de as datas mudarem, a linha antiga não prende nem dá folga num dia que saiu do plano ou
/// entrou na reta final.
#[test]
fn linha_antiga_num_dia_que_saiu_das_datas() -> R {
    let mut t = novo()?;
    let (folga, dia) = (d(2027, 8, 28), d(2027, 8, 30));
    t.tipo_do_dia(folga, TipoDia::Folga, segunda())?;
    let normal = t.tipo_do_dia(folga, TipoDia::Normal, segunda())?;
    t.gravar(vec![Operacao::Agendar(presa(3002, dia, 2))])?;
    let soltou = t.gravar(vec![Operacao::Desagendar(presa(3002, dia, 2))])?;
    t.gravar(vec![Operacao::Agendar(presa(3003, dia, 2))])?;
    let m = MudancaNaFila::Apagar {
        assunto: AssuntoId(3003),
    };
    let apagou = t.na_fila(&m, segunda())?;
    t.no_fim(d(2027, 11, 7), Reta::Em(d(2027, 8, 20)), segunda())?;
    t.recusa(normal, segunda(), Impedimento::PlanoMudou)?;
    t.recusa(soltou, segunda(), Impedimento::PlanoMudou)?;
    // o assunto volta, e a presa dele, que era só apoio, fica na fila
    t.desfazer(apagou, segunda())?;
    assert_eq!(t.banco.estado().agendadas, []);
    assert_eq!(t.fila(QUI).len(), 4);
    Ok(())
}

/// Achado na revisão da tarefa 3: a mudança de blocos regrava as feitas de hoje, e isso não é
/// reabrir tarefa. O dourado volta com "Desmarcou" desfeito.
#[test]
fn dourado_volta_depois_de_mudar_os_blocos() -> R {
    let noite: fn(&mut PedidoDeHorarios) = |p| {
        for b in p.blocos.iter_mut().filter(|b| b.bloco.nome == "Noite") {
            b.bloco.fim = time(22, 0, 0, 0);
        }
    };
    let almoco: fn(&mut PedidoDeHorarios) = |p| com_bloco("Almoço", 12, 13)(p);
    let nome: fn(&mut PedidoDeHorarios) = |p| renomear("Noite", "Fim do dia")(p);
    // a posição da Tarde muda; as feitas sem minutos passam a guardá-los
    for (mexe, sem_minutos) in [(almoco, false), (noite, true), (nome, true)] {
        let mut t = novo()?;
        let agora = as_h(segunda().date(), 11);
        let mut da_manha = None;
        while let Some(tarefa) = aberta(t.banco.estado(), agora) {
            da_manha = da_manha.or(Some(tarefa));
            let mut ops = operacoes::marcar_feita(t.banco.estado(), tarefa, agora);
            for op in &mut ops {
                if let Operacao::MarcarFeita(f) = op
                    && sem_minutos
                {
                    f.minutos = 0;
                }
            }
            t.gravar(ops)?;
        }
        let hoje = agora.date();
        assert_eq!(t.banco.estado().dias_completos, [hoje]);
        let da_manha = da_manha.ok_or("nada na Manhã")?;
        let ops = operacoes::desmarcar_feita(t.banco.estado(), da_manha, agora);
        let desmarcou = t.gravar(ops)?;
        assert_eq!(t.banco.estado().dias_completos, []);
        t.nos_blocos(ValeDesde::Hoje, agora, mexe)?;
        t.desfazer(desmarcou, agora)?;
        assert!(motor::hoje(t.banco.estado(), agora).tudo_feito());
        assert_eq!(t.banco.estado().dias_completos, [hoje]);
    }
    Ok(())
}

/// Muda o nome ou as datas do plano, perto de hoje.
fn datas_sorteadas(p: &Plano, s: &mut Sorte, hoje: Date) -> MudancaNoPlano {
    if s.sim(25) {
        return nome_do_plano(&format!("Plano {}", s.n(1000)));
    }
    let mais = |dia: Date, dias: usize| {
        let dias = i64::try_from(dias).unwrap_or(0);
        dia.saturating_add(jiff::Span::new().days(dias))
    };
    let mut inicio = p.inicio;
    if hoje < inicio && s.sim(50) {
        inicio = mais(hoje, s.n(8));
    }
    let depois = mais(inicio.max(hoje), 1);
    let limite = if s.sim(40) {
        p.limite.max(depois)
    } else {
        mais(depois, s.n(50))
    };
    let reta_final = match s.n(4) {
        0 => Reta::Sem,
        1 if limite > depois => Reta::Em(mais(depois, s.n(20)).min(limite)),
        _ => Reta::Junto,
    };
    MudancaNoPlano::Datas {
        inicio,
        limite,
        reta_final,
    }
}

/// Um passo dos outros sorteios do Histórico, com números tirados de `s`.
fn passo_sorteado(sorte: &mut Sorte) -> Passo {
    let mut n = || u8::try_from(sorte.n(256)).unwrap_or(0);
    let (qual, a, b, c) = (n(), n(), n(), n());
    match qual % 12 {
        0 => Passo::Inserir(a, b),
        1 => Passo::Mover(a, b),
        2 => Passo::Editar(a, b),
        3 => Passo::Apagar(a),
        4 => Passo::Tipo(a, b),
        5 => Passo::Adiante(a, b),
        6 | 7 => Passo::Desmarcar(a),
        8 => Passo::Prender(a, b),
        9 => Passo::ApagarMateria(a),
        10 => Passo::Lembrete(a, b, c),
        _ => Passo::Grade(a, b, c),
    }
}

/// O nome para a conta: o que a linha desfez, ou por que não deu.
fn nome_da_acao(acao: &Acao) -> &'static str {
    match acao {
        Acao::MudouNomeDoPlano => "nome do plano",
        Acao::MudouDatas => "datas",
        Acao::MudouBlocos => "blocos",
        Acao::Desfez(de) => match **de {
            Acao::MudouNomeDoPlano | Acao::MudouDatas | Acao::MudouBlocos => "refez o plano",
            _ => "refez outra",
        },
        _ => "outra",
    }
}

fn historia(semente: u64, conta: &mut Conta) -> R {
    let mut h = sorteado::comecar(&mut Sorte::da_semente(semente))?;
    h.conta = std::mem::take(conta);
    let s = &mut Sorte::da_semente(semente ^ 0xB05C);
    let fim = viver_e_desfazer(&mut h, s);
    *conta = h.conta;
    fim.map_err(|e| format!("{}: {e}", h.agora).into())
}

/// Onde estava cada tarefa que o lote desmarcou ou soltou.
type Tirou = Vec<(AssuntoId, u8, Date, Linha)>;

/// `antes`: o plano antes do lote. Depois de mudar os blocos, a posição já é a dos novos.
fn tirou(antes: &Plano, ops: &[Operacao]) -> Result<Tirou, Box<dyn Error>> {
    let ops = ops
        .iter()
        .take_while(|op| !matches!(op, Operacao::DefinirRotinas(_)));
    let tarefas = ops.filter_map(|op| match op {
        Operacao::DesmarcarFeita(f) => {
            let t = f.tarefa;
            Some((t.assunto, t.parte, t.dia, t.bloco))
        }
        Operacao::Desagendar(a) => Some((a.assunto, a.parte, a.dia, a.bloco)),
        _ => None,
    });
    tarefas
        .map(|(a, parte, dia, bloco)| Ok((a, parte, dia, sorteado::linha(antes, dia, bloco)?)))
        .collect()
}

/// A que o desfazer marca ou prende de novo no mesmo dia volta para o bloco em que estava.
fn volta_ao_bloco(tirou: &Tirou, antes: &Plano, depois: &Plano) -> R {
    let lugares = |p: &Plano| -> Tirou {
        let feitas = p.feitas.iter().map(|f| f.tarefa);
        let feitas = feitas.map(|t| (t.assunto, t.parte, t.dia, t.bloco));
        let presas = p.agendadas.iter();
        let presas = presas.map(|a| (a.assunto, a.parte, a.dia, a.bloco));
        let todas = feitas.chain(presas);
        todas
            .filter_map(|(a, parte, dia, bloco)| {
                Some((a, parte, dia, sorteado::linha(p, dia, bloco).ok()?))
            })
            .collect()
    };
    let era = lugares(antes);
    for x in lugares(depois).iter().filter(|x| !era.contains(x)) {
        let mut dela = tirou
            .iter()
            .filter(|t| (t.0, t.1, t.2) == (x.0, x.1, x.2))
            .peekable();
        if dela.peek().is_some() && !dela.any(|t| t == x) {
            return Err(format!("{x:?} não estava ali: {tirou:?}").into());
        }
    }
    Ok(())
}

fn viver_e_desfazer(h: &mut Historia, s: &mut Sorte) -> R {
    let pasta = pasta()?;
    let mut banco = Banco::abrir(&pasta.join("bosco.db"))?;
    banco.importar(Autor::Pessoa, h.plano.clone())?;
    let mut t = Teste { banco, pasta };
    h.plano = t.banco.estado().clone();
    let mut estados = Vec::new();
    let mut tirados = BTreeMap::new();
    for _ in 0..16 {
        let quantas = h.gravadas.len();
        match s.n(10) {
            0..=3 => h.passo(s)?,
            4 => {
                let m = datas_sorteadas(&h.plano, s, h.agora.date());
                if let Ok((ops, _)) = datas::mudar(&h.plano, &m, h.agora) {
                    h.gravar("mudou o plano", &ops)?;
                }
            }
            5 | 6 => {
                let passo = passo_sorteado(s);
                if let Some(ops) = operacoes_do_passo(&h.plano, &passo, h.agora)
                    && comum::aplicar(&h.plano, &ops).is_ok()
                {
                    h.gravar("outro passo", &ops)?;
                }
            }
            _ => {
                // a importação fica
                let lotes = t.banco.historico()?;
                if lotes.len() < 3 {
                    continue;
                }
                let lote = lotes[1 + s.n(lotes.len() - 2)];
                let linha = t.linha(lote, h.agora)?;
                // os auxiliares do outro sorteio entram em pânico, sem dizer a semente
                let conferir =
                    std::panic::AssertUnwindSafe(|| desfazer_e_conferir(&mut t, lote, h.agora));
                std::panic::catch_unwind(conferir)
                    .unwrap_or_else(|_| Err("pânico acima".into()))
                    .map_err(|e| format!("lote {lote}, {:?}: {e}", linha.acao))?;
                let agora = t.banco.historico()?;
                if agora.len() > lotes.len() {
                    h.contar(nome_da_acao(&linha.acao));
                    let depois = t.banco.estado();
                    if let Some(tirou) = tirados.get(&lote) {
                        volta_ao_bloco(tirou, &h.plano, depois)
                            .map_err(|e| format!("lote {lote}, {:?}: {e}", linha.acao))?;
                    }
                    let novo = *agora.last().ok_or("sem lote")?;
                    tirados.insert(novo, tirou(&h.plano, &gravadas(&t, novo)?)?);
                    estados.push(std::mem::replace(&mut h.plano, t.banco.estado().clone()));
                } else {
                    h.contar(match linha.impedimento {
                        Some(Impedimento::PlanoMudou) => "PlanoMudou",
                        Some(Impedimento::BlocosMudaram) => "BlocosMudaram",
                        Some(Impedimento::JaValendo) => "JaValendo",
                        Some(Impedimento::JaPassou) => "JaPassou",
                        Some(Impedimento::GradeMudou) => "GradeMudou",
                        _ => "outro motivo",
                    });
                }
            }
        }
        for (antes, ops, _) in h.gravadas.drain(quantas..) {
            let tirou = tirou(&antes, &ops)?;
            tirados.insert(t.gravar(ops)?, tirou);
            estados.push(antes);
        }
        assert_eq!(t.banco.estado(), &h.plano, "o banco");
    }
    while let Some(antes) = estados.pop() {
        t.banco.desfazer()?;
        assert_eq!(t.banco.estado(), &antes, "o Ctrl+Z até o começo");
    }
    Ok(())
}

/// Os sorteios das tarefas 3 e 4 do plano 7, desfazendo uma linha qualquer pelo caminho.
/// `HISTORIAS=10000 BASE=1000` roda outras, uma vez só.
#[test]
fn sorteio_dos_blocos_e_das_datas() -> R {
    let numero = |nome: &str, padrao: u64| -> Result<u64, Box<dyn Error>> {
        std::env::var(nome).map_or(Ok(padrao), |n| Ok(n.parse()?))
    };
    let tipos = [
        "blocos",
        "datas",
        "nome do plano",
        "refez o plano",
        "refez outra",
        "outra",
        "PlanoMudou",
        "BlocosMudaram",
        "JaValendo",
        "JaPassou",
    ];
    sorteado::rodar_com(
        numero("BASE", 0)?,
        numero("HISTORIAS", 100)?,
        // com mais fios, o SQLite de todos demora, e `desfazer_com_a_ia_gravando` não consegue a vez
        4,
        historia,
        &tipos,
    )
}

/// A mudança de blocos regrava as feitas de hoje; "Concluiu" e "Fez" continuam a desfazer a mesma
/// tarefa, também a gravada sem minutos.
#[test]
fn concluiu_antes_de_mudar_os_blocos() -> R {
    let almoco: fn(&mut PedidoDeHorarios) = |p| com_bloco("Almoço", 12, 13)(p);
    let nome: fn(&mut PedidoDeHorarios) = |p| renomear("Tarde", "Depois do almoço")(p);
    for (desde, mexe) in [
        (ValeDesde::Hoje, almoco),
        (ValeDesde::Hoje, nome),
        (ValeDesde::Amanha, almoco),
    ] {
        let mut t = novo()?;
        treino(&mut t)?;
        let agora = as_h(segunda().date(), 11);
        let hoje = agora.date();
        let tarefa = Tarefa {
            dia: hoje,
            bloco: 1,
            assunto: AssuntoId(2001),
            parte: 1,
        };
        let feita = Feita { tarefa, minutos: 0 };
        let concluiu = t.gravar(vec![Operacao::MarcarFeita(feita)])?;
        let fez = t.gravar(operacoes::marcar_atividade(
            t.banco.estado(),
            hoje,
            2,
            agora,
        )?)?;
        t.nos_blocos(desde, agora, mexe)?;
        assert_eq!(t.banco.estado().feitas.len(), 1);
        let volta = t.desfazer(concluiu, agora)?;
        t.desfazer(fez, agora)?;
        let p = t.banco.estado();
        assert!(p.feitas.is_empty() && p.atividades_feitas.is_empty());
        // refeita, volta com os minutos do bloco, que é onde ela estava
        t.desfazer(volta, agora)?;
        let p = t.banco.estado();
        let minutos: Vec<u16> = p
            .feitas
            .iter()
            .map(|f| motor::minutos_da_feita(p, f))
            .collect();
        assert_eq!(minutos, [150]);
    }
    Ok(())
}

// ---------- bloco de hoje que já acabou (decisão do dono, 2026-12-26) ----------

/// As abertas que o Hoje mostra em `agora`.
fn abertas_no_hoje(t: &Teste, agora: DateTime) -> usize {
    let hoje = motor::hoje(t.banco.estado(), agora);
    let tarefas = hoje.blocos.iter().flat_map(|b| &b.tarefas);
    tarefas.filter(|t| !t.feita).count()
}

/// Sábado às 15h, com a Manhã acabada e vazia: marcar o domingo como dia de estudo tira o tempo
/// livre dela, e ela não ganha tarefa.
#[test]
fn acabado_nao_recebe_ao_mudar_os_dias() -> R {
    let mut t = com_tempo_livre(250)?;
    let seg = segunda();
    t.nos_blocos(ValeDesde::Amanha, seg, |p| {
        p.dias_ativos.push(Weekday::Sunday);
    })?;
    let celulas = [0, 1, 2].map(|b| (Weekday::Sunday, b));
    t.na_rotina(&grade(&celulas, Conteudo::Materia(MAT)), seg)?;
    t.nos_blocos(ValeDesde::Amanha, seg, |p| {
        p.dias_ativos.retain(|d| *d != Weekday::Sunday);
    })?;
    let agora = as_h(SABADO, 15);
    t.responder(agora)?;
    assert_eq!(abertas_no_hoje(&t, agora), 0);
    let antes = t.banco.estado().clone();
    t.nos_blocos(ValeDesde::Amanha, agora, |p| {
        p.dias_ativos.push(Weekday::Sunday);
    })?;
    let manha = motor::encaixar(t.banco.estado(), SABADO).tarefas;
    assert!(!manha.iter().any(|t| (t.dia, t.bloco) == (SABADO, 0)));
    t.banco.desfazer()?;
    assert_eq!(t.banco.estado(), &antes);
    Ok(())
}

/// Sexta à noite, com o tempo livre da semana nela porque o sábado é de simulado: o sábado volta a
/// ser normal e leva o tempo livre. A sexta, que já acabou, fica como Livre, e a linha continua
/// dizendo o que a pessoa fez.
#[test]
fn linha_do_dia_com_bloco_acabado() -> R {
    let mut t = com_tempo_livre(250)?;
    t.tipo_do_dia(SABADO, TipoDia::Simulado, segunda())?;
    let agora = as_h(SABADO.yesterday()?, 23);
    t.responder(agora)?;
    let antes = t.banco.estado().clone();
    let lote = t.tipo_do_dia(SABADO, TipoDia::Normal, agora)?;
    assert_ne!(t.banco.estado().mudancas, antes.mudancas);
    acabados_nao_recebem(&antes, t.banco.estado(), agora);
    assert_eq!(
        t.linha(lote, agora)?.acao,
        Acao::MudouDia {
            dia: SABADO,
            tipo: TipoDia::Normal,
            livre: false,
        }
    );
    t.banco.desfazer()?;
    assert_eq!(t.banco.estado(), &antes);
    Ok(())
}

// ---------- os lembretes e as categorias (tarefa 3 do plano 12) ----------

/// A categoria com que o plano importado começa, e a primeira que a pessoa cria.
const AULA: CategoriaId = CategoriaId(1);
const ANKI: CategoriaId = CategoriaId(2);
const UM: LembreteId = LembreteId(1);

fn categoria(nome: &str) -> Categoria {
    Categoria {
        nome: nome.into(),
        icone: "star".into(),
    }
}

fn questao(texto: &str, materia: MateriaId) -> Lembrete {
    Lembrete {
        texto: texto.into(),
        referencia: String::new(),
        materia: Some(materia),
        criado: segunda().date(),
        tipo: TipoDeLembrete::Questao,
        apagado: None,
    }
}

/// Um lembrete para o sábado, sem repetir.
fn lista(texto: &str, categoria: CategoriaId, materia: Option<MateriaId>) -> Lembrete {
    Lembrete {
        materia,
        tipo: TipoDeLembrete::Tarefa {
            categoria,
            desde: SABADO,
            repete: Repeticao::Nao,
            ate: None,
        },
        ..questao(texto, MAT)
    }
}

fn apagado(l: &Lembrete, dia: Date) -> Lembrete {
    Lembrete {
        apagado: Some(dia),
        ..l.clone()
    }
}

fn feito(id: LembreteId, vez: Date, dia: Date, errou: bool) -> LembreteFeito {
    LembreteFeito {
        lembrete: id,
        vez,
        dia,
        errou,
    }
}

fn categoria_do(l: &Lembrete) -> Option<CategoriaId> {
    match l.tipo {
        TipoDeLembrete::Questao => None,
        TipoDeLembrete::Tarefa { categoria, .. } => Some(categoria),
    }
}

/// O plano sem o que o plano 12 trouxe.
fn sem_lembretes(p: &Plano) -> Plano {
    Plano {
        categorias: BTreeMap::new(),
        lembretes: BTreeMap::new(),
        lembretes_feitos: BTreeSet::new(),
        ..p.clone()
    }
}

/// O lote só mexe em lembrete ou categoria, também o que desfez outro.
fn so_lembretes(ops: &[Operacao]) -> bool {
    ops.iter().all(|op| {
        matches!(
            op,
            Operacao::DesfezLote(_)
                | Operacao::CriarCategoria(..)
                | Operacao::DefinirCategoria(..)
                | Operacao::RemoverCategoria(_)
                | Operacao::CriarLembrete(..)
                | Operacao::DefinirLembrete(..)
                | Operacao::MarcarLembrete(_)
                | Operacao::DesmarcarLembrete(_)
        )
    })
}

/// Os lembretes, as vezes feitas e as categorias que não são do lote ficam iguais; e o lote que é só
/// deles não muda mais nada, nem o dia respondido.
fn lembretes_ficam(ops: &[Operacao], antes: &Plano, depois: &Plano) {
    let outros = |p: &Plano| {
        let (mut lembretes, mut feitos) = (p.lembretes.clone(), p.lembretes_feitos.clone());
        let mut categorias = p.categorias.clone();
        for op in ops {
            match op {
                Operacao::CriarLembrete(id, _) | Operacao::DefinirLembrete(id, _) => {
                    lembretes.remove(id);
                }
                Operacao::MarcarLembrete(f) | Operacao::DesmarcarLembrete(f) => {
                    feitos.remove(f);
                }
                Operacao::CriarCategoria(id, _)
                | Operacao::DefinirCategoria(id, _)
                | Operacao::RemoverCategoria(id) => {
                    categorias.remove(id);
                }
                _ => {}
            }
        }
        (lembretes, feitos, categorias)
    };
    assert_eq!(outros(depois), outros(antes), "os outros lembretes");
    if so_lembretes(ops) {
        assert_eq!(sem_lembretes(depois), sem_lembretes(antes), "{ops:?}");
    }
}

/// O próximo número: um depois do maior.
fn proximo_lembrete(p: &Plano) -> LembreteId {
    LembreteId(p.lembretes.keys().next_back().map_or(1, |id| id.0 + 1))
}

fn com_lembrete(p: &Plano, [a, b, c]: [u8; 3], hoje: Date) -> Option<Vec<Operacao>> {
    let vivos: Vec<LembreteId> = p
        .lembretes
        .iter()
        .filter(|(_, l)| l.apagado.is_none())
        .map(|(id, _)| *id)
        .collect();
    // a mais nova sai mais: é a que o Histórico pode tirar
    let materia = if c % 2 == 0 {
        ativas(p).last().copied()
    } else {
        escolher(&ativas(p), c / 2)
    };
    let categorias: Vec<CategoriaId> = p.categorias.keys().copied().collect();
    let com = |questao_nova: bool| {
        let texto = format!("L{}", b % 4);
        Some(if questao_nova {
            questao(&texto, materia?)
        } else {
            let materia = materia.filter(|_| b % 8 < 5);
            lista(&texto, escolher(&categorias, c.rotate_left(3))?, materia)
        })
    };
    let nome = categoria(&format!("C{}", c % 5));
    let vivo = || escolher(&vivos, b / 4);
    Some(vec![match a % 12 {
        0..=2 => Operacao::CriarLembrete(proximo_lembrete(p), com(b % 3 == 0)?),
        3..=5 => {
            let id = vivo()?;
            Operacao::DefinirLembrete(id, com(categoria_do(&p.lembretes[&id]).is_none())?)
        }
        6 => {
            let id = vivo()?;
            Operacao::DefinirLembrete(id, apagado(&p.lembretes[&id], hoje))
        }
        7 | 8 => {
            let id = vivo()?;
            let e_questao = categoria_do(&p.lembretes[&id]).is_none();
            let vez = if e_questao { hoje } else { SABADO };
            Operacao::MarcarLembrete(feito(id, vez, hoje, e_questao && c % 2 == 0))
        }
        9 => {
            let feitos: Vec<LembreteFeito> = p.lembretes_feitos.iter().copied().collect();
            Operacao::DesmarcarLembrete(escolher(&feitos, b)?)
        }
        10 => Operacao::CriarCategoria(CategoriaId(categorias.last()?.0 + 1), nome),
        _ => Operacao::DefinirCategoria(escolher(&categorias, b)?, nome),
    }])
}

#[test]
fn lembrete_desfeito_pela_linha_depois_de_reabrir() -> R {
    let mut t = novo()?;
    let hoje = segunda().date();
    t.gravar(vec![Operacao::CriarLembrete(
        UM,
        lista("Lista", AULA, None),
    )])?;
    let concluiu = t.gravar(vec![Operacao::MarcarLembrete(feito(
        UM, SABADO, hoje, false,
    ))])?;
    t.gravar(vec![Operacao::CriarCategoria(ANKI, categoria("Anki"))])?;
    let caminho = t.pasta.join("bosco.db");
    t.banco = Banco::abrir(&caminho)?;
    assert_eq!(t.linha(concluiu, segunda())?.impedimento, None);
    t.desfazer(concluiu, segunda())?;
    t.banco = Banco::abrir(&caminho)?;
    let plano = t.banco.estado();
    assert!(plano.lembretes_feitos.is_empty());
    assert!(plano.lembretes.contains_key(&UM));
    assert!(plano.categorias.contains_key(&ANKI));
    Ok(())
}

#[test]
fn um_de_cada_dos_lembretes() -> R {
    let mut t = novo()?;
    let hoje = segunda().date();
    let dois = LembreteId(2);
    let doze = questao("Questão 12", MAT);
    for op in [
        Operacao::CriarLembrete(UM, lista("Lista", AULA, None)),
        Operacao::CriarLembrete(dois, doze.clone()),
        Operacao::MarcarLembrete(feito(UM, SABADO, hoje, false)),
        Operacao::DesmarcarLembrete(feito(UM, SABADO, hoje, false)),
        Operacao::MarcarLembrete(feito(dois, hoje, hoje, false)),
        Operacao::MarcarLembrete(feito(dois, SABADO, SABADO, true)),
        Operacao::DefinirLembrete(UM, lista("Lista 3", AULA, None)),
        Operacao::DefinirLembrete(UM, apagado(&lista("Lista 3", AULA, None), hoje)),
        Operacao::CriarCategoria(ANKI, categoria("Anki")),
        Operacao::DefinirCategoria(ANKI, categoria("Flashcards")),
    ] {
        t.gravar(vec![op])?;
    }
    let nome = String::from;
    let concluiu = |questao, errou| Acao::ConcluiuLembrete {
        texto: nome(if questao { "Questão 12" } else { "Lista" }),
        questao,
        errou,
    };
    assert_eq!(
        t.acoes(10)?,
        [
            Acao::CriouLembrete {
                texto: nome("Lista"),
                questao: false
            },
            Acao::CriouLembrete {
                texto: nome("Questão 12"),
                questao: true
            },
            concluiu(false, false),
            Acao::DesmarcouLembrete {
                texto: nome("Lista")
            },
            concluiu(true, false),
            concluiu(true, true),
            Acao::EditouLembrete {
                texto: nome("Lista 3")
            },
            Acao::ApagouLembrete {
                texto: nome("Lista 3")
            },
            Acao::CriouCategoria { nome: nome("Anki") },
            Acao::EditouCategoria {
                nome: nome("Flashcards")
            },
        ]
    );
    Ok(())
}

/// Uma linha de concluir olha só a vez dela.
#[test]
fn concluir_se_desfaz_com_o_lembrete_mudado() -> R {
    let hoje = segunda().date();
    let vez = feito(UM, SABADO, hoje, false);
    for ops in [
        Operacao::DefinirLembrete(UM, lista("Lista 3", AULA, None)),
        Operacao::DefinirLembrete(UM, apagado(&lista("Lista", AULA, None), hoje)),
    ] {
        let mut t = novo()?;
        t.gravar(vec![Operacao::CriarLembrete(
            UM,
            lista("Lista", AULA, None),
        )])?;
        let concluiu = t.gravar(vec![Operacao::MarcarLembrete(vez)])?;
        t.gravar(vec![ops])?;
        let mudado = t.banco.estado().lembretes.clone();
        let desfez = t.desfazer(concluiu, segunda())?;
        assert_eq!(t.banco.estado().lembretes, mudado);
        assert!(t.banco.estado().lembretes_feitos.is_empty());
        let texto = String::from("Lista");
        assert_eq!(
            t.linha(desfez, segunda())?.acao,
            Acao::Desfez(Box::new(Acao::ConcluiuLembrete {
                texto,
                questao: false,
                errou: false
            }))
        );
        // e o Desfazer dela também se desfaz
        t.outra()?;
        t.recusa(concluiu, segunda(), Impedimento::JaDesfeita)?;
        t.desfazer(desfez, segunda())?;
        assert_eq!(t.banco.estado().lembretes_feitos, [vez].into());
    }
    Ok(())
}

#[test]
fn concluir_ja_desmarcado() -> R {
    let mut t = novo()?;
    let hoje = segunda().date();
    let vez = feito(UM, hoje, hoje, true);
    t.gravar(vec![Operacao::CriarLembrete(UM, questao("Q", MAT))])?;
    let errou = t.gravar(vec![Operacao::MarcarLembrete(vez)])?;
    let desmarcou = t.gravar(vec![Operacao::DesmarcarLembrete(vez)])?;
    t.outra()?;
    t.recusa(errou, segunda(), Impedimento::VezDesmarcada)?;
    // a mesma vez, marcada de outro jeito: nenhuma das duas linhas mexe nela
    t.gravar(vec![Operacao::MarcarLembrete(feito(UM, hoje, hoje, false))])?;
    t.outra()?;
    t.recusa(errou, segunda(), Impedimento::VezDesmarcada)?;
    t.recusa(desmarcou, segunda(), Impedimento::LembreteMudou)
}

#[test]
fn lembrete_mudou_depois() -> R {
    let mut t = novo()?;
    let hoje = segunda().date();
    let [a, b] = ["Lista", "Lista 3"].map(|texto| lista(texto, AULA, None));
    let definir = |l: &Lembrete| vec![Operacao::DefinirLembrete(UM, l.clone())];
    let criou = t.gravar(vec![Operacao::CriarLembrete(UM, a.clone())])?;
    let editou = t.gravar(definir(&b))?;
    let apagou = t.gravar(definir(&apagado(&b, hoje)))?;
    t.outra()?;
    t.recusa(criou, segunda(), Impedimento::LembreteMudou)?;
    t.recusa(editou, segunda(), Impedimento::LembreteMudou)?;
    // cada uma volta a poder quando o lembrete volta a ficar como ela o deixou
    let voltou = t.desfazer(apagou, segunda())?;
    assert_eq!(t.banco.estado().lembretes[&UM], b);
    t.recusa(criou, segunda(), Impedimento::LembreteMudou)?;
    // apagado de novo na terça, com a data dela
    let terca = segunda().tomorrow()?;
    t.outra()?;
    t.desfazer(voltou, terca)?;
    assert_eq!(
        t.banco.estado().lembretes[&UM],
        apagado(&b, terca.date()),
        "a data de quando saiu"
    );
    t.outra()?;
    t.desfazer(apagou, terca)?;
    t.desfazer(editou, terca)?;
    assert_eq!(t.banco.estado().lembretes[&UM], a);
    assert_eq!(t.linha(criou, terca)?.impedimento, None);
    // editado de novo para o mesmo, a escolha que vale é a de depois
    let primeira = t.gravar(definir(&b))?;
    t.gravar(definir(&a))?;
    t.gravar(definir(&b))?;
    t.outra()?;
    t.recusa(primeira, terca, Impedimento::LembreteMudou)
}

#[test]
fn criar_com_vez_feita() -> R {
    let mut t = novo()?;
    let hoje = segunda().date();
    let vez = feito(UM, SABADO, hoje, false);
    let criou = t.gravar(vec![Operacao::CriarLembrete(UM, lista("L", AULA, None))])?;
    let concluiu = t.gravar(vec![Operacao::MarcarLembrete(vez)])?;
    t.outra()?;
    t.recusa(criou, segunda(), Impedimento::LembreteMudou)?;
    t.desfazer(concluiu, segunda())?;
    let tirou = t.desfazer(criou, segunda())?;
    // trazido de volta e concluído, tirar de novo é a mesma criação desfeita
    t.outra()?;
    let voltou = t.desfazer(tirou, segunda())?;
    t.gravar(vec![Operacao::MarcarLembrete(vez)])?;
    t.outra()?;
    t.recusa(voltou, segunda(), Impedimento::LembreteMudou)
}

/// D16: o número não volta a ser usado, e o Desfazer comum tira de vez.
#[test]
fn criacao_desfeita_guarda_o_numero() -> R {
    let mut t = novo()?;
    let hoje = segunda().date();
    let l = lista("Lista", AULA, Some(MAT));
    let criou = t.gravar(vec![Operacao::CriarLembrete(UM, l.clone())])?;
    t.outra()?;
    let desfez = t.desfazer(criou, segunda())?;
    assert_eq!(t.banco.estado().lembretes, [(UM, apagado(&l, hoje))].into());
    assert_eq!(proximo_lembrete(t.banco.estado()), LembreteId(2));
    t.gravar(vec![Operacao::CriarLembrete(
        LembreteId(2),
        questao("Q", MAT),
    )])?;
    t.outra()?;
    t.recusa(criou, segunda(), Impedimento::JaDesfeita)?;
    t.desfazer(desfez, segunda())?;
    assert_eq!(t.banco.estado().lembretes[&UM], l);

    let mut t = novo()?;
    let criou = t.gravar(vec![Operacao::CriarLembrete(UM, l)])?;
    assert_eq!(t.banco.desfazer_lote(criou, segunda())?, criou);
    assert!(t.banco.estado().lembretes.is_empty());
    Ok(())
}

#[test]
fn categoria_mudou_ou_em_uso() -> R {
    let mut t = novo()?;
    let hoje = segunda().date();
    let criou = t.gravar(vec![Operacao::CriarCategoria(ANKI, categoria("Anki"))])?;
    let editou = t.gravar(vec![Operacao::DefinirCategoria(ANKI, categoria("Cartões"))])?;
    let de_novo = t.gravar(vec![Operacao::DefinirCategoria(ANKI, categoria("Baralho"))])?;
    t.outra()?;
    t.recusa(criou, segunda(), Impedimento::CategoriaMudou)?;
    t.recusa(editou, segunda(), Impedimento::CategoriaMudou)?;
    t.desfazer(de_novo, segunda())?;
    // outra tomou o nome de antes
    let outra = t.gravar(vec![Operacao::CriarCategoria(
        CategoriaId(3),
        categoria("anki"),
    )])?;
    t.outra()?;
    t.recusa(editou, segunda(), Impedimento::NomeDeCategoriaRepetido)?;
    t.desfazer(outra, segunda())?;
    t.desfazer(editou, segunda())?;
    assert_eq!(t.banco.estado().categorias[&ANKI], categoria("Anki"));

    let l = lista("Lista", ANKI, None);
    t.gravar(vec![Operacao::CriarLembrete(UM, l.clone())])?;
    t.recusa(criou, segunda(), Impedimento::CategoriaEmUso)?;
    t.gravar(vec![Operacao::DefinirLembrete(UM, apagado(&l, hoje))])?;
    t.recusa(criou, segunda(), Impedimento::CategoriaEmUso)?;
    // sem lembrete nela, sai
    t.gravar(vec![Operacao::DefinirLembrete(
        UM,
        lista("Lista", AULA, None),
    )])?;
    t.desfazer(criou, segunda())?;
    assert!(!t.banco.estado().categorias.contains_key(&ANKI));
    Ok(())
}

/// Mudou e voltou a ficar igual: vale a escolha de depois.
#[test]
fn categoria_que_voltou_a_ficar_igual() -> R {
    let mut t = novo()?;
    let definir = |nome| vec![Operacao::DefinirCategoria(ANKI, categoria(nome))];
    t.gravar(vec![Operacao::CriarCategoria(ANKI, categoria("Anki"))])?;
    let primeira = t.gravar(definir("Cartões"))?;
    t.gravar(definir("Anki"))?;
    t.gravar(definir("Cartões"))?;
    t.outra()?;
    t.recusa(primeira, segunda(), Impedimento::CategoriaMudou)
}

const DIA_11: Date = d(2027, 1, 11);
const DIA_18: Date = d(2027, 1, 18);

impl Teste {
    /// Marca a vez do próprio dia, como a tela.
    fn marcar(&mut self, dia: Date, errou: bool) -> Result<u64, Erro> {
        let ops = lembretes::marcar(self.banco.estado(), UM, dia, errou, dia)?;
        self.gravar(ops)
    }

    /// As linhas de todos os cartões em `dia`.
    fn nos_cartoes(&self, dia: Date) -> Vec<(Date, EstadoDaLinha)> {
        let lido = lembretes::ler(self.banco.estado(), as_h(dia, 12));
        let cartoes = [lido.hoje, lido.questoes, lido.esta_semana, lido.longo];
        let linhas = cartoes.into_iter().flatten().chain(lido.encerrados);
        linhas.map(|l| (l.vez, l.estado)).collect()
    }
}

/// O lembrete de segunda, 4, com esta repetição, como a janela o pede.
fn dados_da_janela(repete: Repeticao) -> DadosDoLembrete {
    DadosDoLembrete {
        texto: "Lista".into(),
        referencia: String::new(),
        materia: None,
        tipo: TipoDeLembrete::Tarefa {
            categoria: AULA,
            desde: segunda().date(),
            repete,
            ate: None,
        },
    }
}

/// A questão que errou depois não some por uma linha antiga que a marcaria como refeita.
#[test]
fn refeita_antiga_nao_esconde_o_erro_de_depois() -> R {
    for pelo_historico in [false, true] {
        let mut t = novo()?;
        t.gravar(vec![Operacao::CriarLembrete(UM, questao("Q", MAT))])?;
        let refez = t.marcar(DIA_11, false)?;
        let desmarcou = if pelo_historico {
            t.outra()?;
            t.desfazer(refez, as_h(DIA_11, 12))?
        } else {
            let ops = lembretes::desmarcar(t.banco.estado(), UM, DIA_11, DIA_11)?;
            t.gravar(ops)?
        };
        let errou = t.marcar(DIA_18, true)?;
        t.outra()?;
        let agora = as_h(DIA_18, 12);
        t.recusa(desmarcou, agora, Impedimento::LembreteMudou)?;
        assert_eq!(
            t.nos_cartoes(DIA_18),
            [(DIA_18, EstadoDaLinha::ErrouDeNovo)]
        );
        // sem o erro de depois, volta a poder
        let tirou = t.desfazer(errou, agora)?;
        t.desfazer(desmarcou, agora)?;
        assert_eq!(t.nos_cartoes(DIA_18), []);
        // e então o erro é que não volta: a questão já foi refeita antes dele
        t.outra()?;
        t.recusa(tirou, agora, Impedimento::LembreteMudou)?;
    }
    Ok(())
}

/// A volta a "Não repete" com a data já feita sai dos cartões, como todo lembrete de uma vez só já
/// feito; desfazer de novo traz a série.
#[test]
fn edicao_volta_ao_que_ja_foi_feito() -> R {
    let mut t = novo()?;
    let hoje = segunda().date();
    let ops = lembretes::salvar(
        t.banco.estado(),
        None,
        dados_da_janela(Repeticao::Nao),
        hoje,
    )?;
    t.gravar(ops)?;
    t.marcar(hoje, false)?;
    let mostrado = Mostrado {
        id: UM,
        lembrete: t.banco.estado().lembretes[&UM].clone(),
        vez: hoje,
    };
    let semanal = dados_da_janela(Repeticao::TodaSemana);
    let ops = lembretes::salvar(t.banco.estado(), Some(mostrado), semanal, hoje)?;
    let editou = t.gravar(ops)?;
    t.outra()?;
    let da_serie = [(DIA_11, EstadoDaLinha::Aberta)];
    assert_eq!(t.nos_cartoes(DIA_11), da_serie);
    let desfez = t.desfazer(editou, as_h(DIA_11, 12))?;
    assert_eq!(t.nos_cartoes(DIA_11), []);
    assert_eq!(t.banco.estado().lembretes_feitos.len(), 1);
    t.outra()?;
    t.desfazer(desfez, as_h(DIA_11, 12))?;
    assert_eq!(t.nos_cartoes(DIA_11), da_serie);
    Ok(())
}

/// Uma série semanal como a tela a grava, com as linhas de concluir desfeitas fora de ordem.
#[test]
fn serie_desfeita_fora_de_ordem() -> R {
    let mut t = novo()?;
    let dia_4 = segunda().date();
    let semanal = dados_da_janela(Repeticao::TodaSemana);
    let ops = lembretes::salvar(t.banco.estado(), None, semanal, dia_4)?;
    let criou = t.gravar(ops)?;
    let quatro = t.marcar(dia_4, false)?;
    let onze = t.marcar(DIA_11, false)?;
    let dezoito = t.marcar(DIA_18, false)?;
    t.outra()?;
    let agora = as_h(DIA_18, 12);
    let feita = [(DIA_18, EstadoDaLinha::Feita)];
    let aberta = [(DIA_18, EstadoDaLinha::Aberta)];
    assert_eq!(t.nos_cartoes(DIA_18), feita);
    // a do meio não mexe na de hoje, e volta mesmo com uma marcada depois dela
    let desfez = t.desfazer(onze, agora)?;
    assert_eq!(t.nos_cartoes(DIA_18), feita);
    t.outra()?;
    t.desfazer(desfez, agora)?;
    let vezes = |t: &Teste| -> Vec<Date> {
        let feitos = t.banco.estado().lembretes_feitos.iter();
        feitos.map(|f| f.vez).collect()
    };
    assert_eq!(vezes(&t), [dia_4, DIA_11, DIA_18]);
    t.desfazer(dezoito, agora)?;
    assert_eq!(t.nos_cartoes(DIA_18), aberta);
    t.desfazer(quatro, agora)?;
    assert_eq!(vezes(&t), [DIA_11]);
    assert_eq!(t.nos_cartoes(DIA_18), aberta);
    // a criação espera a última vez marcada, que se desfaz de novo
    t.outra()?;
    t.recusa(criou, agora, Impedimento::LembreteMudou)?;
    t.desfazer(onze, agora)?;
    t.desfazer(criou, agora)?;
    assert_eq!(t.nos_cartoes(DIA_18), []);
    Ok(())
}

#[test]
fn materia_usada_so_por_um_lembrete() -> R {
    let mut t = novo()?;
    let criou = t.na_rotina(&criar("Redação"), segunda())?;
    let l = questao("Questão 12", NOVA);
    t.gravar(vec![Operacao::CriarLembrete(UM, l.clone())])?;
    t.recusa(criou, segunda(), Impedimento::MateriaEmUso)?;
    let hoje = segunda().date();
    t.gravar(vec![Operacao::DefinirLembrete(UM, apagado(&l, hoje))])?;
    t.recusa(criou, segunda(), Impedimento::MateriaEmUso)
}

/// A matéria e a categoria do lembrete saem do plano, e o número delas pode passar para outras: as
/// linhas antigas não o ligam a elas.
#[test]
fn linha_antiga_com_a_materia_que_saiu() -> R {
    for outra_no_lugar in [false, true] {
        let mut t = novo()?;
        let materia = t.na_rotina(&criar("Redação"), segunda())?;
        t.gravar(vec![Operacao::CriarLembrete(UM, questao("Q", NOVA))])?;
        let editou = t.gravar(vec![Operacao::DefinirLembrete(UM, questao("Q", MAT))])?;
        t.desfazer(materia, segunda())?;
        if outra_no_lugar {
            t.na_rotina(&criar("Filosofia"), segunda())?;
            assert_eq!(t.banco.estado().materias[&NOVA].nome, "Filosofia");
        }
        t.outra()?;
        t.recusa(editou, segunda(), Impedimento::MateriaSaiu)?;

        let mut t = novo()?;
        let anki = |nome| vec![Operacao::CriarCategoria(ANKI, categoria(nome))];
        let criou = t.gravar(anki("Anki"))?;
        t.gravar(vec![Operacao::CriarLembrete(UM, lista("L", ANKI, None))])?;
        let editou = t.gravar(vec![Operacao::DefinirLembrete(UM, lista("L", AULA, None))])?;
        let tirou = t.desfazer(criou, segunda())?;
        if outra_no_lugar {
            // com o mesmo nome e o mesmo ícone, e ainda assim outra
            let de_novo = t.gravar(anki("Anki"))?;
            t.outra()?;
            t.recusa(tirou, segunda(), Impedimento::CategoriaMudou)?;
            // e quando a outra também sai, como na matéria
            t.desfazer(de_novo, segunda())?;
            t.recusa(tirou, segunda(), Impedimento::CategoriaMudou)?;
        }
        t.outra()?;
        t.recusa(editou, segunda(), Impedimento::CategoriaSaiu)?;
    }
    Ok(())
}

/// A matéria apagada na Configuração continua no plano: a edição volta a ela.
#[test]
fn edicao_volta_a_materia_apagada() -> R {
    let mut t = novo()?;
    t.gravar(vec![Operacao::CriarLembrete(UM, questao("Q", FIS))])?;
    let editou = t.gravar(vec![Operacao::DefinirLembrete(UM, questao("Q", MAT))])?;
    t.na_rotina(&APAGAR_FIS, segunda())?;
    t.desfazer(editou, segunda())?;
    assert_eq!(t.banco.estado().lembretes[&UM], questao("Q", FIS));
    Ok(())
}

/// Um plano importado com os mesmos números: nenhuma linha antiga alcança o que é dele.
#[test]
fn linha_antiga_de_outro_plano() -> R {
    let mut t = novo()?;
    let hoje = segunda().date();
    let vez = feito(UM, SABADO, hoje, false);
    let outro_dia = feito(UM, hoje, hoje, false);
    let l = lista("Lista", ANKI, None);
    let anki = t.gravar(vec![Operacao::CriarCategoria(ANKI, categoria("Anki"))])?;
    let criou = t.gravar(vec![Operacao::CriarLembrete(UM, l)])?;
    t.gravar(vec![Operacao::MarcarLembrete(outro_dia)])?;
    let desmarcou = t.gravar(vec![Operacao::DesmarcarLembrete(outro_dia)])?;
    let copia = t.banco.estado().clone();
    let concluiu = t.gravar(vec![Operacao::MarcarLembrete(vez)])?;
    let com_a_vez = t.banco.estado().clone();
    for plano in [com_a_vez, copia] {
        t.banco.importar(Autor::Pessoa, plano)?;
        t.outra()?;
        t.recusa(concluiu, segunda(), Impedimento::LembreteMudou)?;
        t.recusa(desmarcou, segunda(), Impedimento::LembreteMudou)?;
        t.recusa(criou, segunda(), Impedimento::LembreteMudou)?;
        t.recusa(anki, segunda(), Impedimento::CategoriaMudou)?;
    }
    Ok(())
}

/// No plano importado, um lembrete com o mesmo número e o mesmo texto é criado, e a criação, desfeita:
/// ele fica como a linha antiga de apagar deixou o outro, e ainda assim ela não o traz de volta.
#[test]
fn apagado_igual_de_outro_plano() -> R {
    let mut t = novo()?;
    let vazio = t.banco.estado().clone();
    let l = questao("Q", MAT);
    let criar = || vec![Operacao::CriarLembrete(UM, l.clone())];
    t.gravar(criar())?;
    let hoje = segunda().date();
    let apagou = t.gravar(vec![Operacao::DefinirLembrete(UM, apagado(&l, hoje))])?;
    t.banco.importar(Autor::Pessoa, vazio)?;
    let criou = t.gravar(criar())?;
    t.outra()?;
    t.desfazer(criou, segunda())?;
    assert_eq!(t.banco.estado().lembretes[&UM], apagado(&l, hoje));
    t.recusa(apagou, segunda(), Impedimento::LembreteMudou)
}

/// A linha de lembrete ou categoria não responde o dia que passou, não espera a resposta e não
/// prende tarefa.
#[test]
fn lembrete_nao_mexe_no_dia_respondido() -> R {
    let mut t = novo()?;
    let hoje = segunda().date();
    let vez = feito(UM, SABADO, hoje, false);
    let [a, b] = ["Lista", "Lista 3"].map(|texto| lista(texto, AULA, None));
    t.gravar(vec![Operacao::CriarLembrete(UM, a.clone())])?;
    let editou = t.gravar(vec![Operacao::DefinirLembrete(UM, b)])?;
    let concluiu = t.gravar(vec![Operacao::MarcarLembrete(vez)])?;
    let anki = t.gravar(vec![Operacao::CriarCategoria(ANKI, categoria("Anki"))])?;
    let perfil = t.na_rotina(&perfil("Ana"), segunda())?;
    t.outra()?;
    // às 15:00 de segunda, sem nada aberto antes; e na terça, com a segunda por responder
    for (agora, por_responder) in [(as_h(hoje, 15), false), (as_h(hoje.tomorrow()?, 15), true)] {
        let ontem = ontem::ficou_de_ontem(t.banco.estado(), agora);
        assert_eq!(ontem.is_some(), por_responder);
        for (lote, volta) in [
            (editou, Operacao::DefinirLembrete(UM, a.clone())),
            (concluiu, Operacao::DesmarcarLembrete(vez)),
            (anki, Operacao::RemoverCategoria(ANKI)),
        ] {
            let novo = t.desfazer(lote, agora)?;
            assert_eq!(gravadas(&t, novo)?, [Operacao::DesfezLote(lote), volta]);
            t.banco.desfazer()?;
        }
    }
    // as outras linhas continuam a responder
    let novo = t.desfazer(perfil, as_h(hoje, 15))?;
    let ontem = Operacao::DefinirDiaResolvido(Some(hoje.yesterday()?));
    assert!(gravadas(&t, novo)?.contains(&ontem));
    Ok(())
}

/// Quem é cada número: ele passa para outra matéria, categoria ou lembrete quando o dono sai.
#[derive(Clone, Default)]
struct Donos {
    materias: BTreeMap<MateriaId, u64>,
    categorias: BTreeMap<CategoriaId, u64>,
    lembretes: BTreeMap<LembreteId, u64>,
}

fn donos_de<K: Ord + Copy, V>(
    agora: &BTreeMap<K, V>,
    eram: &BTreeMap<K, u64>,
    novo: impl Fn(&K) -> u64,
) -> BTreeMap<K, u64> {
    let dono = |id: &K| eram.get(id).copied().unwrap_or_else(|| novo(id));
    agora.keys().map(|id| (*id, dono(id))).collect()
}

impl Donos {
    /// Os donos em `p`; os números que não havia são do lote `lote` ou, se ele desfez outro, de quem
    /// os tinha antes daquele.
    fn depois(&self, p: &Plano, lote: u64, desfeito: Option<&Donos>) -> Donos {
        let quem = |era: Option<&u64>| era.copied().unwrap_or(lote);
        Donos {
            materias: donos_de(&p.materias, &self.materias, |id| {
                quem(desfeito.and_then(|d| d.materias.get(id)))
            }),
            categorias: donos_de(&p.categorias, &self.categorias, |id| {
                quem(desfeito.and_then(|d| d.categorias.get(id)))
            }),
            lembretes: donos_de(&p.lembretes, &self.lembretes, |id| {
                quem(desfeito.and_then(|d| d.lembretes.get(id)))
            }),
        }
    }

    /// O lembrete com o dono do número dele, da matéria e da categoria, sem a data em que foi
    /// apagado.
    fn retrato(&self, p: &Plano, id: LembreteId) -> Option<(Lembrete, [Option<u64>; 3])> {
        let mut l = p.lembretes.get(&id)?.clone();
        l.apagado = l.apagado.map(|_| Date::MIN);
        let donos = [
            self.lembretes.get(&id).copied(),
            l.materia.and_then(|m| self.materias.get(&m).copied()),
            categoria_do(&l).and_then(|c| self.categorias.get(&c).copied()),
        ];
        Some((l, donos))
    }
}

/// Um lote do banco com lembretes, o mesmo no banco sem eles, e como tudo estava antes.
struct Gemeo {
    com: u64,
    sem: Option<u64>,
    antes: Plano,
    donos: Donos,
}

/// O mesmo plano em dois bancos: um com lembretes no meio dos outros passos, e o outro sem.
struct Gemeos {
    com: Teste,
    sem: Teste,
    lotes: Vec<Gemeo>,
    donos: Donos,
    agora: DateTime,
}

impl Gemeos {
    fn novos() -> Result<Gemeos, Box<dyn Error>> {
        let (com, sem) = (novo()?, novo()?);
        let donos = Donos::default().depois(com.banco.estado(), 0, None);
        Ok(Gemeos {
            com,
            sem,
            lotes: Vec::new(),
            donos,
            agora: segunda(),
        })
    }

    fn anotar(&mut self, com: u64, sem: Option<u64>, antes: Plano, desfeito: Option<&Donos>) {
        let donos = self.donos.depois(self.com.banco.estado(), com, desfeito);
        self.lotes.push(Gemeo {
            com,
            sem,
            antes,
            donos: std::mem::replace(&mut self.donos, donos),
        });
    }

    /// Grava nos dois; o que é só de lembrete, só no primeiro.
    fn gravar(&mut self, ops: &[Operacao]) {
        let antes = self.com.banco.estado().clone();
        let com = self.com.gravar(ops.to_vec());
        let sem = if so_lembretes(ops) {
            None
        } else {
            let sem = self.sem.gravar(ops.to_vec());
            assert_eq!(com.is_ok(), sem.is_ok(), "{com:?} {sem:?}");
            sem.ok()
        };
        if let Ok(com) = com {
            self.anotar(com, sem, antes, None);
        }
    }

    /// Importa, em cada um, o próprio plano: os mesmos números passam a ser de outros.
    fn importar(&mut self) -> R {
        let antes = self.com.banco.estado().clone();
        let com = self.com.banco.importar(Autor::Pessoa, antes.clone());
        let plano = self.sem.banco.estado().clone();
        let sem = self.sem.banco.importar(Autor::Pessoa, plano);
        assert_eq!(com.is_ok(), sem.is_ok(), "{com:?} {sem:?}");
        if com.is_ok() {
            let com = *self.com.banco.historico()?.last().ok_or("sem lote")?;
            let sem = self.sem.banco.historico()?.last().copied();
            self.anotar(com, sem, antes, None);
            self.donos = Donos::default().depois(self.com.banco.estado(), com, None);
        }
        Ok(())
    }

    /// O Desfazer comum.
    fn ctrl_z(&mut self) -> R {
        let Some(ultimo) = self.lotes.pop() else {
            return Ok(());
        };
        assert_eq!(self.com.banco.desfazer()?, Some(ultimo.com));
        if ultimo.sem.is_some() {
            assert_eq!(self.sem.banco.desfazer()?, ultimo.sem);
        }
        assert_eq!(self.com.banco.estado(), &ultimo.antes);
        self.donos = ultimo.donos;
        Ok(())
    }

    /// Desfaz uma linha antiga nos dois. Devolve o que aconteceu, para a conta.
    fn desfazer(&mut self, qual: usize) -> Result<&'static str, Box<dyn Error>> {
        if self.lotes.is_empty() {
            return Ok("nada");
        }
        let qual = qual % self.lotes.len();
        // para a linha não ser a mais nova, que é o Desfazer comum
        let resolvido = self.com.banco.estado().dia_resolvido;
        self.gravar(&[Operacao::DefinirDiaResolvido(resolvido)]);
        let (com, sem) = (self.lotes[qual].com, self.lotes[qual].sem);
        let ops = gravadas(&self.com, com)?;
        let antes = self.com.banco.estado().clone();
        let feito = self.com.banco.desfazer_lote(com, self.agora);
        let usada = |p: &Plano| {
            ops.iter().any(|op| {
                matches!(op, Operacao::CriarMateria(id, _)
                    if p.lembretes.values().any(|l| l.materia == Some(*id)))
            })
        };
        let novo = match (feito, sem) {
            (Ok(novo), None) => (novo, None),
            (Ok(novo), Some(sem)) => (novo, Some(self.sem.banco.desfazer_lote(sem, self.agora)?)),
            (Err(Erro::NaoDesfaz(i)), None) => return Ok(motivo(i)),
            // a única diferença entre os dois
            (Err(Erro::NaoDesfaz(Impedimento::MateriaEmUso)), Some(_)) if usada(&antes) => {
                return Ok("usada por lembrete");
            }
            (Err(e), Some(sem)) => {
                let outro = self.sem.banco.desfazer_lote(sem, self.agora);
                assert_eq!(format!("{:?}", Err::<u64, _>(e)), format!("{outro:?}"));
                return Ok("outra recusa");
            }
            (Err(e), None) => return Err(format!("{com}: {e:?}").into()),
        };
        let desfeito = self.lotes[qual].donos.clone();
        self.anotar(novo.0, novo.1, antes, Some(&desfeito));
        self.conferir(qual, &ops);
        Ok(if sem.is_none() { "lembrete" } else { "outra" })
    }

    /// Uma matéria ou uma categoria nova, um lembrete que passa por ela e a criação dela desfeita;
    /// às vezes, outra no lugar. No fim, a linha da edição do lembrete. Solto, o sorteio quase nunca
    /// chega lá.
    fn trocar_o_dono(&mut self, sorte: u8) -> Result<&'static str, Box<dyn Error>> {
        let p = self.com.banco.estado().clone();
        let id = proximo_lembrete(&p);
        let (criar, com, sem) = if sorte.is_multiple_of(2) {
            let nova = MateriaId(p.materias.keys().next_back().map_or(1, |m| m.0 + 1));
            let nome = criar(&format!("M{}", sorte / 4));
            let Ok((ops, _)) = rotina::mudar(&p, &nome, self.agora) else {
                return Ok("nome repetido");
            };
            (ops, questao("X", nova), questao("X", MAT))
        } else {
            let nova = CategoriaId(p.categorias.keys().next_back().map_or(1, |c| c.0 + 1));
            let nome = categoria(&format!("T{}", sorte / 4));
            let ops = vec![Operacao::CriarCategoria(nova, nome)];
            (ops, lista("X", nova, None), lista("X", AULA, None))
        };
        let criou = self.lotes.len();
        self.gravar(&criar);
        self.gravar(&[Operacao::CriarLembrete(id, com)]);
        let editou = self.lotes.len();
        self.gravar(&[Operacao::DefinirLembrete(id, sem)]);
        if editou != criou + 2 {
            return Ok("nome repetido");
        }
        self.desfazer(criou)?;
        if (sorte / 2).is_multiple_of(2) {
            self.gravar(&criar);
        }
        self.desfazer(editou)
    }

    /// Cada lembrete da linha está como antes dela, com a mesma matéria e a mesma categoria; os outros
    /// não mudaram.
    fn conferir(&self, qual: usize, ops: &[Operacao]) {
        let agora = self.com.banco.estado();
        let (linha, volta) = (&self.lotes[qual], &self.lotes[self.lotes.len() - 1]);
        for id in agora.lembretes.keys().chain(volta.antes.lembretes.keys()) {
            let ficou = self.donos.retrato(agora, *id);
            let da_linha = ops.iter().any(|op| {
                matches!(op, Operacao::CriarLembrete(x, _) | Operacao::DefinirLembrete(x, _)
                    if x == id)
            });
            let mut era = if da_linha {
                linha.donos.retrato(&linha.antes, *id)
            } else {
                volta.donos.retrato(&volta.antes, *id)
            };
            if da_linha && era.is_none() {
                // a criação: o lembrete fica, apagado
                era = volta.donos.retrato(&volta.antes, *id);
                if let Some((l, _)) = &mut era {
                    l.apagado = Some(Date::MIN);
                }
            }
            assert_eq!(ficou, era, "{id:?} em {ops:?}");
        }
        for op in ops {
            let mesmo = match op {
                Operacao::MarcarLembrete(f) | Operacao::DesmarcarLembrete(f) => {
                    linha.donos.lembretes.get(&f.lembrete) == self.donos.lembretes.get(&f.lembrete)
                }
                Operacao::DefinirCategoria(id, _) => {
                    linha.antes.categorias.get(id) == agora.categorias.get(id)
                        && linha.donos.categorias.get(id) == self.donos.categorias.get(id)
                }
                _ => true,
            };
            assert!(mesmo, "outro com o mesmo número: {op:?}");
        }
    }

    /// Os dois mostram o mesmo plano, a mesma previsão e o mesmo "Ficou de ontem".
    fn iguais(&self) -> R {
        let [com, sem] = [&self.com, &self.sem].map(|t| t.banco.estado());
        coerente(com)?;
        assert_eq!(sem_lembretes(com), sem_lembretes(sem));
        let hoje = self.agora.date();
        assert_eq!(motor::encaixar(com, hoje), motor::encaixar(sem, hoje));
        assert_eq!(
            ontem::ficou_de_ontem(com, self.agora),
            ontem::ficou_de_ontem(sem, self.agora)
        );
        Ok(())
    }
}

fn motivo(i: Impedimento) -> &'static str {
    match i {
        Impedimento::LembreteMudou => "LembreteMudou",
        Impedimento::VezDesmarcada => "VezDesmarcada",
        Impedimento::MateriaSaiu => "MateriaSaiu",
        Impedimento::CategoriaSaiu => "CategoriaSaiu",
        Impedimento::CategoriaMudou => "CategoriaMudou",
        Impedimento::CategoriaEmUso => "CategoriaEmUso",
        Impedimento::NomeDeCategoriaRepetido => "NomeDeCategoriaRepetido",
        Impedimento::JaDesfeita => "JaDesfeita",
        outro => panic!("{outro:?} numa linha de lembrete"),
    }
}

fn historia_com_lembretes(semente: u64, conta: &mut Conta) -> R {
    let sorte = &mut Sorte::da_semente(semente);
    let mut gemeos = Gemeos::novos()?;
    for _ in 0..24 {
        let mut byte = || u8::try_from(sorte.n(256)).unwrap_or(0);
        let (qual, a, b, c) = (byte(), byte(), byte(), byte());
        let passo = match qual % 32 {
            0..=11 => Passo::Lembrete(a, b, c),
            12..=14 => Passo::CriarMateria(a),
            15 => passo_sorteado(sorte),
            16 => Passo::Marcar,
            17 => {
                gemeos.importar()?;
                continue;
            }
            18 | 19 => {
                gemeos.ctrl_z()?;
                continue;
            }
            21 | 22 => {
                *conta.entry(gemeos.trocar_o_dono(a)?).or_default() += 1;
                gemeos.iguais()?;
                continue;
            }
            20 => {
                gemeos.agora = gemeos.agora.saturating_add(jiff::Span::new().hours(a % 20));
                if b % 2 == 0
                    && ontem::ficou_de_ontem(gemeos.sem.banco.estado(), gemeos.agora).is_some()
                {
                    let ops = ontem::resolver(gemeos.sem.banco.estado(), &[], gemeos.agora)?;
                    gemeos.gravar(&ops);
                }
                continue;
            }
            _ => {
                let linha = usize::from(a) * 256 + usize::from(b);
                *conta.entry(gemeos.desfazer(linha)?).or_default() += 1;
                gemeos.iguais()?;
                continue;
            }
        };
        if let Some(ops) = operacoes_do_passo(gemeos.com.banco.estado(), &passo, gemeos.agora) {
            gemeos.gravar(&ops);
            gemeos.iguais()?;
        }
    }
    while !gemeos.lotes.is_empty() {
        gemeos.ctrl_z()?;
    }
    gemeos.iguais()
}

/// Com lembretes no meio, também desfeitos pelo Histórico, o plano é o mesmo que sem eles; e nenhuma
/// linha antiga alcança o lembrete, a matéria ou a categoria errada.
/// `HISTORIAS=1000 BASE=1000` roda outras, uma vez só.
#[test]
fn nao_mexe_no_plano() -> R {
    let numero = |nome: &str, padrao: u64| -> Result<u64, Box<dyn Error>> {
        std::env::var(nome).map_or(Ok(padrao), |n| Ok(n.parse()?))
    };
    let tipos = [
        "lembrete",
        "outra",
        "LembreteMudou",
        "MateriaSaiu",
        "CategoriaSaiu",
        "CategoriaMudou",
        "usada por lembrete",
    ];
    sorteado::rodar_com(
        numero("BASE", 0)?,
        numero("HISTORIAS", 100)?,
        4,
        historia_com_lembretes,
        &tipos,
    )
}

// ---------- as revisões (tarefa 1 do plano 13) ----------

fn resposta(assunto: u32, dia: Date, resposta: RespostaDaRevisao) -> RevisaoRespondida {
    RevisaoRespondida {
        assunto: AssuntoId(assunto),
        dia,
        resposta,
    }
}

/// As três respostas, a desmarcada e os intervalos: a linha de cada um, e o Desfazer dela e o Refazer
/// depois de reabrir o banco, com e sem "Ficou de ontem" por responder. O lote é só a volta: não
/// responde o dia que passou nem prende tarefa.
#[test]
fn um_de_cada_da_revisao() -> R {
    use RespostaDaRevisao::{Dispensou, Revisou, VaiRever};
    let mut t = novo()?;
    let hoje = segunda().date();
    let [um, dois, tres] = [
        resposta(1001, hoje, Revisou),
        resposta(1002, hoje, VaiRever),
        resposta(3001, hoje, Dispensou),
    ];
    let quatro = resposta(1003, hoje, VaiRever);
    t.gravar(vec![Operacao::MarcarRevisao(quatro)])?;
    let passos = [
        (Operacao::MarcarRevisao(um), Operacao::DesmarcarRevisao(um)),
        (
            Operacao::MarcarRevisao(dois),
            Operacao::DesmarcarRevisao(dois),
        ),
        (
            Operacao::MarcarRevisao(tres),
            Operacao::DesmarcarRevisao(tres),
        ),
        (
            Operacao::DesmarcarRevisao(quatro),
            Operacao::MarcarRevisao(quatro),
        ),
        (
            Operacao::DefinirIntervalos(Some(vec![1, 7, 15])),
            Operacao::DefinirIntervalos(None),
        ),
    ];
    let mut lotes = Vec::new();
    for (op, volta) in passos {
        lotes.push((t.gravar(vec![op])?, volta));
    }
    let nome = |t: &Teste, id| {
        let mut assuntos = t.banco.estado().filas.values().flatten();
        let achado = assuntos.find(|a| a.id == AssuntoId(id));
        achado.map_or_else(String::new, |a| a.nome.clone())
    };
    let respondeu = |id, resposta| Acao::RespondeuRevisao {
        nome: nome(&t, id),
        resposta,
    };
    let acoes = [
        respondeu(1001, Revisou),
        respondeu(1002, VaiRever),
        respondeu(3001, Dispensou),
        Acao::DesmarcouRevisao {
            nome: nome(&t, 1003),
        },
        Acao::MudouIntervalos {
            intervalos: vec![1, 7, 15],
        },
    ];
    assert_eq!(t.acoes(5)?, acoes);
    t.outra()?;
    let caminho = t.pasta.join("bosco.db");
    for (agora, por_responder) in [(as_h(hoje, 15), false), (as_h(hoje.tomorrow()?, 15), true)] {
        let ontem = ontem::ficou_de_ontem(t.banco.estado(), agora);
        assert_eq!(ontem.is_some(), por_responder);
        for ((lote, volta), acao) in lotes.iter().zip(&acoes) {
            t.banco = Banco::abrir(&caminho)?;
            let novo = t.desfazer(*lote, agora)?;
            assert_eq!(
                gravadas(&t, novo)?,
                [Operacao::DesfezLote(*lote), volta.clone()]
            );
            assert_eq!(
                t.linha(novo, agora)?.acao,
                Acao::Desfez(Box::new(acao.clone()))
            );
            // o Desfazer dela também se desfaz pela linha, e tudo volta a ser como era
            t.outra()?;
            t.banco = Banco::abrir(&caminho)?;
            t.recusa(*lote, agora, Impedimento::JaDesfeita)?;
            t.desfazer(novo, agora)?;
            for _ in 0..3 {
                t.banco.desfazer()?;
            }
            assert_eq!(t.linha(*lote, agora)?.impedimento, None);
        }
    }
    Ok(())
}

#[test]
fn intervalos_mudaram_depois() -> R {
    let mut t = novo()?;
    let mudar = |dias: Option<&[u16]>| vec![Operacao::DefinirIntervalos(dias.map(<[u16]>::to_vec))];
    let primeira = t.gravar(mudar(Some(&[10])))?;
    let segunda_vez = t.gravar(mudar(Some(&[20])))?;
    t.outra()?;
    t.recusa(primeira, segunda(), Impedimento::IntervalosMudaram)?;
    // de novo os mesmos: a escolha que vale é a de depois
    let de_novo = t.gravar(mudar(Some(&[10])))?;
    t.outra()?;
    t.recusa(primeira, segunda(), Impedimento::IntervalosMudaram)?;
    t.desfazer(de_novo, segunda())?;
    t.desfazer(segunda_vez, segunda())?;
    assert_eq!(t.banco.estado().intervalos, Some(vec![10]));

    // os que valem, também quando são o padrão ou nenhum
    let padrao = t.gravar(mudar(None))?;
    t.gravar(mudar(Some(&[])))?;
    assert_eq!(
        t.acoes(2)?,
        [vec![7, 30], vec![]].map(|intervalos| Acao::MudouIntervalos { intervalos })
    );
    t.banco.desfazer()?;
    // outro plano, também no padrão: a linha é do de antes
    let plano = t.banco.estado().clone();
    assert_eq!(plano.intervalos, None);
    t.banco.importar(Autor::Pessoa, plano)?;
    t.outra()?;
    t.recusa(padrao, segunda(), Impedimento::IntervalosMudaram)?;
    Ok(())
}

/// A linha só vale com a resposta como ela a deixou.
#[test]
fn revisao_mudou_depois() -> R {
    use RespostaDaRevisao::{Revisou, VaiRever};
    let mut t = novo()?;
    let hoje = segunda().date();
    let revisou = resposta(1001, hoje, Revisou);
    let marcou = t.gravar(vec![Operacao::MarcarRevisao(revisou)])?;
    let desmarcou = t.gravar(vec![Operacao::DesmarcarRevisao(revisou)])?;
    t.outra()?;
    t.recusa(marcou, segunda(), Impedimento::RevisaoMudou)?;
    // outra resposta no mesmo dia: nenhuma das duas linhas mexe nela
    t.gravar(vec![Operacao::MarcarRevisao(resposta(
        1001, hoje, VaiRever,
    ))])?;
    t.outra()?;
    t.recusa(marcou, segunda(), Impedimento::RevisaoMudou)?;
    t.recusa(desmarcou, segunda(), Impedimento::RevisaoMudou)?;
    // num plano sem o assunto, não há o que marcar
    t.banco.desfazer()?;
    t.banco.desfazer()?;
    t.gravar(vec![apagar(1001)])?;
    t.outra()?;
    t.recusa(desmarcou, segunda(), Impedimento::RevisaoMudou)
}

/// Nenhuma linha antiga mexe na resposta do assunto que ficou com o número de outro: criado depois,
/// ou de outro plano.
#[test]
fn numero_reusado_na_revisao() -> R {
    let mut t = novo()?;
    let revisou = resposta(9000, segunda().date(), RespostaDaRevisao::Revisou);
    t.gravar(vec![inserir(9000, MAT, "X", None)])?;
    let marcou = t.gravar(vec![Operacao::MarcarRevisao(revisou)])?;
    let desmarcou = t.gravar(vec![Operacao::DesmarcarRevisao(revisou)])?;
    t.gravar(vec![apagar(9000)])?;
    t.gravar(vec![inserir(9000, MAT, "Y", None)])?;
    t.outra()?;
    t.recusa(desmarcou, segunda(), Impedimento::RevisaoMudou)?;
    let de_y = t.gravar(vec![Operacao::MarcarRevisao(revisou)])?;
    t.outra()?;
    t.recusa(marcou, segunda(), Impedimento::RevisaoMudou)?;
    let respondeu = |nome: &str| Acao::RespondeuRevisao {
        nome: nome.into(),
        resposta: RespostaDaRevisao::Revisou,
    };
    assert_eq!(t.linha(marcou, segunda())?.acao, respondeu("X"));
    assert_eq!(t.linha(de_y, segunda())?.acao, respondeu("Y"));
    // o mesmo plano importado: os números são de outros
    let plano = t.banco.estado().clone();
    t.banco.importar(Autor::Pessoa, plano)?;
    t.outra()?;
    t.recusa(de_y, segunda(), Impedimento::RevisaoMudou)
}

/// A resposta não mexe na fila: a linha vale também com a matéria apagada, como a de lembrete.
#[test]
fn revisao_de_materia_apagada() -> R {
    let mut t = novo()?;
    let revisou = resposta(3001, segunda().date(), RespostaDaRevisao::Revisou);
    let marcou = t.gravar(vec![Operacao::MarcarRevisao(revisou)])?;
    t.banco.aplicar_montando(Autor::Pessoa, |p| {
        let mut qui = p.materias[&QUI].clone();
        qui.apagada = Some(segunda().date());
        Ok(vec![Operacao::DefinirMateria(QUI, qui)])
    })?;
    t.desfazer(marcou, segunda())?;
    assert!(t.banco.estado().revisoes.is_empty());
    Ok(())
}

/// X apagado, Y criado com o número dele e com as `ops` de Y; depois "Criou Y" e "Apagou X"
/// desfeitos pelas linhas. Devolve o número com que X voltou e os lotes das `ops`.
fn volta_depois_do_outro(
    t: &mut Teste,
    ops: &[Operacao],
) -> Result<(AssuntoId, Vec<u64>), Box<dyn Error>> {
    t.gravar(vec![inserir(9000, MAT, "X", None)])?;
    let apagou = t.gravar(vec![apagar(9000)])?;
    let criou = t.gravar(vec![inserir(9000, MAT, "Y", None)])?;
    let lotes = ops.iter().map(|op| t.gravar(vec![op.clone()]));
    let lotes = lotes.collect::<Result<_, _>>()?;
    t.outra()?;
    t.desfazer(criou, segunda())?;
    t.desfazer(apagou, segunda())?;
    let mut fila = t.banco.estado().filas[&MAT].iter();
    let x = fila.find(|a| a.nome == "X").ok_or("X não voltou")?;
    Ok((x.id, lotes))
}

/// O número foi de outro, mesmo com a criação dele desfeita: o apagado volta com um novo, sem a
/// resposta que o outro deixou.
#[test]
fn apagado_volta_sem_a_resposta_do_outro() -> R {
    let mut t = novo()?;
    let revisou = resposta(9000, segunda().date(), RespostaDaRevisao::Revisou);
    let (x, _) = volta_depois_do_outro(&mut t, &[Operacao::MarcarRevisao(revisou)])?;
    let revisoes = &t.banco.estado().revisoes;
    assert_eq!(revisoes, &[revisou].into());
    assert!(revisoes.iter().all(|r| r.assunto != x));
    Ok(())
}

/// E a linha "Desmarcou" do outro não a traz de volta.
#[test]
fn apagado_volta_sem_a_resposta_desmarcada_do_outro() -> R {
    let mut t = novo()?;
    let revisou = resposta(9000, segunda().date(), RespostaDaRevisao::Revisou);
    let ops = [
        Operacao::MarcarRevisao(revisou),
        Operacao::DesmarcarRevisao(revisou),
    ];
    let (_, lotes) = volta_depois_do_outro(&mut t, &ops)?;
    t.outra()?;
    t.recusa(lotes[1], segunda(), Impedimento::RevisaoMudou)?;
    assert!(t.banco.estado().revisoes.is_empty());
    Ok(())
}

/// O mesmo com a tarefa feita do outro.
#[test]
fn apagado_volta_sem_a_feita_do_outro() -> R {
    let mut t = novo()?;
    let feita = Feita::from(Tarefa {
        dia: segunda().date(),
        bloco: 0,
        assunto: AssuntoId(9000),
        parte: 1,
    });
    let ops = [
        Operacao::MarcarFeita(feita),
        Operacao::DesmarcarFeita(feita),
    ];
    let (_, lotes) = volta_depois_do_outro(&mut t, &ops)?;
    t.outra()?;
    t.recusa(lotes[1], segunda(), Impedimento::TarefaMudou)?;
    assert_eq!(t.banco.estado().feitas, []);
    Ok(())
}

/// A troca de matéria tira e põe o mesmo assunto: desfeita, as linhas antigas dele ainda valem, e o
/// número é o mesmo.
#[test]
fn troca_de_materia_desfeita_guarda_o_numero() -> R {
    let mut t = novo()?;
    let revisou = resposta(1001, segunda().date(), RespostaDaRevisao::Revisou);
    // "Apagou" desfeito duas vezes: a linha entre as duas ainda vale, e também devolve o assunto
    let apagou = t.gravar(vec![apagar(1001)])?;
    t.outra()?;
    let voltou = t.desfazer(apagou, segunda())?;
    t.outra()?;
    let tirou = t.desfazer(voltou, segunda())?;
    t.outra()?;
    t.desfazer(apagou, segunda())?;
    let respondeu = t.gravar(vec![Operacao::MarcarRevisao(revisou)])?;
    let atual = t.banco.estado().filas[&MAT][0].clone();
    assert_eq!(atual.id, AssuntoId(1001));
    let m = MudancaNaFila::Editar {
        assunto: atual.id,
        dados: DadosDoAssunto {
            materia: QUI,
            ..dados(&atual)
        },
        lugar: None,
    };
    let trocou = t.na_fila(&m, segunda())?;
    assert!(t.fila(QUI).contains(&1001));
    t.outra()?;
    t.desfazer(trocou, segunda())?;
    t.desfazer(respondeu, segunda())?;
    assert!(t.banco.estado().revisoes.is_empty());
    t.gravar(vec![apagar(1001)])?;
    t.outra()?;
    t.desfazer(tirou, segunda())?;
    assert_eq!(t.fila(MAT), [1001, 1002, 1003, 1004]);
    Ok(())
}

// ---------- os simulados (tarefa 1 do plano 14) ----------

const ENEM: CategoriaDeSimuladoId = CategoriaDeSimuladoId(1);
const TREINO: CategoriaDeSimuladoId = CategoriaDeSimuladoId(2);
const S1: SimuladoId = SimuladoId(1);

fn criar_categoria(id: CategoriaDeSimuladoId, c: CategoriaDeSimulado) -> Vec<Operacao> {
    vec![Operacao::CriarCategoriaDeSimulado(id, c)]
}

fn definir_categoria(id: CategoriaDeSimuladoId, c: CategoriaDeSimulado) -> Vec<Operacao> {
    vec![Operacao::DefinirCategoriaDeSimulado(id, c)]
}

fn registrar(id: u32, s: Simulado) -> Vec<Operacao> {
    vec![Operacao::CriarSimulado(SimuladoId(id), s)]
}

fn editar_simulado(id: u32, s: Simulado) -> Vec<Operacao> {
    vec![Operacao::DefinirSimulado(SimuladoId(id), s)]
}

fn escondida(mut c: CategoriaDeSimulado) -> CategoriaDeSimulado {
    c.apagada = Some(segunda().date());
    c
}

fn sem(mut s: Simulado) -> Simulado {
    s.apagado = Some(segunda().date());
    s
}

/// `novo()` com a categoria "ENEM", de áreas 1 a 3.
fn com_enem() -> Result<Teste, Box<dyn Error>> {
    let mut t = novo()?;
    t.gravar(criar_categoria(ENEM, com_areas("ENEM", &[1, 2, 3])))?;
    Ok(t)
}

/// Cada lote, o que a linha dele grava ao ser desfeita e a ação. Os registros 2 e 3 são o `a`, e as
/// categorias 2 e 3, "Lista" e "UERJ".
fn passos_dos_simulados(a: Simulado, b: Simulado) -> Vec<(Vec<Operacao>, Vec<Operacao>, Acao)> {
    let (lista, uerj) = (TREINO, CategoriaDeSimuladoId(3));
    let prontas = (5..)
        .map(CategoriaDeSimuladoId)
        .zip([com_areas("Um", &[1]), inteira("Dois", None)]);
    let prontas: Vec<Operacao> = prontas
        .map(|(id, c)| Operacao::CriarCategoriaDeSimulado(id, c))
        .collect();
    let nome = String::from;
    vec![
        (
            registrar(1, a.clone()),
            editar_simulado(1, sem(a.clone())),
            Acao::RegistrouSimulado {
                prova: nome("ENEM 2011"),
            },
        ),
        (
            editar_simulado(2, b),
            editar_simulado(2, a.clone()),
            Acao::EditouSimulado {
                prova: nome("ENEM 2012"),
            },
        ),
        (
            editar_simulado(3, sem(a.clone())),
            editar_simulado(3, a),
            Acao::ApagouSimulado {
                prova: nome("ENEM 2011"),
            },
        ),
        (
            criar_categoria(CategoriaDeSimuladoId(4), inteira("Fatec", None)),
            definir_categoria(CategoriaDeSimuladoId(4), escondida(inteira("Fatec", None))),
            Acao::CriouCategoriaDeSimulado {
                nome: nome("Fatec"),
            },
        ),
        (
            definir_categoria(lista, inteira("Treino", Some(40))),
            definir_categoria(lista, inteira("Lista", None)),
            Acao::EditouCategoriaDeSimulado {
                nome: nome("Treino"),
            },
        ),
        (
            definir_categoria(uerj, escondida(inteira("UERJ", None))),
            definir_categoria(uerj, inteira("UERJ", None)),
            Acao::ApagouCategoriaDeSimulado { nome: nome("UERJ") },
        ),
        (
            prontas,
            [
                definir_categoria(CategoriaDeSimuladoId(6), escondida(inteira("Dois", None))),
                definir_categoria(CategoriaDeSimuladoId(5), escondida(com_areas("Um", &[1]))),
            ]
            .concat(),
            Acao::CriouCategoriasDoEnem,
        ),
    ]
}

/// O plano com o dia de tudo o que foi apagado trocado por `dia`, e sem os dias especiais.
fn sem_datas(p: &Plano, dia: Date) -> Plano {
    let mut p = p.clone();
    p.dias_especiais.clear();
    for s in p.simulados.values_mut() {
        s.apagado = s.apagado.map(|_| dia);
    }
    for c in p.categorias_de_simulado.values_mut() {
        c.apagada = c.apagada.map(|_| dia);
    }
    p
}

/// Como `um_de_cada_da_revisao`, com as sete ações. Cada lote mexe num número só dele, para todas as
/// linhas poderem ser desfeitas.
#[test]
fn um_de_cada_dos_simulados() -> R {
    let mut t = com_enem()?;
    let [a, b] = ["ENEM 2011", "ENEM 2012"].map(|prova| simulado(prova, &[(1, 30, 45)]));
    let hoje = segunda().date();
    t.gravar(registrar(2, a.clone()))?;
    t.gravar(registrar(3, a.clone()))?;
    for (id, nome) in [(2, "Lista"), (3, "UERJ")] {
        t.gravar(criar_categoria(
            CategoriaDeSimuladoId(id),
            inteira(nome, None),
        ))?;
    }
    let mut lotes = Vec::new();
    for (ops, volta, acao) in passos_dos_simulados(a, b) {
        let antes = t.banco.estado().clone();
        let lote = t.gravar(ops)?;
        let depois = t.banco.estado().clone();
        // a mais nova é o Desfazer comum, e tira de vez
        t.banco = Banco::abrir(&t.pasta.join("bosco.db"))?;
        assert_eq!(t.banco.desfazer_lote(lote, segunda())?, lote);
        assert_eq!(t.banco.estado(), &antes);
        t.banco = Banco::abrir(&t.pasta.join("bosco.db"))?;
        t.banco.refazer()?;
        assert_eq!(t.banco.estado(), &depois);
        assert_eq!(t.acoes(1)?, std::slice::from_ref(&acao));
        lotes.push((lote, volta, acao));
    }
    t.outra()?;
    let caminho = t.pasta.join("bosco.db");
    for (agora, por_responder) in [(as_h(hoje, 15), false), (as_h(hoje.tomorrow()?, 15), true)] {
        let ontem = ontem::ficou_de_ontem(t.banco.estado(), agora);
        assert_eq!(ontem.is_some(), por_responder);
        for (lote, volta, acao) in &lotes {
            t.banco = Banco::abrir(&caminho)?;
            let antes = t.banco.estado().clone();
            let novo = t.desfazer(*lote, agora)?;
            // só a volta: não responde o dia que passou nem prende tarefa
            let mut esperadas = vec![Operacao::DesfezLote(*lote)];
            esperadas.extend(volta.iter().cloned().map(|op| com_data(op, agora.date())));
            assert_eq!(gravadas(&t, novo)?, esperadas);
            let desfez = Acao::Desfez(Box::new(acao.clone()));
            assert_eq!(t.linha(novo, agora)?.acao, desfez);
            t.outra()?;
            t.banco = Banco::abrir(&caminho)?;
            t.recusa(*lote, agora, Impedimento::JaDesfeita)?;
            t.desfazer(novo, agora)?;
            let p = t.banco.estado();
            assert_eq!(sem_datas(p, hoje), sem_datas(&antes, hoje));
            for _ in 0..3 {
                t.banco.desfazer()?;
            }
            assert_eq!(t.linha(*lote, agora)?.impedimento, None);
        }
    }
    Ok(())
}

/// A operação com a data de apagado trocada por `dia`, se ela apaga.
fn com_data(mut op: Operacao, dia: Date) -> Operacao {
    match &mut op {
        Operacao::DefinirSimulado(_, s) => s.apagado = s.apagado.map(|_| dia),
        Operacao::DefinirCategoriaDeSimulado(_, c) => c.apagada = c.apagada.map(|_| dia),
        _ => {}
    }
    op
}

#[test]
fn simulado_mudou_depois() -> R {
    let mut t = com_enem()?;
    let [a, b] = [30, 31].map(|certas| simulado("ENEM 2011", &[(1, certas, 45)]));
    let registrou = t.gravar(registrar(1, a.clone()))?;
    let editou = t.gravar(editar_simulado(1, b.clone()))?;
    t.outra()?;
    t.recusa(registrou, segunda(), Impedimento::SimuladoMudou)?;
    // voltou a ficar igual por outra edição: vale a de depois
    let de_novo = t.gravar(editar_simulado(1, a.clone()))?;
    t.outra()?;
    t.recusa(registrou, segunda(), Impedimento::SimuladoMudou)?;
    t.recusa(editou, segunda(), Impedimento::SimuladoMudou)?;
    // por um Desfazer, comum ou pela linha: volta a poder
    t.desfazer(de_novo, segunda())?;
    t.desfazer(editou, segunda())?;
    assert_eq!(t.banco.estado().simulados[&S1], a);
    assert_eq!(t.linha(registrou, segunda())?.impedimento, None);
    t.gravar(editar_simulado(1, b))?;
    t.banco.desfazer()?;
    let desfez = t.desfazer(registrou, segunda())?;

    // o número não é liberado, e a linha antiga não se desfaz de novo
    assert_eq!(t.banco.estado().simulados, [(S1, sem(a.clone()))].into());
    t.gravar(registrar(2, simulado("ENEM 2012", &[])))?;
    t.recusa(registrou, segunda(), Impedimento::JaDesfeita)?;
    t.desfazer(desfez, segunda())?;
    assert_eq!(t.banco.estado().simulados[&S1], a);

    // o Desfazer comum tira de vez
    let mut t = com_enem()?;
    let registrou = t.gravar(registrar(1, a))?;
    assert_eq!(t.banco.desfazer_lote(registrou, segunda())?, registrou);
    assert!(t.banco.estado().simulados.is_empty());
    Ok(())
}

/// Editado sem mudar nada, só com espaços a mais: a linha diz que é do simulado.
#[test]
fn simulado_editado_para_o_mesmo() -> R {
    let mut t = com_enem()?;
    t.gravar(registrar(1, simulado("ENEM 2011", &[])))?;
    let editou = t.gravar(editar_simulado(1, simulado(" ENEM  2011", &[])))?;
    let categoria = t.gravar(definir_categoria(ENEM, com_areas("ENEM ", &[1, 2, 3])))?;
    t.outra()?;
    t.recusa(editou, segunda(), Impedimento::SimuladoMudou)?;
    t.recusa(categoria, segunda(), Impedimento::CategoriaDeSimuladoMudou)
}

/// Um plano importado com os mesmos números, iguais ou não: nenhuma linha antiga alcança o que é dele,
/// nem depois de a criação dele ser desfeita.
#[test]
fn simulado_de_outro_plano() -> R {
    let mut t = novo()?;
    let vazio = t.banco.estado().clone();
    let c = || com_areas("ENEM", &[1, 2, 3]);
    let s = || simulado("ENEM 2011", &[(1, 30, 45)]);
    let criou = t.gravar(criar_categoria(ENEM, c()))?;
    let registrou = t.gravar(registrar(1, s()))?;
    let igual = t.banco.estado().clone();
    let apagou = t.gravar(editar_simulado(1, sem(s())))?;
    let escondeu = t.gravar(definir_categoria(ENEM, escondida(c())))?;
    for plano in [igual, t.banco.estado().clone()] {
        t.banco.importar(Autor::Pessoa, plano)?;
        t.outra()?;
        t.recusa(registrou, segunda(), Impedimento::SimuladoMudou)?;
        t.recusa(apagou, segunda(), Impedimento::SimuladoMudou)?;
        t.recusa(criou, segunda(), Impedimento::CategoriaDeSimuladoMudou)?;
        t.recusa(escondeu, segunda(), Impedimento::CategoriaDeSimuladoMudou)?;
    }

    // um plano sem nada, e a pessoa cria de novo os mesmos: só a saída do plano separa as linhas
    let mut t = novo()?;
    t.gravar(criar_categoria(ENEM, c()))?;
    t.gravar(registrar(1, s()))?;
    let apagou = t.gravar(editar_simulado(1, sem(s())))?;
    t.banco.importar(Autor::Pessoa, vazio.clone())?;
    let nova = t.gravar(criar_categoria(ENEM, c()))?;
    let outro = t.gravar(registrar(1, s()))?;
    t.outra()?;
    t.desfazer(outro, segunda())?;
    t.recusa(apagou, segunda(), Impedimento::SimuladoMudou)?;
    // a categoria ainda tem o registro, apagado
    t.recusa(nova, segunda(), Impedimento::CategoriaDeSimuladoEmUso)?;

    let mut t = novo()?;
    t.gravar(criar_categoria(ENEM, c()))?;
    let escondeu = t.gravar(definir_categoria(ENEM, escondida(c())))?;
    t.banco.importar(Autor::Pessoa, vazio)?;
    let nova = t.gravar(criar_categoria(ENEM, c()))?;
    t.outra()?;
    t.desfazer(nova, segunda())?;
    t.recusa(escondeu, segunda(), Impedimento::CategoriaDeSimuladoMudou)
}

#[test]
fn categoria_de_simulado_em_uso() -> R {
    let mut t = novo()?;
    let s = simulado("ENEM 2011", &[(1, 30, 45)]);
    let criou = t.gravar(criar_categoria(ENEM, com_areas("ENEM", &[1])))?;
    let com_a_2 = t.gravar(definir_categoria(ENEM, com_areas("ENEM", &[1, 2])))?;
    t.outra()?;
    t.recusa(criou, segunda(), Impedimento::CategoriaDeSimuladoMudou)?;
    // a área que a edição criou tem resultado, também no registro apagado
    t.gravar(registrar(1, simulado("ENEM 2011", &[(2, 0, 45)])))?;
    t.recusa(com_a_2, segunda(), Impedimento::CategoriaDeSimuladoEmUso)?;
    t.gravar(editar_simulado(
        1,
        sem(simulado("ENEM 2011", &[(2, 0, 45)])),
    ))?;
    t.recusa(com_a_2, segunda(), Impedimento::CategoriaDeSimuladoEmUso)?;
    t.gravar(editar_simulado(1, s.clone()))?;
    t.desfazer(com_a_2, segunda())?;
    assert_eq!(
        t.banco.estado().categorias_de_simulado[&ENEM],
        com_areas("ENEM", &[1])
    );
    // a criação, com registro, também apagado
    t.recusa(criou, segunda(), Impedimento::CategoriaDeSimuladoEmUso)?;
    t.gravar(editar_simulado(1, sem(s)))?;
    t.recusa(criou, segunda(), Impedimento::CategoriaDeSimuladoEmUso)?;

    // sem registro, fica apagada, e o número não é liberado; trazida de volta e usada, não sai mais
    let criou = t.gravar(criar_categoria(TREINO, inteira("Treino", None)))?;
    t.outra()?;
    let tirou = t.desfazer(criou, segunda())?;
    let apagada = escondida(inteira("Treino", None));
    assert_eq!(t.banco.estado().categorias_de_simulado[&TREINO], apagada);
    t.outra()?;
    let voltou = t.desfazer(tirou, segunda())?;
    let lista = Simulado {
        categoria: TREINO,
        ..simulado("Lista 1", &[])
    };
    t.gravar(registrar(2, lista))?;
    t.recusa(voltou, segunda(), Impedimento::CategoriaDeSimuladoEmUso)
}

/// "Usar as do ENEM" sai inteiro, ou não sai.
#[test]
fn categorias_do_enem_saem_juntas() -> R {
    let mut t = novo()?;
    let prontas = (1..)
        .map(CategoriaDeSimuladoId)
        .zip(modelos::categorias_de_simulado());
    let criou = t.gravar(
        prontas
            .map(|(id, c)| Operacao::CriarCategoriaDeSimulado(id, c))
            .collect(),
    )?;
    let do_treino = Simulado {
        categoria: TREINO,
        ..simulado("Lista 1", &[(0, 11, 15)])
    };
    t.gravar(registrar(1, do_treino))?;
    t.recusa(criou, segunda(), Impedimento::CategoriaDeSimuladoEmUso)?;
    t.banco.desfazer()?;
    t.outra()?;
    t.desfazer(criou, segunda())?;
    let categorias = &t.banco.estado().categorias_de_simulado;
    assert_eq!(categorias.len(), 3);
    assert!(categorias.values().all(|c| c.apagada.is_some()));
    Ok(())
}

#[test]
fn nome_de_categoria_de_simulado_ja_usado() -> R {
    let mut t = com_enem()?;
    let apagou = t.gravar(definir_categoria(
        ENEM,
        escondida(com_areas("ENEM", &[1, 2, 3])),
    ))?;
    t.gravar(criar_categoria(TREINO, inteira("enem", None)))?;
    t.recusa(
        apagou,
        segunda(),
        Impedimento::NomeDeCategoriaDeSimuladoRepetido,
    )?;
    t.gravar(definir_categoria(TREINO, inteira("Treino", None)))?;
    t.desfazer(apagou, segunda())?;
    assert_eq!(
        t.banco.estado().categorias_de_simulado[&ENEM],
        com_areas("ENEM", &[1, 2, 3])
    );
    Ok(())
}

/// Com a categoria apagada, o registro não volta nem muda; registrar ainda se desfaz. Trazê-la de
/// volta devolve tudo.
#[test]
fn simulado_de_categoria_apagada() -> R {
    let mut t = com_enem()?;
    let s = simulado("ENEM 2011", &[(1, 30, 45)]);
    let registrou = t.gravar(registrar(1, s.clone()))?;
    t.gravar(registrar(2, s.clone()))?;
    let apagou = t.gravar(editar_simulado(2, sem(s.clone())))?;
    t.gravar(registrar(3, s.clone()))?;
    let editou = t.gravar(editar_simulado(3, simulado("ENEM 2012", &[])))?;
    let escondeu = t.gravar(definir_categoria(
        ENEM,
        escondida(com_areas("ENEM", &[1, 2, 3])),
    ))?;
    t.outra()?;
    t.recusa(apagou, segunda(), Impedimento::CategoriaDeSimuladoSaiu)?;
    t.recusa(editou, segunda(), Impedimento::CategoriaDeSimuladoSaiu)?;
    t.desfazer(registrou, segunda())?;
    t.desfazer(escondeu, segunda())?;
    t.desfazer(apagou, segunda())?;
    t.desfazer(editou, segunda())?;
    let ficaram: Vec<_> = t.banco.estado().simulados.values().cloned().collect();
    assert_eq!(ficaram, [sem(s.clone()), s.clone(), s]);
    Ok(())
}

/// O número da área que saiu passou para outra: o resultado antigo não cai nela.
#[test]
fn area_nova_nao_herda() -> R {
    let mut t = com_enem()?;
    t.gravar(registrar(1, simulado("ENEM 2011", &[(3, 24, 45)])))?;
    let editou = t.gravar(editar_simulado(1, simulado("ENEM 2011", &[])))?;
    let tirou = t.gravar(definir_categoria(ENEM, com_areas("ENEM", &[1, 2])))?;
    t.outra()?;
    t.recusa(editou, segunda(), Impedimento::AreaSaiu)?;
    let nova = t.gravar(definir_categoria(ENEM, com_areas("ENEM", &[1, 2, 3])))?;
    t.outra()?;
    t.recusa(editou, segunda(), Impedimento::AreaSaiu)?;
    // desfeitas a nova e a saída, a 3 é de novo a de antes
    t.desfazer(nova, segunda())?;
    t.recusa(editou, segunda(), Impedimento::AreaSaiu)?;
    let voltou = t.desfazer(tirou, segunda())?;
    t.outra()?;
    assert_eq!(t.linha(editou, segunda())?.impedimento, None);
    // e refeita a saída, não
    t.desfazer(voltou, segunda())?;
    t.outra()?;
    t.recusa(editou, segunda(), Impedimento::AreaSaiu)
}

/// Desfazer a criação de uma área também a tira, e a que vier depois com o número é outra.
#[test]
fn area_tirada_por_um_desfazer() -> R {
    let mut t = novo()?;
    t.gravar(criar_categoria(ENEM, com_areas("ENEM", &[1])))?;
    let pos = t.gravar(definir_categoria(ENEM, com_areas("ENEM", &[1, 2])))?;
    t.gravar(registrar(1, simulado("ENEM 2011", &[(2, 24, 45)])))?;
    let editou = t.gravar(editar_simulado(1, simulado("ENEM 2011", &[(1, 1, 45)])))?;
    t.desfazer(pos, segunda())?;
    t.gravar(definir_categoria(ENEM, com_areas("ENEM", &[1, 2])))?;
    t.outra()?;
    t.recusa(editou, segunda(), Impedimento::AreaSaiu)
}

/// Desfeita e refeita várias vezes por linhas antigas da mesma cadeia, a saída continua valendo, e a
/// área nova não herda.
#[test]
fn area_nova_nao_herda_pela_cadeia() -> R {
    let mut t = novo()?;
    t.gravar(criar_categoria(ENEM, com_areas("ENEM", &[1, 2])))?;
    t.gravar(registrar(1, simulado("ENEM 2011", &[(2, 30, 45)])))?;
    let editou = t.gravar(editar_simulado(1, simulado("ENEM 2011", &[])))?;
    let l4 = t.gravar(definir_categoria(ENEM, com_areas("ENEM", &[1])))?;
    t.outra()?;
    let l6 = t.desfazer(l4, segunda())?;
    t.outra()?;
    let l8 = t.desfazer(l6, segunda())?;
    t.outra()?;
    let l10 = t.desfazer(l8, segunda())?;
    for linha in [l6, l4, l10] {
        t.desfazer(linha, segunda())?;
    }
    let mut com_outra = com_areas("ENEM", &[1, 2]);
    if let Formato::Areas(areas) = &mut com_outra.formato {
        (areas[1].nome, areas[1].questoes) = ("Matemática".into(), 30);
    }
    t.gravar(definir_categoria(ENEM, com_outra))?;
    t.outra()?;
    t.recusa(editou, segunda(), Impedimento::AreaSaiu)
}

/// A área que voltou por um Desfazer é a mesma, também depois de sair e voltar pela cadeia.
#[test]
fn area_que_voltou_pela_cadeia_e_a_mesma() -> R {
    let mut t = novo()?;
    t.gravar(criar_categoria(ENEM, com_areas("ENEM", &[1, 2])))?;
    let tirou = t.gravar(definir_categoria(ENEM, com_areas("ENEM", &[1])))?;
    t.outra()?;
    let voltou = t.desfazer(tirou, segunda())?;
    let s = simulado("ENEM 2011", &[(2, 30, 45)]);
    t.gravar(registrar(1, s.clone()))?;
    let editou = t.gravar(editar_simulado(1, simulado("ENEM 2011", &[])))?;
    t.desfazer(voltou, segunda())?;
    t.desfazer(tirou, segunda())?;
    let desfez = t.desfazer(editou, segunda())?;
    assert_eq!(t.banco.estado().simulados[&S1], s);
    // e a que ficou, com a categoria mudada em volta dela
    t.outra()?;
    t.desfazer(desfez, segunda())?;
    t.gravar(definir_categoria(ENEM, com_areas("Prova", &[3, 2])))?;
    t.desfazer(editou, segunda())?;
    assert_eq!(t.banco.estado().simulados[&S1], s);
    Ok(())
}

/// A linha que mudou o nome de uma área não muda o de outra que voltou com o mesmo número: os acertos
/// dela apareceriam com o nome errado.
#[test]
fn nome_de_area_nao_passa_para_a_de_mesmo_numero() -> R {
    let mut t = novo()?;
    let com_humanas = com_areas("ENEM", &[1, 2]);
    let mut com_matematica = com_humanas.clone();
    if let Formato::Areas(areas) = &mut com_matematica.formato {
        areas[1].nome = "Matemática".into();
    }
    t.gravar(criar_categoria(ENEM, com_humanas.clone()))?;
    let tirou = t.gravar(definir_categoria(ENEM, com_areas("ENEM", &[1])))?;
    let pos = t.gravar(definir_categoria(ENEM, com_humanas))?;
    let mudou_o_nome = t.gravar(definir_categoria(ENEM, com_matematica))?;
    t.outra()?;
    let desfez = t.desfazer(mudou_o_nome, segunda())?;
    t.outra()?;
    // com a mesma área, a linha se desfaz
    assert_eq!(t.linha(desfez, segunda())?.impedimento, None);
    t.desfazer(pos, segunda())?;
    t.desfazer(tirou, segunda())?; // a 2 é de novo a do começo
    t.gravar(registrar(1, simulado("ENEM 2011", &[(2, 10, 45)])))?;
    t.outra()?;
    t.recusa(desfez, segunda(), Impedimento::CategoriaDeSimuladoMudou)
}

/// Nem tira a outra: a linha que trouxe uma área de volta só tira essa.
#[test]
fn a_linha_que_trouxe_a_area_nao_tira_a_de_mesmo_numero() -> R {
    let mut t = novo()?;
    let com_humanas = com_areas("ENEM", &[1, 2]);
    let sem_humanas = com_areas("ENEM", &[1]);
    t.gravar(criar_categoria(ENEM, com_humanas.clone()))?;
    let tirou_a = t.gravar(definir_categoria(ENEM, sem_humanas.clone()))?;
    let pos_b = t.gravar(definir_categoria(ENEM, com_humanas))?;
    let tirou_b = t.gravar(definir_categoria(ENEM, sem_humanas))?;
    t.outra()?;
    let trouxe_b = t.desfazer(tirou_b, segunda())?;
    t.outra()?;
    // com a mesma área, a linha se desfaz
    assert_eq!(t.linha(trouxe_b, segunda())?.impedimento, None);
    t.desfazer(pos_b, segunda())?;
    t.desfazer(tirou_a, segunda())?; // a 2 é de novo a do começo
    t.outra()?;
    t.recusa(trouxe_b, segunda(), Impedimento::CategoriaDeSimuladoMudou)
}

/// A importação tira as categorias e põe as do plano novo: as áreas dele seguem a mesma regra.
#[test]
fn area_de_plano_importado() -> R {
    let mut t = com_enem()?;
    let s = simulado("ENEM 2011", &[(3, 24, 45)]);
    t.gravar(registrar(1, s.clone()))?;
    let plano = t.banco.estado().clone();
    t.banco.importar(Autor::Pessoa, plano)?;
    let editou = t.gravar(editar_simulado(1, simulado("ENEM 2011", &[])))?;
    let tirou = t.gravar(definir_categoria(ENEM, com_areas("ENEM", &[1, 2])))?;
    t.outra()?;
    t.recusa(editou, segunda(), Impedimento::AreaSaiu)?;
    t.desfazer(tirou, segunda())?;
    // importar por cima e desfazer não deixa rastro
    let plano = t.banco.estado().clone();
    t.banco.importar(Autor::Pessoa, plano)?;
    t.recusa(editou, segunda(), Impedimento::SimuladoMudou)?;
    t.banco.desfazer()?;
    t.desfazer(editou, segunda())?;
    assert_eq!(t.banco.estado().simulados[&S1], s);
    Ok(())
}

/// Um lote que mexe na categoria e no registro volta inteiro: o registro olha a categoria como o
/// próprio desfazer a deixou.
#[test]
fn categoria_e_simulado_num_lote_so() -> R {
    let mut t = com_enem()?;
    let s = simulado("ENEM 2011", &[(3, 24, 45)]);
    t.gravar(registrar(1, s.clone()))?;
    let antes = t.banco.estado().clone();
    let apagou = t.gravar(
        [
            editar_simulado(1, sem(s)),
            definir_categoria(ENEM, escondida(com_areas("ENEM", &[1, 2, 3]))),
        ]
        .concat(),
    )?;
    t.outra()?;
    t.desfazer(apagou, segunda())?;
    assert_eq!(t.banco.estado().simulados, antes.simulados);
    let tirou = t.gravar(
        [
            editar_simulado(1, simulado("ENEM 2011", &[])),
            definir_categoria(ENEM, com_areas("ENEM", &[1, 2])),
        ]
        .concat(),
    )?;
    t.outra()?;
    t.desfazer(tirou, segunda())?;
    let p = t.banco.estado();
    assert_eq!(p.simulados, antes.simulados);
    assert_eq!(p.categorias_de_simulado, antes.categorias_de_simulado);
    // criados juntos, o registro fica, apagado, e por isso a categoria não sai
    let lista = Simulado {
        categoria: TREINO,
        ..simulado("Lista 1", &[(0, 11, 15)])
    };
    let criou = t.gravar(
        [
            criar_categoria(TREINO, inteira("Treino", None)),
            registrar(2, lista),
        ]
        .concat(),
    )?;
    t.outra()?;
    t.recusa(criou, segunda(), Impedimento::CategoriaDeSimuladoEmUso)
}

/// Um passo do sorteio das áreas: o que fazer, e em quê.
fn passo_das_areas(t: &mut Teste, [o_que, qual, sorte]: [u8; 3], nova: &mut u16) -> R {
    let p = t.banco.estado().clone();
    let Some(mut c) = p.categorias_de_simulado.get(&ENEM).cloned() else {
        return Err("sem a categoria".into());
    };
    let Formato::Areas(areas) = &mut c.formato else {
        return Err("sem áreas".into());
    };
    let feito = match o_que % 8 {
        0 | 1 if areas.len() < 3 => {
            // como D2: o maior número mais um, que pode ter sido de outra
            let id = areas.iter().map(|a| a.id).max().unwrap_or(0) + 1;
            *nova += 1;
            areas.push(Area {
                id,
                nome: format!("Área {nova}"),
                cor: "materia/lin".into(),
                questoes: *nova,
            });
            t.gravar(definir_categoria(ENEM, c))
        }
        0..=3 => {
            areas.pop();
            t.gravar(definir_categoria(ENEM, c))
        }
        4 | 5 => {
            let id = u32::from(qual % 3) + 1;
            let acertos: Vec<Acerto> = areas
                .iter()
                .rev()
                .zip(0..)
                .filter(|(_, n)| sorte.rotate_right(*n) & 1 == 1)
                .map(|(a, _)| Acerto {
                    area: a.id,
                    certas: 0,
                    questoes: a.questoes,
                })
                .collect();
            let s = Simulado {
                acertos,
                ..simulado(&format!("Prova {sorte}"), &[])
            };
            let existe = p.simulados.contains_key(&SimuladoId(id));
            t.gravar(if existe {
                editar_simulado(id, s)
            } else {
                registrar(id, s)
            })
        }
        _ => {
            let lotes = t.banco.historico()?;
            // entre as mais novas, para desfazer o que acabou de ser feito e o que o segurava; as duas do
            // começo criam o plano, a categoria e a primeira área
            let linhas = lotes.get(2.max(lotes.len().saturating_sub(6))..);
            match escolher(linhas.unwrap_or_default(), qual) {
                Some(lote) => t.banco.desfazer_lote(lote, segunda()),
                None => return Ok(()),
            }
        }
    };
    match feito {
        // a mesma recusa que a tela teria
        Ok(_)
        | Err(Erro::NaoDesfaz(_) | Erro::AreaEmUso | Erro::AreasInvalidas | Erro::SimuladoMudou) => {
            Ok(())
        }
        Err(e) => Err(e.into()),
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(128))]

    /// Cada área nova tem um número de questões só dela, que o acerto guarda: nenhum resultado, nem o
    /// do registro apagado, cai em outra, desfeitas quaisquer linhas.
    #[test]
    fn resultado_fica_na_area_dele(passos in prop::collection::vec(any::<[u8; 3]>(), 4..40)) {
        let erro = |e: Box<dyn Error>| TestCaseError::fail(e.to_string());
        let mut t = novo().map_err(erro)?;
        let mut nova = 1;
        let mut primeira = com_areas("ENEM", &[1]);
        if let Formato::Areas(areas) = &mut primeira.formato {
            areas[0].questoes = nova;
        }
        t.gravar(criar_categoria(ENEM, primeira))?;
        for passo in passos {
            passo_das_areas(&mut t, passo, &mut nova).map_err(erro)?;
            let p = t.banco.estado();
            let Formato::Areas(areas) = &p.categorias_de_simulado[&ENEM].formato else {
                return Err(TestCaseError::fail("sem áreas"));
            };
            for a in p.simulados.values().flat_map(|s| &s.acertos) {
                let dela = areas.iter().find(|x| x.id == a.area);
                prop_assert_eq!(dela.map(|x| x.questoes), Some(a.questoes), "{:?}", p.simulados);
            }
        }
    }
}

/// As questões da área `id` de agora: cada área nova tem um número só dela.
fn questoes_da_area(t: &Teste, id: u8) -> Option<u16> {
    let Formato::Areas(areas) = &t.banco.estado().categorias_de_simulado[&ENEM].formato else {
        return None;
    };
    areas.iter().find(|a| a.id == id).map(|a| a.questoes)
}

/// A linha é de uma edição de categoria, ou de um desfazer dela.
fn da_categoria(acao: &Acao) -> bool {
    match acao {
        Acao::Desfez(a) => da_categoria(a),
        Acao::EditouCategoriaDeSimulado { .. } => true,
        _ => false,
    }
}

/// Um passo com a área 2, que entra, sai, tem resultado e deixa de ter; e, no mais das vezes, o
/// desfazer de qualquer linha da categoria que dê, também as antigas. `esvaziou` guarda cada edição
/// que tirou o resultado, com as questões da área.
fn passo_da_cadeia(
    t: &mut Teste,
    [o_que, qual]: [u8; 2],
    nova: &mut u16,
    esvaziou: &mut Vec<(u64, u16)>,
) -> R {
    let usada = (t.banco.estado().simulados.get(&S1)).is_some_and(|s| !s.acertos.is_empty());
    match (o_que % 8, questoes_da_area(t, 2)) {
        (0, None) => {
            *nova += 1;
            let mut c = com_areas("ENEM", &[1, 2]);
            if let Formato::Areas(areas) = &mut c.formato {
                areas[1].questoes = *nova;
            }
            t.gravar(definir_categoria(ENEM, c))?;
        }
        (0, Some(_)) if !usada => {
            t.gravar(definir_categoria(ENEM, com_areas("ENEM", &[1])))?;
        }
        (1, Some(questoes)) => {
            let com = simulado("ENEM 2011", &[(2, 1, questoes)]);
            let vazio = simulado("ENEM 2011", &[]);
            if !usada {
                t.gravar(editar_simulado(1, com))?;
            }
            esvaziou.push((t.gravar(editar_simulado(1, vazio))?, questoes));
        }
        (2.., _) => {
            let linhas = t.banco.linhas_do_historico(5_000, segunda())?.linhas;
            let podem: Vec<u32> = linhas
                .iter()
                .filter(|l| l.impedimento.is_none() && da_categoria(&l.acao))
                .map(|l| l.lote)
                .collect();
            if let Some(lote) = escolher(&podem, qual) {
                t.banco.desfazer_lote(u64::from(lote), segunda())?;
            }
        }
        _ => {}
    }
    // a última linha não é da categoria: nenhum desfazer é o comum, que apaga a linha
    t.outra()?;
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(96))]

    /// Desfeitas em qualquer ordem as linhas da categoria, a edição que tirou o resultado se desfaz se,
    /// e só se, a área de agora é a mesma.
    #[test]
    fn area_na_cadeia_de_desfazer(passos in prop::collection::vec(any::<[u8; 2]>(), 8..28)) {
        let erro = |e: Box<dyn Error>| TestCaseError::fail(e.to_string());
        let mut t = novo().map_err(erro)?;
        let mut nova = 45;
        t.gravar(criar_categoria(ENEM, com_areas("ENEM", &[1, 2])))?;
        t.gravar(registrar(1, simulado("ENEM 2011", &[])))?;
        let mut esvaziou = Vec::new();
        for passo in [[1, 0], [0, 0]].into_iter().chain(passos) {
            passo_da_cadeia(&mut t, passo, &mut nova, &mut esvaziou).map_err(erro)?;
            // as de antes mudaram depois, e a recusa é outra
            if let Some((lote, questoes)) = esvaziou.last() {
                let agora = questoes_da_area(&t, 2);
                let esperado = (agora != Some(*questoes)).then_some(Impedimento::AreaSaiu);
                let veio = t.linha(*lote, segunda()).map_err(erro)?.impedimento;
                prop_assert_eq!(veio, esperado, "área {:?}, era {}", agora, questoes);
            }
        }
    }
}
