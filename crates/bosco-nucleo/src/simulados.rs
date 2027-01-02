//! Simulados (`docs/sistema/simulados-e-provas.md`): as linhas da tabela, o resultado das listas, a
//! evolução, o nome que a janela sugere e os lotes de salvar e apagar. Nada disso é gravado, e o
//! `motor` não lê nada daqui.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use jiff::civil::Date;
use serde::{Deserialize, Serialize};

use crate::banco::Erro;
use crate::modelo::{
    Acerto, Area, CategoriaDeSimulado, CategoriaDeSimuladoId, Formato, Plano, Simulado, SimuladoId,
};
use crate::operacoes::{Operacao, PROVA, sem_espacos_a_mais};
use crate::rascunho;

/// Quantas provas o gráfico mostra.
const NA_EVOLUCAO: usize = 12;

/// Tudo o que a página Simulados mostra, numa leitura só.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct Simulados {
    /// As que não foram apagadas, em ordem de número.
    pub categorias: Vec<CategoriaLida>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct CategoriaLida {
    pub id: CategoriaDeSimuladoId,
    pub categoria: CategoriaDeSimulado,
    /// Mesmo que só apagado: o formato não muda mais.
    pub tem_registro: bool,
    /// As que têm resultado, mesmo que só em registro apagado: não saem da categoria. Na prova
    /// inteira, a 0.
    pub areas_em_uso: Vec<u8>,
    /// A mais recente primeiro.
    pub linhas: Vec<LinhaDeSimulado>,
    /// As que têm área faltando primeiro e, em cada grupo, a mais recente antes.
    pub provas: Vec<ProvaConhecida>,
    /// O nome que a janela sugere na categoria com meta de tempo; vazio se não há o que sugerir.
    pub proximo_nome: String,
    /// Vazia enquanto nenhuma área tem dois resultados.
    pub evolucao: Vec<Serie>,
}

/// Uma prova, com os registros que se juntaram nela.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct LinhaDeSimulado {
    /// Com a grafia do primeiro registro da prova.
    pub prova: String,
    /// 1 na primeira; 2 em "ENEM 2011 Regular · 2ª vez".
    pub vez: u32,
    /// A do último registro.
    pub data: Date,
    /// Na ordem da categoria, `None` na que não foi feita; vazio na prova inteira.
    pub areas: Vec<Option<Placar>>,
    /// Só do que foi feito; `None` se a prova só foi marcada como feita.
    pub total: Option<Placar>,
    /// Só na categoria com meta de tempo.
    pub resultado: Option<ResultadoDaLista>,
    /// Em ordem de data e, no empate, de criação.
    pub registros: Vec<RegistroLido>,
}

/// Um registro com o número dele, como a janela o leu.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct RegistroLido {
    pub id: SimuladoId,
    pub simulado: Simulado,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct Placar {
    pub certas: u32,
    pub questoes: u32,
    /// Sempre para baixo: 59 de 99 é 59.
    pub por_cento: u8,
}

/// O acerto de uma lista com o tempo dela.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub enum ResultadoDaLista {
    /// 75% ou mais, até a meta.
    DentroDoTempo,
    /// 75% ou mais, acima da meta.
    PassouDoTempo,
    /// Menos de 60%, em menos de 5/8 da meta.
    Rapida,
}

/// Um nome que a janela de registrar sugere.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct ProvaConhecida {
    pub nome: String,
    /// Os nomes das áreas da linha que ainda pode receber outras ou, se nenhuma pode, da última com
    /// acertos; vazio na prova só marcada como feita e na inteira.
    pub ja_tem: Vec<String>,
    /// Há uma linha com acertos em que ainda falta área.
    pub falta: bool,
}

/// A linha de uma área no gráfico.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct Serie {
    /// `None` na prova inteira.
    pub area: Option<u8>,
    /// Da mais antiga para a mais nova.
    pub pontos: Vec<Ponto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct Ponto {
    /// De 0 a 11, a mesma prova em todas as séries: a área que não foi feita pula a posição.
    pub posicao: u8,
    pub prova: String,
    pub vez: u32,
    pub placar: Placar,
}

/// O que a janela de registrar pede para gravar.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct DadosDoSimulado {
    pub categoria: CategoriaDeSimuladoId,
    pub prova: String,
    pub data: Date,
    pub minutos: Option<u16>,
    pub acertos: Vec<Acerto>,
}

/// Os registros que dividem uma linha, em ordem de data e, no empate, de número.
type Grupo<'a> = Vec<(SimuladoId, &'a Simulado)>;

