//! Pendências (`docs/sistema/pendencias-notificacoes.md`): a vez de cada lembrete, os cartões, o
//! sino, as questões do Hoje e os lotes de salvar, marcar e apagar. O `motor` não lê nada daqui.

use std::cmp::Reverse;
use std::collections::BTreeSet;

use jiff::ToSpan;
use jiff::civil::{Date, DateTime};
use serde::{Deserialize, Serialize};

use crate::banco::Erro;
use crate::modelo::{
    Categoria, CategoriaId, Lembrete, LembreteFeito, LembreteId, MateriaId, Plano, Repeticao,
    TipoDeLembrete,
};
use crate::motor;
use crate::operacoes::Operacao;
use crate::revisao::{self, RevisoesDoBloco};
use crate::semana::{self, MateriaDaSemana};

/// Quantas linhas o bloco de Revisão mostra por vez: as questões e, se sobrar, os assuntos.
pub(crate) const LINHAS_NA_REVISAO: usize = 5;

/// Tudo o que as telas mostram de lembretes, numa leitura só.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct Pendencias {
    pub tem_plano: bool,
    /// `None` antes do início e depois da data limite.
    pub semana: Option<SemanaDoPlano>,
    /// Tudo o que está aberto, questões inclusive.
    pub abertas: u32,
    /// As abertas do cartão `questoes`.
    pub questoes_abertas: u32,
    /// As abertas do cartão `hoje`.
    pub para_hoje: u32,
    /// O que venceu e o que vence hoje, nesta ordem.
    pub hoje: Vec<LinhaDePendencia>,
    /// Também as anotadas nesta semana, que já podem ser marcadas.
    pub questoes: Vec<LinhaDePendencia>,
    /// De amanhã até domingo.
    pub esta_semana: Vec<LinhaDePendencia>,
    pub longo: Vec<LinhaDePendencia>,
    /// O que deixou de valer sem ser feito e as repetições que chegaram ao fim, da vez mais nova para
    /// a mais antiga.
    pub encerrados: Vec<LinhaDePendencia>,
    /// Todas as do plano, em ordem de id.
    pub categorias: Vec<CategoriaDaLista>,
    pub sino: Sino,
    /// As questões do bloco de Revisão de hoje; `None` sem bloco, ou sem aberta nem respondida.
    pub no_hoje: Option<QuestoesDoHoje>,
    /// Os assuntos para revisar hoje, em ordem de bloco; só os blocos com alguma linha.
    pub revisoes: Vec<RevisoesDoBloco>,
}

/// "Semana `numero` de `total`", como na tela Semana.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct SemanaDoPlano {
    pub numero: u32,
    pub total: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct LinhaDePendencia {
    pub id: LembreteId,
    pub lembrete: Lembrete,
    /// Também a apagada.
    pub materia: Option<MateriaDaSemana>,
    /// A data a que marcar se refere; na questão aberta, o dia da leitura.
    pub vez: Date,
    pub estado: EstadoDaLinha,
    /// Dias desde que foi criado.
    pub aberta_ha: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub enum EstadoDaLinha {
    Aberta,
    Venceu,
    /// Feita hoje: fica riscada até o dia virar.
    Feita,
    /// Questão marcada hoje com "Errei de novo".
    ErrouDeNovo,
    Encerrada,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct CategoriaDaLista {
    pub id: CategoriaId,
    pub nome: String,
    pub icone: String,
    pub abertas: u32,
    /// Tem linha riscada hoje.
    pub feitas_hoje: bool,
}

/// O que o sino conta.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct Sino {
    /// Os lembretes, mais 1 se há questões.
    pub numero: u32,
    /// Os vencidos e os de hoje.
    pub lembretes: u32,
    /// As que já podem voltar; 0 enquanto ainda há bloco de Revisão nesta semana, de amanhã em
    /// diante, e fora do plano.
    pub questoes: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct QuestoesDoHoje {
    /// A posição do bloco no dia, como em `motor::Hoje`.
    pub bloco: u8,
    pub abertas: Vec<LinhaDePendencia>,
    /// Quantas já podem voltar e não couberam em `abertas`.
    pub mais: u32,
    /// Todas as marcadas hoje, também as marcadas em Pendências.
    pub respondidas: Vec<LinhaDePendencia>,
}

/// O primeiro bloco de Revisão para uma questão anotada agora.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct VoltaNaRevisao {
    pub dia: Date,
    /// O nome do bloco.
    pub bloco: String,
}

/// O que a janela "Novo lembrete" pede para gravar. No `tipo`, `desde` é o Prazo que ela mostra.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct DadosDoLembrete {
    pub texto: String,
    pub referencia: String,
    pub materia: Option<MateriaId>,
    pub tipo: TipoDeLembrete,
}

