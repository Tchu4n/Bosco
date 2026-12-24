//! O Histórico (tarefa 4 do plano 5): o que foi cada lote e o desfazer de um só, sem perder os
//! outros.

use std::error::Error;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use bosco_nucleo::banco::{Banco, Erro};
use bosco_nucleo::fila::{self, DadosDoAssunto, Lugar, MudancaNaFila};
use bosco_nucleo::historico::{Acao, Impedimento, LinhaDoHistorico};
use bosco_nucleo::modelo::{
    Agendada, Assunto, AssuntoId, Ate, Conteudo, Estado, MateriaId, MudancaNaGrade, Plano, Tarefa,
    TipoAssunto, TipoDia,
};
use bosco_nucleo::modelos::Modelo;
use bosco_nucleo::motor;
use bosco_nucleo::ontem::{self, Destino};
use bosco_nucleo::operacoes::{self, Autor, Lote, Operacao};
use bosco_nucleo::rascunho::Rascunho;
use bosco_nucleo::semana::{self, Alcance, MudancaNaSemana, Troca};
use jiff::civil::{Date, DateTime, date as d};
use proptest::prelude::*;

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
    let mut plano: Plano = serde_json::from_str(include_str!("fixtures/semana.json"))?;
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
        bloco: 0,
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
        .find(|t| t.dia == agora.date() && !p.feitas.contains(t))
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
            tipo: TipoDia::Folga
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
    let concluiu = t.gravar(vec![Operacao::MarcarFeita(feita)])?;
    let desmarcou = t.gravar(vec![Operacao::DesmarcarFeita(feita)])?;
    let prendeu = t.gravar(vec![Operacao::Agendar(presa(9000, SABADO, 0))])?;
    t.gravar(vec![
        Operacao::Desagendar(presa(9000, SABADO, 0)),
        apagar(9000),
    ])?;
    t.recusa(desmarcou, segunda(), Impedimento::TarefaMudou)?;
    t.gravar(vec![inserir(9000, MAT, "Y", None)])?;
    t.recusa(desmarcou, segunda(), Impedimento::TarefaMudou)?;
    t.gravar(vec![Operacao::MarcarFeita(feita)])?;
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
    t.gravar(vec![Operacao::MarcarFeita(Tarefa {
        dia: agora.date(),
        bloco: 0,
        assunto: AssuntoId(3002),
        parte: 1,
    })])?;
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
        t.gravar(vec![Operacao::MarcarFeita(Tarefa {
            dia: segunda().date(),
            bloco: 0,
            assunto: AssuntoId(9000 + n),
            parte: 1,
        })])?;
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
    t.gravar(vec![Operacao::MarcarFeita(Tarefa {
        dia: segunda().date(),
        bloco: 0,
        assunto: AssuntoId(3001),
        parte: 2,
    })])?;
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
            tipo: TipoDia::Normal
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
        bloco: 0,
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
    let desmarcar = |t: &mut Teste, qual| {
        t.banco.aplicar_montando(Autor::Pessoa, |p| {
            Ok(operacoes::desmarcar_feita(p, qual, agora))
        })
    };
    let desmarcou = desmarcar(&mut t, x)?;
    t.gravar(vec![mover(3001, None)])?;
    t.desfazer(desmarcou, agora)?;
    assert_eq!(t.banco.estado().dias_completos, [agora.date()]);
    assert!(t.banco.estado().feitas.contains(&x));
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
    assert!(t.banco.estado().feitas.contains(&feita));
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
        assert!(t.banco.estado().feitas.contains(&x));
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
    t.gravar(vec![Operacao::MarcarFeita(Tarefa {
        dia: segunda().date(),
        bloco: 1,
        assunto: AssuntoId(3002),
        parte: 1,
    })])?;
    t.recusa(prendeu, segunda(), Impedimento::TarefaMudou)
}