/// A prova sem os espaços a mais nem diferença de maiúsculas: o que diz se duas são a mesma.
fn chave(prova: &str) -> String {
    sem_espacos_a_mais(prova).to_lowercase()
}

/// Os registros da categoria que não foram apagados, em ordem de número.
fn registros(
    plano: &Plano,
    categoria: CategoriaDeSimuladoId,
) -> impl Iterator<Item = (SimuladoId, &Simulado)> {
    let todos = plano.simulados.iter().map(|(id, s)| (*id, s));
    todos.filter(move |(_, s)| s.categoria == categoria && s.apagado.is_none())
}

/// Por `chave` da prova, as linhas dela, da 1ª vez em diante. Cada registro entra na primeira que
/// ainda não tem nenhuma das áreas dele; o sem acertos fica só. Na prova inteira todos têm a área 0,
/// e por isso nenhum se junta.
fn agrupar(mut registros: Grupo<'_>) -> BTreeMap<String, Vec<Grupo<'_>>> {
    registros.sort_by_key(|(id, s)| (s.data, *id));
    let mut provas: BTreeMap<String, Vec<Grupo<'_>>> = BTreeMap::new();
    for (id, s) in registros {
        let tem = |outro: &Simulado| {
            let mut areas = s.acertos.iter().map(|a| a.area);
            areas.any(|area| outro.acertos.iter().any(|a| a.area == area))
        };
        let cabe = |(_, outro): &(_, &Simulado)| !outro.acertos.is_empty() && !tem(outro);
        let linhas = provas.entry(chave(&s.prova)).or_default();
        let livre = linhas
            .iter_mut()
            .find(|l| !s.acertos.is_empty() && l.iter().all(cabe));
        match livre {
            Some(linha) => linha.push((id, s)),
            None => linhas.push(vec![(id, s)]),
        }
    }
    provas
}

/// A soma dos acertos; `None` se não há nenhum.
fn placar<'a>(acertos: impl Iterator<Item = &'a Acerto>) -> Option<Placar> {
    let somar = |(certas, questoes), a: &Acerto| {
        (
            certas + u32::from(a.certas),
            questoes + u32::from(a.questoes),
        )
    };
    let (certas, questoes) = acertos.fold((0, 0), somar);
    let por_cento = (certas * 100).checked_div(questoes)?;
    Some(Placar {
        certas,
        questoes,
        por_cento: u8::try_from(por_cento).unwrap_or(u8::MAX),
    })
}

/// O resultado de uma lista, sem arredondar.
fn resultado(total: Placar, minutos: u16, meta: u16) -> Option<ResultadoDaLista> {
    let (minutos, meta) = (u32::from(minutos), u32::from(meta));
    if total.certas * 4 >= total.questoes * 3 {
        Some(if minutos <= meta {
            ResultadoDaLista::DentroDoTempo
        } else {
            ResultadoDaLista::PassouDoTempo
        })
    } else if total.certas * 5 < total.questoes * 3 && minutos * 8 < meta * 5 {
        Some(ResultadoDaLista::Rapida)
    } else {
        None
    }
}

/// As áreas da categoria, na ordem da tela; nenhuma na prova inteira.
fn areas(formato: &Formato) -> &[Area] {
    match formato {
        Formato::Areas(areas) => areas,
        Formato::Inteira { .. } => &[],
    }
}

fn linha(formato: &Formato, prova: &str, vez: u32, grupo: &Grupo<'_>) -> Option<LinhaDeSimulado> {
    let (_, ultimo) = grupo.last()?;
    let acertos = || grupo.iter().flat_map(|(_, s)| &s.acertos);
    let total = placar(acertos());
    let meta = match formato {
        Formato::Inteira { meta, .. } => *meta,
        Formato::Areas(_) => None,
    };
    Some(LinhaDeSimulado {
        prova: prova.to_owned(),
        vez,
        data: ultimo.data,
        areas: areas(formato)
            .iter()
            .map(|area| placar(acertos().filter(|a| a.area == area.id)))
            .collect(),
        total,
        // na prova inteira o registro está sozinho na linha: o tempo é o dele
        resultado: total
            .zip(ultimo.minutos)
            .zip(meta)
            .and_then(|((total, minutos), meta)| resultado(total, minutos, meta)),
        registros: grupo
            .iter()
            .map(|(id, s)| RegistroLido {
                id: *id,
                simulado: (*s).clone(),
            })
            .collect(),
    })
}