/// O lembrete em edição e a vez, como a janela os leu.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct Mostrado {
    pub id: LembreteId,
    pub lembrete: Lembrete,
    pub vez: Date,
}

/// As datas em que um lembrete cai.
#[derive(Clone, Copy)]
struct Serie {
    desde: Date,
    repete: Repeticao,
    ate: Option<Date>,
}

impl Serie {
    /// `None` na questão.
    fn de(tipo: TipoDeLembrete) -> Option<Serie> {
        match tipo {
            TipoDeLembrete::Questao => None,
            TipoDeLembrete::Tarefa {
                desde, repete, ate, ..
            } => Some(Serie { desde, repete, ate }),
        }
    }

    /// Em `dia` o lembrete ainda vale: o `ate` é o último dia.
    fn vale_em(&self, dia: Date) -> bool {
        self.ate.is_none_or(|ate| dia <= ate)
    }

    /// A data de número `n`, a partir de 0; `None` depois da última.
    fn data(&self, n: i32) -> Option<Date> {
        let depois = match self.repete {
            Repeticao::Nao => return (n == 0).then_some(self.desde),
            Repeticao::TodoDia => n.days(),
            Repeticao::TodaSemana => n.weeks(),
            // o jiff fica no último dia do mês mais curto, e conta sempre do dia de `desde`
            Repeticao::TodoMes => n.months(),
        };
        let data = self.desde.checked_add(depois).ok()?;
        self.vale_em(data).then_some(data)
    }

    /// O número da última data até `dia`, direto, sem andar pelas datas: a série pode ir a 2150.
    fn ultima(&self, dia: Date) -> Option<i32> {
        let dia = self.ate.map_or(dia, |ate| ate.min(dia));
        if dia < self.desde {
            return None;
        }
        let dias = (dia - self.desde).get_days();
        Some(match self.repete {
            Repeticao::Nao => 0,
            Repeticao::TodoDia => dias,
            Repeticao::TodaSemana => dias / 7,
            Repeticao::TodoMes => {
                let anos = i32::from(dia.year() - self.desde.year());
                let meses = anos * 12 + i32::from(dia.month() - self.desde.month());
                // a deste mês ainda não chegou
                if self.data(meses).is_some_and(|data| data <= dia) {
                    meses
                } else {
                    meses - 1
                }
            }
        })
    }

    /// A última data até `dia`.
    fn ultima_data(&self, dia: Date) -> Option<Date> {
        self.data(self.ultima(dia)?)
    }
}

/// As vezes marcadas de um lembrete, de `de` a `ate`, em ordem.
fn feitos(
    plano: &Plano,
    lembrete: LembreteId,
    de: Date,
    ate: Date,
) -> impl DoubleEndedIterator<Item = &LembreteFeito> {
    let ponta = |vez, dia, errou| LembreteFeito {
        lembrete,
        vez,
        dia,
        errou,
    };
    plano
        .lembretes_feitos
        .range(ponta(de, Date::MIN, false)..=ponta(ate, Date::MAX, true))
}

fn todos_os_feitos(
    plano: &Plano,
    id: LembreteId,
) -> impl DoubleEndedIterator<Item = &LembreteFeito> {
    feitos(plano, id, Date::MIN, Date::MAX)
}

/// Esta vez já foi marcada, em qualquer dia.
fn feito(plano: &Plano, id: LembreteId, vez: Date) -> Option<&LembreteFeito> {
    feitos(plano, id, vez, vez).next()
}

/// A vez e o estado da linha do lembrete em `hoje` (D2 e D4 do plano 12); `None` se ele não tem.
fn situacao(
    plano: &Plano,
    id: LembreteId,
    lembrete: &Lembrete,
    hoje: Date,
) -> Option<(Date, EstadoDaLinha)> {
    if lembrete.apagado.is_some() {
        return None;
    }
    match Serie::de(lembrete.tipo) {
        Some(serie) => situacao_da_tarefa(plano, id, serie, hoje),
        None => situacao_da_questao(plano, id, hoje),
    }
}