/// Marcar de volta uma tarefa de ontem trocaria o que o "Ficou de ontem" vai perguntar.
#[test]
fn desmarcada_de_ontem_sem_resposta() -> R {
    let mut t = novo()?;
    let (_, feita) = t.concluir(segunda())?;
    let desmarcou = t.gravar(vec![Operacao::DesmarcarFeita(feita)])?;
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
        t.gravar(vec![Operacao::MarcarFeita(feita)])?;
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
    let desmarcou = t.gravar(vec![Operacao::DesmarcarFeita(feita)])?;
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
    rusqlite::Connection::open(t.pasta.join("bosco.db"))?.execute("DELETE FROM bloco", [])?;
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
        bloco: 1,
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

#[test]
fn historico_da_versao_5() -> R {
    let pasta = pasta()?;
    let caminho = pasta.join("bosco.db");
    std::fs::copy("tests/fixtures/banco_v5.db", &caminho)?;
    let mut banco = Banco::abrir(&caminho)?;
    let h = banco.linhas_do_historico(50, segunda())?;
    assert_eq!(h.linhas.len(), 11);
    assert!(!h.tem_mais);
    // o 11 tira uma mudança do meio da grade, o que nenhum comando do app faz
    let outras = h.linhas.iter().filter(|l| l.acao == Acao::Outra);
    assert_eq!(outras.map(|l| l.lote).collect::<Vec<_>>(), [11]);
    // cada linha ou se desfaz ou recusa, e o Ctrl+Z volta
    let antes = banco.estado().clone();
    for l in &h.linhas[1..] {
        match (
            banco.desfazer_lote(u64::from(l.lote), segunda()),
            l.impedimento,
        ) {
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
    Ok(())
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
    Marcar,
    Desmarcar(u8),
    Prender(u8, u8),
    /// Passam horas; se o dia vira, o "Ficou de ontem" é respondido.
    Tempo(u8),
    /// Um bloco de hoje troca de matéria, passam horas, a próxima é feita e a fila anda: a feita
    /// atrasada acaba presa no bloco de origem (D3). Solto, o sorteio quase nunca chega lá.
    Atrasar(u8, u8),
    Desfazer(u8),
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
        3 => Just(Passo::Marcar),
        1 => n().prop_map(Passo::Desmarcar),
        2 => (n(), n()).prop_map(|(a, b)| Passo::Prender(a, b)),
        2 => n().prop_map(Passo::Tempo),
        1 => (n(), n()).prop_map(|(a, b)| Passo::Atrasar(a, b)),
        4 => n().prop_map(Passo::Desfazer),
    ]
}

fn escolher<T: Clone>(de: &[T], n: u8) -> Option<T> {
    (!de.is_empty()).then(|| de[usize::from(n) % de.len()].clone())
}

/// Os assuntos sem parte feita.
fn soltos(p: &Plano) -> Vec<Assunto> {
    let com_feita = |id: AssuntoId| p.feitas.iter().any(|t| t.assunto == id);
    let todos = p.filas.values().flatten();
    todos.filter(|a| !com_feita(a.id)).cloned().collect()
}

/// A mudança na fila do passo; `None` se não há o que mudar.
fn mudanca_na_fila(p: &Plano, passo: &Passo) -> Option<MudancaNaFila> {
    let livres = soltos(p);
    let materias: Vec<MateriaId> = p.materias.keys().copied().collect();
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

/// As operações do passo, como o app as montaria; `None` se não há o que fazer.
fn operacoes_do_passo(p: &Plano, passo: &Passo, agora: DateTime) -> Option<Vec<Operacao>> {
    let hoje = agora.date();
    let dia = |n: u8| hoje.saturating_add(jiff::Span::new().days(i64::from(n % 6)));
    let materias: Vec<MateriaId> = p.materias.keys().copied().collect();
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
            let de_hoje: Vec<Tarefa> = p.feitas.iter().filter(|t| t.dia == hoje).copied().collect();
            Some(operacoes::desmarcar_feita(p, escolher(&de_hoje, n)?, agora))
        }
        Passo::Prender(a, n) => {
            let a = escolher(&soltos(p), a)?;
            Some(operacoes::prender_no_bloco(
                p,
                Tarefa {
                    dia: dia(n),
                    bloco: n % 3,
                    assunto: a.id,
                    parte: 1,
                },
            ))
        }
        _ => {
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
        .filter(|t| t.dia == agora.date() && !p.feitas.contains(t))
        .filter(|t| p.blocos[usize::from(t.bloco)].inicio <= agora.time())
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
    for t in &p.feitas {
        if assunto(t.assunto).is_none_or(|x| t.parte > x.blocos) {
            return Err(format!("feita órfã: {t:?}").into());
        }
    }
    let ids: std::collections::BTreeSet<_> = p.filas.values().flatten().map(|a| a.id).collect();
    if ids.len() != p.filas.values().flatten().count() {
        return Err("número repetido".into());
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

/// As feitas, a fila, a grade e os dias que não são do lote ficam iguais.
fn so_ela_mudou(ops: &[Operacao], antes: &Plano, depois: &Plano, hoje: Date) {
    let da_linha = |t: &Tarefa| {
        ops.iter().any(
            |op| matches!(op, Operacao::MarcarFeita(x) | Operacao::DesmarcarFeita(x) if x == t),
        )
    };
    let feitas =
        |p: &Plano| -> Vec<Tarefa> { p.feitas.iter().filter(|t| !da_linha(t)).copied().collect() };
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
    let propria = |id: AssuntoId, parte: u8| {
        materia(antes, id, parte) != materia(depois, id, parte)
            || ops.iter().any(|op| match op {
                Operacao::MarcarFeita(t) | Operacao::DesmarcarFeita(t) => {
                    (t.assunto, t.parte) == (id, parte)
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
    comeco.feitas.retain(|t| t.dia < hoje);
    let feita = |t: &Tarefa| {
        let mut feitas = p.feitas.iter();
        feitas.any(|f| (f.assunto, f.parte) == (t.assunto, t.parte))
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

    so_ela_mudou(&ops, &antes, &depois, agora.date());

    // a mais nova é o Desfazer de sempre, que volta tudo, blocos de hoje inclusive
    if lote == *lotes.last().ok_or("sem lote")? {
        assert_eq!(t.banco.historico()?.len() + 1, lotes.len());
        t.banco.refazer()?;
        assert_eq!(t.banco.estado(), &antes);
        t.banco.desfazer()?;
        return Ok(());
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
            feitas.any(|t| (t.assunto, t.parte) == (a.assunto, a.parte))
        };
        let mut presas = p.agendadas.clone();
        presas.retain(|a| a.dia >= agora.date() && especial(a) && !feita(a));
        presas
    };
    let era = em_folga(&antes);
    for a in em_folga(&depois) {
        // a que a linha reabriu fica onde estava, como ao desmarcar no Hoje
        let reaberta = ops.iter().any(|op| {
            matches!(op, Operacao::MarcarFeita(t) if (t.assunto, t.parte) == (a.assunto, a.parte))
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

fn sortear(passos: &[Passo], hora: i8) -> R {
    let mut t = novo()?;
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
    for n in 0..1999_usize {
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
                    bloco,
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