/// Tudo o que a página mostra.
#[must_use]
pub fn ler(plano: &Plano) -> Simulados {
    let categorias = plano.categorias_de_simulado.iter();
    let vivas = categorias.filter(|(_, c)| c.apagada.is_none());
    Simulados {
        categorias: vivas.map(|(id, c)| ler_categoria(plano, *id, c)).collect(),
    }
}

fn ler_categoria(
    plano: &Plano,
    id: CategoriaDeSimuladoId,
    categoria: &CategoriaDeSimulado,
) -> CategoriaLida {
    // também os apagados: trazê-los de volta não pode apontar para uma área que saiu (D3 do plano 14)
    let todos = || plano.simulados.values().filter(|s| s.categoria == id);
    let em_uso: BTreeSet<u8> = todos().flat_map(|s| &s.acertos).map(|a| a.area).collect();

    let mut linhas = Vec::new();
    let mut provas = Vec::new();
    for grupos in agrupar(registros(plano, id).collect()).values() {
        // vale a grafia do primeiro
        let Some((_, primeiro)) = grupos.first().and_then(|g| g.first()) else {
            continue;
        };
        let das_vezes = (1..).zip(grupos);
        let dela: Vec<LinhaDeSimulado> = das_vezes
            .filter_map(|(vez, g)| linha(&categoria.formato, &primeiro.prova, vez, g))
            .collect();
        provas.push((
            dela.iter().map(mais_novo).max(),
            prova(&categoria.formato, &primeiro.prova, &dela),
        ));
        linhas.extend(dela);
    }
    linhas.sort_by_key(|l| Reverse(mais_novo(l)));
    provas.sort_by_key(|(ultimo, p)| Reverse((p.falta, *ultimo)));
    CategoriaLida {
        id,
        categoria: categoria.clone(),
        tem_registro: todos().next().is_some(),
        areas_em_uso: em_uso.into_iter().collect(),
        provas: provas.into_iter().map(|(_, p)| p).collect(),
        proximo_nome: proximo_nome(&categoria.formato, &linhas).unwrap_or_default(),
        evolucao: evolucao(&categoria.formato, &linhas),
        linhas,
    }
}

/// O que põe a linha em ordem: a data e o número do último registro dela.
fn mais_novo(linha: &LinhaDeSimulado) -> (Date, Option<SimuladoId>) {
    (linha.data, linha.registros.last().map(|r| r.id))
}

/// O que a janela diz da prova, com as `linhas` dela da 1ª vez em diante (D10 do plano 14).
fn prova(formato: &Formato, nome: &str, linhas: &[LinhaDeSimulado]) -> ProvaConhecida {
    let com_acertos = || linhas.iter().filter(|l| l.total.is_some());
    let aberta = com_acertos().find(|l| l.areas.contains(&None));
    let ja_tem = aberta.or(com_acertos().next_back()).map(|l| {
        let feitas = areas(formato).iter().zip(&l.areas);
        let feitas = feitas.filter(|(_, placar)| placar.is_some());
        feitas.map(|(area, _)| area.nome.clone()).collect()
    });
    ProvaConhecida {
        nome: nome.to_owned(),
        ja_tem: ja_tem.unwrap_or_default(),
        falta: aberta.is_some(),
    }
}

/// O nome seguinte ao da linha mais recente, pulando os que existem (D7 do plano 14); só na categoria
/// com meta de tempo. `None` se o nome não termina em número, ou se o seguinte não cabe.
fn proximo_nome(formato: &Formato, linhas: &[LinhaDeSimulado]) -> Option<String> {
    let Formato::Inteira { meta: Some(_), .. } = formato else {
        return None;
    };
    let Some(ultima) = linhas.first() else {
        return Some("Lista 1".to_owned());
    };
    // na prova inteira a linha é um registro só, com o nome dele
    let nome = ultima.prova.trim_end();
    let comeco = nome.trim_end_matches(|c: char| c.is_ascii_digit());
    let digitos = &nome[comeco.len()..];
    let existem: BTreeSet<String> = linhas.iter().map(|l| chave(&l.prova)).collect();
    let mut numero: u32 = digitos.parse().ok()?;
    loop {
        numero = numero.checked_add(1)?;
        let seguinte = format!("{comeco}{numero:0largura$}", largura = digitos.len());
        if !existem.contains(&chave(&seguinte)) {
            return (seguinte.chars().count() <= PROVA).then_some(seguinte);
        }
    }
}