fn situacao_da_tarefa(
    plano: &Plano,
    id: LembreteId,
    serie: Serie,
    hoje: Date,
) -> Option<(Date, EstadoDaLinha)> {
    let falta = |data: &Date| feito(plano, id, *data).is_none();
    let ultima = serie.ultima(hoje);
    let chegou = ultima.and_then(|n| serie.data(n)).filter(falta);
    if let Some(vez) = chegou
        && serie.vale_em(hoje)
    {
        let estado = if vez < hoje {
            EstadoDaLinha::Venceu
        } else {
            EstadoDaLinha::Aberta
        };
        return Some((vez, estado));
    }
    // uma série nova não herda o riscado da antiga
    let de_hoje = todos_os_feitos(plano, id)
        .rev()
        .find(|f| f.dia == hoje && serie.ultima_data(f.vez) == Some(f.vez));
    if let Some(f) = de_hoje {
        return Some((f.vez, EstadoDaLinha::Feita));
    }
    if let Some(vez) = chegou {
        return Some((vez, EstadoDaLinha::Encerrada));
    }
    // só pula as que já foram feitas adiantadas
    let mut seguintes = (ultima.map_or(0, |n| n + 1)..).map_while(|n| serie.data(n));
    if let Some(vez) = seguintes.find(falta) {
        return Some((vez, EstadoDaLinha::Aberta));
    }
    if serie.repete == Repeticao::Nao {
        return None;
    }
    Some((serie.ultima_data(serie.ate?)?, EstadoDaLinha::Encerrada))
}

fn situacao_da_questao(plano: &Plano, id: LembreteId, hoje: Date) -> Option<(Date, EstadoDaLinha)> {
    if let Some(refeita) = todos_os_feitos(plano, id).find(|f| !f.errou) {
        return (refeita.dia == hoje).then_some((refeita.vez, EstadoDaLinha::Feita));
    }
    let de_hoje = todos_os_feitos(plano, id).rev().find(|f| f.dia == hoje);
    Some(de_hoje.map_or((hoje, EstadoDaLinha::Aberta), |f| {
        (f.vez, EstadoDaLinha::ErrouDeNovo)
    }))
}

/// O dia de que a questão conta (D5 do plano 12): o do último "Errei de novo" ou, sem ele, o em que
/// foi anotada. O clique de hoje não conta ainda: a linha riscada fica no lugar.
fn conta_de(plano: &Plano, linha: &LinhaDePendencia, hoje: Date) -> Date {
    todos_os_feitos(plano, linha.id)
        .map(|f| f.dia)
        .filter(|dia| *dia != hoje)
        .max()
        .unwrap_or(linha.lembrete.criado)
}

/// A segunda-feira em que volta a questão que conta de `dia`.
pub(crate) fn segunda_da_volta(dia: Date) -> Date {
    motor::segunda_de(dia).saturating_add(1.week())
}

fn aberta(linha: &LinhaDePendencia) -> bool {
    matches!(linha.estado, EstadoDaLinha::Aberta | EstadoDaLinha::Venceu)
}

fn contar<'a>(linhas: impl IntoIterator<Item = &'a LinhaDePendencia>) -> u32 {
    let abertas = linhas.into_iter().filter(|l| aberta(l)).count();
    u32::try_from(abertas).unwrap_or(u32::MAX)
}

/// Tudo o que as telas mostram em `agora`.
#[must_use]
pub fn ler(plano: &Plano, agora: DateTime) -> Pendencias {
    let data = agora.date();
    let domingo = motor::segunda_de(data).saturating_add(6.days());
    let (mut hoje, mut esta_semana, mut longo) = (Vec::new(), Vec::new(), Vec::new());
    let (mut questoes, mut encerrados) = (Vec::new(), Vec::new());
    for (&id, lembrete) in &plano.lembretes {
        let Some((vez, estado)) = situacao(plano, id, lembrete, data) else {
            continue;
        };
        let cartao = if lembrete.tipo == TipoDeLembrete::Questao {
            &mut questoes
        } else if estado == EstadoDaLinha::Encerrada {
            &mut encerrados
        } else if vez <= data {
            &mut hoje
        } else if vez <= domingo {
            &mut esta_semana
        } else {
            &mut longo
        };
        cartao.push(LinhaDePendencia {
            id,
            lembrete: lembrete.clone(),
            materia: lembrete.materia.and_then(|m| materia(plano, m)),
            vez,
            estado,
            aberta_ha: u32::try_from((data - lembrete.criado).get_days()).unwrap_or(0),
        });
    }
    // as ordenações são estáveis: no empate, fica a ordem de criação, que é a do id
    for cartao in [&mut hoje, &mut esta_semana, &mut longo] {
        cartao.sort_by_key(|l| l.vez);
    }
    encerrados.sort_by_key(|l| Reverse((l.vez, l.id)));
    questoes.sort_by_cached_key(|l| conta_de(plano, l, data));

    let revisoes = motor::revisoes_da_semana(plano, motor::segunda_de(data));
    let podem_voltar: Vec<&LinhaDePendencia> = questoes
        .iter()
        .filter(|l| aberta(l) && segunda_da_volta(conta_de(plano, l, data)) <= data)
        .collect();
    let dentro = !plano.fases.is_empty() && (plano.inicio..=plano.limite).contains(&data);
    let para_hoje = contar(&hoje);
    // com Revisão de amanhã a domingo, e hoje não, elas ainda têm hora reservada
    let esperam = revisoes.iter().any(|(dia, _)| *dia > data)
        && !revisoes.iter().any(|(dia, _)| *dia == data);
    let no_sino = if dentro && !esperam {
        contar(podem_voltar.iter().copied())
    } else {
        0
    };
    let tarefas = || hoje.iter().chain(&esta_semana).chain(&longo);
    let questoes_do_hoje = no_hoje(plano, agora, &revisoes, &podem_voltar, &questoes);
    let a_vista = questoes_do_hoje.as_ref().map_or(0, |q| q.abertas.len());
    Pendencias {
        tem_plano: !plano.fases.is_empty(),
        semana: dentro.then(|| {
            let (_, numero, total, _) = semana::pilulas(plano, motor::segunda_de(data));
            SemanaDoPlano { numero, total }
        }),
        abertas: contar(tarefas().chain(&questoes)),
        questoes_abertas: contar(&questoes),
        para_hoje,
        categorias: categorias(plano, tarefas),
        sino: Sino {
            numero: para_hoje + u32::from(no_sino > 0),
            lembretes: para_hoje,
            questoes: no_sino,
        },
        no_hoje: questoes_do_hoje,
        revisoes: revisao::no_hoje(plano, agora, a_vista),
        hoje,
        questoes,
        esta_semana,
        longo,
        encerrados,
    }
}

pub(crate) fn materia(plano: &Plano, id: MateriaId) -> Option<MateriaDaSemana> {
    plano.materias.get(&id).map(|m| MateriaDaSemana {
        id,
        nome: m.nome.clone(),
        cor: m.cor.clone(),
        icone: m.icone.clone(),
    })
}

fn categorias<'a, L: Iterator<Item = &'a LinhaDePendencia>>(
    plano: &Plano,
    linhas: impl Fn() -> L,
) -> Vec<CategoriaDaLista> {
    let categorias = plano.categorias.iter();
    categorias
        .map(|(&id, c)| {
            let dela = || {
                linhas().filter(move |l| {
                    matches!(l.lembrete.tipo, TipoDeLembrete::Tarefa { categoria, .. } if categoria == id)
                })
            };
            CategoriaDaLista {
                id,
                nome: c.nome.clone(),
                icone: c.icone.clone(),
                abertas: contar(dela()),
                feitas_hoje: dela().any(|l| l.estado == EstadoDaLinha::Feita),
            }
        })
        .collect()
}

/// Dos `blocos` de hoje, o em andamento; antes ou entre eles, o próximo; depois do último, ele.
pub(crate) fn bloco_da_vez(plano: &Plano, agora: DateTime, blocos: &BTreeSet<u8>) -> Option<u8> {
    let do_dia = motor::blocos_em(plano, agora.date());
    let nao_acabou = |bloco: &&u8| {
        let bloco = do_dia.get(usize::from(**bloco));
        bloco.is_some_and(|b| agora.time() < b.fim)
    };
    blocos.iter().find(nao_acabou).or(blocos.last()).copied()
}

/// As questões do bloco de Revisão da vez.
fn no_hoje(
    plano: &Plano,
    agora: DateTime,
    revisoes: &[(Date, u8)],
    podem_voltar: &[&LinhaDePendencia],
    questoes: &[LinhaDePendencia],
) -> Option<QuestoesDoHoje> {
    let de_hoje = revisoes.iter().filter(|(dia, _)| *dia == agora.date());
    let bloco = bloco_da_vez(plano, agora, &de_hoje.map(|(_, bloco)| *bloco).collect())?;
    let respondidas: Vec<_> = questoes.iter().filter(|l| !aberta(l)).cloned().collect();
    if podem_voltar.is_empty() && respondidas.is_empty() {
        return None;
    }
    let mais = podem_voltar.len().saturating_sub(LINHAS_NA_REVISAO);
    Some(QuestoesDoHoje {
        bloco,
        abertas: podem_voltar
            .iter()
            .take(LINHAS_NA_REVISAO)
            .map(|l| (*l).clone())
            .collect(),
        mais: u32::try_from(mais).unwrap_or(u32::MAX),
        respondidas,
    })
}