/// As séries com algum ponto nas últimas linhas com acertos, que vêm da mais recente para a mais
/// antiga; nenhuma, se nenhuma tem dois.
fn evolucao(formato: &Formato, linhas: &[LinhaDeSimulado]) -> Vec<Serie> {
    let com_acertos = linhas.iter().filter(|l| l.total.is_some());
    let mut ultimas: Vec<&LinhaDeSimulado> = com_acertos.take(NA_EVOLUCAO).collect();
    ultimas.reverse();
    let serie = |area, placar: &dyn Fn(&LinhaDeSimulado) -> Option<Placar>| Serie {
        area,
        pontos: (0..)
            .zip(&ultimas)
            .filter_map(|(posicao, l)| {
                Some(Ponto {
                    posicao,
                    prova: l.prova.clone(),
                    vez: l.vez,
                    placar: placar(l)?,
                })
            })
            .collect(),
    };
    let mut series: Vec<Serie> = match formato {
        Formato::Areas(areas) => areas
            .iter()
            .enumerate()
            .map(|(i, a)| serie(Some(a.id), &|l| l.areas.get(i).copied().flatten()))
            .collect(),
        Formato::Inteira { .. } => vec![serie(None, &|l| l.total)],
    };
    if series.iter().all(|s| s.pontos.len() < 2) {
        return Vec::new();
    }
    series.retain(|s| !s.pontos.is_empty());
    series
}

/// O número de um registro novo. No teto do u32, repete o último e `CriarSimulado` recusa.
fn numero_novo(plano: &Plano) -> SimuladoId {
    let maior = plano.simulados.keys().next_back().map_or(0, |id| id.0);
    SimuladoId(maior.saturating_add(1))
}

fn simulado(dados: DadosDoSimulado) -> Simulado {
    Simulado {
        categoria: dados.categoria,
        prova: dados.prova,
        data: dados.data,
        minutos: dados.minutos,
        acertos: dados.acertos,
        apagado: None,
    }
}

/// A vez em que o registro cairia se fosse salvo assim; com `id`, na edição dele, sem contar o que
/// ele é agora.
#[must_use]
pub fn lugar(plano: &Plano, id: Option<SimuladoId>, dados: &DadosDoSimulado) -> u32 {
    let este = id.unwrap_or_else(|| numero_novo(plano));
    let novo = simulado(dados.clone());
    let outros = registros(plano, dados.categoria).filter(|(id, _)| *id != este);
    let provas = agrupar(outros.chain([(este, &novo)]).collect());
    let linhas = provas.get(&chave(&dados.prova)).into_iter().flatten();
    (1..)
        .zip(linhas)
        .find(|(_, linha)| linha.iter().any(|(id, _)| *id == este))
        .map_or(1, |(vez, _)| vez)
}

/// O registro, se existe e não foi apagado.
fn vivo(plano: &Plano, id: SimuladoId) -> Result<&Simulado, Erro> {
    let simulado = plano.simulados.get(&id);
    simulado
        .filter(|s| s.apagado.is_none())
        .ok_or(Erro::SimuladoMudou)
}

/// A categoria, se existe e não foi apagada.
fn viva(plano: &Plano, id: CategoriaDeSimuladoId) -> Result<&CategoriaDeSimulado, Erro> {
    let categoria = plano.categorias_de_simulado.get(&id);
    categoria
        .filter(|c| c.apagada.is_none())
        .ok_or(Erro::CategoriaDeSimuladoMudou)
}

/// O lote de registrar (sem `mostrado`) ou editar um simulado.
///
/// # Errors
/// `SimuladoMudou` se o gravado já não é o que a janela leu, ou se a categoria é outra;
/// `CategoriaDeSimuladoMudou` se ela foi apagada ou já não tem uma das áreas;
/// `DataDoSimuladoInvalida` depois de `hoje`; `LoteVazio` se nada muda; e o que `Operacao::validar`
/// recusa.
pub fn salvar(
    plano: &Plano,
    mostrado: Option<RegistroLido>,
    dados: DadosDoSimulado,
    hoje: Date,
) -> Result<Vec<Operacao>, Erro> {
    if let Some(m) = &mostrado
        && (vivo(plano, m.id)? != &m.simulado || m.simulado.categoria != dados.categoria)
    {
        return Err(Erro::SimuladoMudou);
    }
    let formato = &viva(plano, dados.categoria)?.formato;
    if !dados.acertos.iter().all(|a| formato.tem(a.area)) {
        return Err(Erro::CategoriaDeSimuladoMudou);
    }
    if dados.data > hoje {
        return Err(Erro::DataDoSimuladoInvalida);
    }
    let novo = simulado(dados);
    let op = if let Some(RegistroLido { id, simulado }) = mostrado {
        let op = Operacao::DefinirSimulado(id, novo).arrumada();
        if op == Operacao::DefinirSimulado(id, simulado) {
            return Err(Erro::LoteVazio);
        }
        op
    } else {
        Operacao::CriarSimulado(numero_novo(plano), novo).arrumada()
    };
    op.validar(plano)?;
    Ok(vec![op])
}