/// O primeiro bloco de Revisão para uma questão anotada em `hoje`: da semana seguinte em diante.
/// `None` se não há nenhum até a data limite.
#[must_use]
pub fn volta(plano: &Plano, hoje: Date) -> Option<VoltaNaRevisao> {
    let ultimo_mexido = motor::ultimo_mexido(plano);
    for segunda in segunda_da_volta(hoje).series(1.week()) {
        if segunda > plano.limite {
            break;
        }
        if let Some((dia, bloco)) = motor::revisoes_da_semana(plano, segunda).first() {
            let blocos = motor::blocos_em(plano, *dia);
            let bloco = blocos.get(usize::from(*bloco))?.nome.clone();
            return Some(VoltaNaRevisao { dia: *dia, bloco });
        }
        // dali em diante as semanas se repetem
        if ultimo_mexido.is_none_or(|fim| segunda > fim) {
            break;
        }
    }
    None
}

/// O lembrete, se existe e não foi apagado.
fn vivo(plano: &Plano, id: LembreteId) -> Result<&Lembrete, Erro> {
    let lembrete = plano.lembretes.get(&id);
    lembrete
        .filter(|l| l.apagado.is_none())
        .ok_or(Erro::LembreteMudou)
}

/// O lote de criar (sem `mostrado`) ou editar um lembrete. Prazo e repetição como a janela os
/// mostrava mantêm a série, mesmo que a vez dela já seja outra; senão, começa uma no Prazo. As vezes
/// feitas ficam.
///
/// # Errors
/// `LembreteMudou` se o gravado já não é o que a janela leu, ou se o tipo é outro; `PrazoInvalido`
/// num prazo novo antes de `hoje`, ou no "até" antes do Prazo; `PrazoJaFeito` numa série nova que
/// começaria numa data já feita noutro dia; `MateriaInexistente`, também na apagada que não era a
/// dele; `LoteVazio` se nada muda; e o que `Operacao::validar` recusa.
pub fn salvar(
    plano: &Plano,
    mostrado: Option<Mostrado>,
    dados: DadosDoLembrete,
    hoje: Date,
) -> Result<Vec<Operacao>, Erro> {
    let antes = mostrado.as_ref().map(|m| &m.lembrete);
    if let Some(m) = &mostrado {
        let questao = |tipo| tipo == TipoDeLembrete::Questao;
        if vivo(plano, m.id)? != &m.lembrete || questao(m.lembrete.tipo) != questao(dados.tipo) {
            return Err(Erro::LembreteMudou);
        }
    }
    if let Some(id) = dados.materia
        && antes.is_none_or(|l| l.materia != Some(id))
        && !plano.materias_ativas().any(|(ativa, _)| ativa == id)
    {
        return Err(Erro::MateriaInexistente(id));
    }
    let mut tipo = dados.tipo;
    if let TipoDeLembrete::Tarefa {
        desde, repete, ate, ..
    } = &mut tipo
    {
        let vez = mostrado.as_ref().map(|m| m.vez);
        if (*desde < hoje && Some(*desde) != vez) || ate.is_some_and(|ate| ate < *desde) {
            return Err(Erro::PrazoInvalido);
        }
        let serie = antes.and_then(|l| Serie::de(l.tipo));
        if let Some(serie) = serie.filter(|s| Some(*desde) == vez && s.repete == *repete) {
            *desde = serie.desde;
        } else if mostrado
            .as_ref()
            .and_then(|m| feito(plano, m.id, *desde))
            .is_some_and(|f| f.dia != hoje)
        {
            // a linha sumiria, ou pularia para a data seguinte; a feita hoje ainda fica riscada
            return Err(Erro::PrazoJaFeito);
        }
    }
    let lembrete = Lembrete {
        texto: dados.texto,
        referencia: dados.referencia,
        materia: dados.materia,
        criado: antes.map_or(hoje, |l| l.criado),
        tipo,
        apagado: None,
    };
    let op = if let Some(Mostrado {
        id,
        lembrete: antes,
        ..
    }) = mostrado
    {
        let op = Operacao::DefinirLembrete(id, lembrete).arrumada();
        if op == Operacao::DefinirLembrete(id, antes) {
            return Err(Erro::LoteVazio);
        }
        op
    } else {
        let maior = plano.lembretes.keys().next_back().map_or(0, |id| id.0);
        // no teto do u32, repete o número e `CriarLembrete` recusa
        Operacao::CriarLembrete(LembreteId(maior.saturating_add(1)), lembrete).arrumada()
    };
    op.validar(plano)?;
    Ok(vec![op])
}