/// O lote de apagar um simulado.
///
/// # Errors
/// `SimuladoMudou` se ele não existe ou já foi apagado; `CategoriaDeSimuladoMudou` se a categoria
/// dele foi apagada.
pub fn apagar(plano: &Plano, id: SimuladoId, hoje: Date) -> Result<Vec<Operacao>, Erro> {
    let atual = vivo(plano, id)?;
    viva(plano, atual.categoria)?;
    let simulado = Simulado {
        apagado: Some(hoje),
        ..atual.clone()
    };
    Ok(vec![Operacao::DefinirSimulado(id, simulado)])
}

/// O lote de criar (sem `mostrada`) ou mudar uma categoria. A área com número 0 é nova, e recebe o
/// maior da categoria gravada mais um, mesmo que o dono dele saia agora.
///
/// # Errors
/// `CategoriaDeSimuladoMudou` se a gravada já não é a que a janela leu; `AreasInvalidas` se uma área
/// tem um número que a categoria não tem, ou se depois do maior não há outro; `LoteVazio` se nada
/// muda; e o que `Operacao::validar` recusa.
pub fn salvar_categoria(
    plano: &Plano,
    mostrada: Option<(CategoriaDeSimuladoId, CategoriaDeSimulado)>,
    mut categoria: CategoriaDeSimulado,
) -> Result<Vec<Operacao>, Erro> {
    if let Some((id, antes)) = &mostrada
        && viva(plano, *id)? != antes
    {
        return Err(Erro::CategoriaDeSimuladoMudou);
    }
    categoria.apagada = None;
    if let Formato::Areas(novas) = &mut categoria.formato {
        let gravadas = mostrada
            .as_ref()
            .map_or(&[][..], |(_, c)| areas(&c.formato));
        let mut maior = gravadas.iter().map(|a| a.id).max().unwrap_or(0);
        for area in novas {
            if area.id == 0 {
                maior = maior.checked_add(1).ok_or(Erro::AreasInvalidas)?;
                area.id = maior;
            } else if !gravadas.iter().any(|a| a.id == area.id) {
                return Err(Erro::AreasInvalidas);
            }
        }
    }
    let op = if let Some((id, antes)) = mostrada {
        let op = Operacao::DefinirCategoriaDeSimulado(id, categoria).arrumada();
        if op == Operacao::DefinirCategoriaDeSimulado(id, antes) {
            return Err(Erro::LoteVazio);
        }
        op
    } else {
        let maior = plano.categorias_de_simulado.keys().next_back();
        // no teto do u32, repete o número e `CriarCategoriaDeSimulado` recusa
        let id = CategoriaDeSimuladoId(maior.map_or(0, |id| id.0).saturating_add(1));
        Operacao::CriarCategoriaDeSimulado(id, categoria).arrumada()
    };
    op.validar(plano)?;
    Ok(vec![op])
}

/// O lote de apagar uma categoria: os registros dela não mudam, e somem junto.
///
/// # Errors
/// `CategoriaDeSimuladoMudou` se ela não existe ou já foi apagada.
pub fn apagar_categoria(
    plano: &Plano,
    id: CategoriaDeSimuladoId,
    hoje: Date,
) -> Result<Vec<Operacao>, Erro> {
    let categoria = CategoriaDeSimulado {
        apagada: Some(hoje),
        ..viva(plano, id)?.clone()
    };
    Ok(vec![Operacao::DefinirCategoriaDeSimulado(id, categoria)])
}

/// O lote de "Usar as do ENEM", para quem não tem categoria nenhuma.
///
/// # Errors
/// `CategoriaDeSimuladoMudou` se já há alguma que não foi apagada.
pub fn usar_do_enem(plano: &Plano) -> Result<Vec<Operacao>, Erro> {
    let mut categorias = plano.categorias_de_simulado.values();
    if categorias.any(|c| c.apagada.is_none()) {
        return Err(Erro::CategoriaDeSimuladoMudou);
    }
    Ok(rascunho::criar_categorias_de_simulado(plano).collect())
}