/// O lote de apagar um lembrete: as vezes feitas ficam.
///
/// # Errors
/// `LembreteMudou` se ele não existe ou já foi apagado.
pub fn apagar(plano: &Plano, id: LembreteId, hoje: Date) -> Result<Vec<Operacao>, Erro> {
    let lembrete = Lembrete {
        apagado: Some(hoje),
        ..vivo(plano, id)?.clone()
    };
    Ok(vec![Operacao::DefinirLembrete(id, lembrete)])
}

/// O lote de concluir a `vez` que a tela mostrava, ou, com `errou`, do "Errei de novo". Vale a vez
/// aberta de hoje ou a de ontem, porque a meia-noite pode passar entre ler e clicar.
///
/// # Errors
/// `LembreteMudou` em qualquer outra vez, na já marcada e em `errou` num lembrete comum.
pub fn marcar(
    plano: &Plano,
    id: LembreteId,
    vez: Date,
    errou: bool,
    hoje: Date,
) -> Result<Vec<Operacao>, Erro> {
    let lembrete = vivo(plano, id)?;
    let de_agora = situacao(plano, id, lembrete, hoje)
        .filter(|(_, estado)| matches!(estado, EstadoDaLinha::Aberta | EstadoDaLinha::Venceu));
    let ontem = hoje.yesterday().unwrap_or(hoje);
    let vale = match Serie::de(lembrete.tipo) {
        // a vez da questão é o dia da leitura, e respondida hoje ela já não está aberta
        None => de_agora.is_some() && (vez == hoje || (vez == ontem && lembrete.criado <= ontem)),
        // a que ontem ainda não tinha chegado, se segue aberta, é a de agora
        Some(serie) => {
            let de_ontem = serie.ultima_data(ontem).filter(|_| serie.vale_em(ontem));
            !errou && (de_agora.is_some_and(|(v, _)| v == vez) || de_ontem == Some(vez))
        }
    };
    if !vale || feito(plano, id, vez).is_some() {
        return Err(Erro::LembreteMudou);
    }
    Ok(vec![Operacao::MarcarLembrete(LembreteFeito {
        lembrete: id,
        vez,
        dia: hoje,
        errou,
    })])
}

/// O lote de desmarcar a `vez`, marcada hoje ou ontem.
///
/// # Errors
/// `LembreteMudou` se ela não está marcada, se foi marcada antes, ou se o lembrete foi apagado.
pub fn desmarcar(
    plano: &Plano,
    id: LembreteId,
    vez: Date,
    hoje: Date,
) -> Result<Vec<Operacao>, Erro> {
    vivo(plano, id)?;
    let ontem = hoje.yesterday().unwrap_or(hoje);
    let feito = feito(plano, id, vez).filter(|f| f.dia == hoje || f.dia == ontem);
    Ok(vec![Operacao::DesmarcarLembrete(
        *feito.ok_or(Erro::LembreteMudou)?,
    )])
}

/// O lote de criar (sem `id`) ou mudar uma categoria.
///
/// # Errors
/// `CategoriaInexistente`; `LoteVazio` se nada muda; e o que `Operacao::validar` recusa.
pub fn salvar_categoria(
    plano: &Plano,
    id: Option<CategoriaId>,
    categoria: Categoria,
) -> Result<Vec<Operacao>, Erro> {
    let op = if let Some(id) = id {
        let antes = plano.categorias.get(&id);
        let antes = antes.ok_or(Erro::CategoriaInexistente(id))?;
        let op = Operacao::DefinirCategoria(id, categoria).arrumada();
        if op == Operacao::DefinirCategoria(id, antes.clone()) {
            return Err(Erro::LoteVazio);
        }
        op
    } else {
        let maior = plano.categorias.keys().next_back().map_or(0, |id| id.0);
        Operacao::CriarCategoria(CategoriaId(maior.saturating_add(1)), categoria).arrumada()
    };
    op.validar(plano)?;
    Ok(vec![op])
}
