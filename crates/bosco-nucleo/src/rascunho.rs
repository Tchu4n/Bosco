//! O rascunho do assistente inicial: as respostas da pessoa antes do Começar, a conferência de
//! cada passo, a prévia do plano e o arquivo `rascunho.json` ao lado do banco
//! (`docs/sistema/assistente-inicial.md`, decisão D4 do plano 2).
//!
//! O rascunho não é plano: fica fora do banco e do histórico, e só vira plano em
//! `Banco::criar_plano`. Toda regra do assistente mora aqui; a interface só mostra.

use std::collections::BTreeSet;
use std::io::Write;
use std::path::Path;

use jiff::ToSpan;
use jiff::civil::{Date, DateTime, Weekday};
use serde::{Deserialize, Serialize};

use crate::banco::Erro;
use crate::modelo::{
    Assunto, AssuntoId, Bloco, CategoriaDeSimuladoId, CategoriaId, Celula, Estado, Fase, Materia,
    MateriaId, Perfil, TipoAssunto, TipoFase,
};
use crate::modelos::{self, Modelo, RetaFinal, UsoDoPeriodo};
use crate::operacoes::{self, LIMITE_MAXIMO, NOME_MATERIA, Operacao};
use crate::rotina::{self, FimDoPlano};

/// A versão do formato do arquivo; um arquivo de outra versão é ignorado.
const VERSAO: u8 = 1;

/// O nome do arquivo, na pasta do banco.
const ARQUIVO: &str = "rascunho.json";

/// Planos com tantos meses ou mais são "longos".
const MESES_DE_PLANO_LONGO: u32 = 6;

/// Planos com menos semanas que isto ganham aviso.
const SEMANAS_MINIMAS: i32 = 4;

/// Uma matéria do passo 3, com os assuntos que a pessoa digitou ou colou no passo 5 (dentro da
/// matéria, para que renomeá-la não os perca). `marcada` é falso para a matéria do modelo que a
/// pessoa desmarcou.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct MateriaDoRascunho {
    pub nome: String,
    pub icone: String,
    /// O token de cor do tema, como `materia/mat`.
    pub cor: String,
    pub marcada: bool,
    /// A posição da matéria em `modelos::materias_enem()` se ela veio do modelo ENEM (a grade
    /// acha a matéria por aqui, então renomear não a tira da grade); `None` nas acrescentadas.
    #[serde(default)]
    pub modelo: Option<u8>,
    /// Um assunto por item; os vazios (só espaços) são ignorados na prévia e no Começar.
    pub assuntos: Vec<String>,
}

/// Tudo o que a pessoa respondeu no assistente, e o passo em que parou.
///
/// No modelo ENEM, as 6 primeiras `materias` são as do modelo, na ordem de
/// `modelos::materias_enem()`; as que a pessoa acrescenta vêm depois.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct Rascunho {
    pub versao: u8,
    pub modelo: Modelo,
    /// O passo em que a pessoa está, de 1 (Perfil) a 5 (Assuntos); 6 é o Resumo.
    pub passo: u8,
    pub perfil: Perfil,
    pub nome_plano: String,
    pub inicio: Date,
    /// `None` enquanto a pessoa não escolheu (do zero).
    pub limite: Option<Date>,
    pub reta_final: RetaFinal,
    pub materias: Vec<MateriaDoRascunho>,
    pub blocos: Vec<Bloco>,
    #[serde(with = "crate::modelo::dias_iso")]
    #[cfg_attr(feature = "specta", specta(type = Vec<u8>))] // número ISO, como o serde escreve
    pub dias_ativos: Vec<Weekday>,
    pub tempo_livre_minutos_semana: u16,
    /// Só vale no modelo ENEM; ausente nos rascunhos gravados antes do plano 10.
    #[serde(default)]
    pub uso_do_periodo: UsoDoPeriodo,
}

/// O que a conferência de um passo achou. Na interface, cada erro vai como o `Erro::tipo()` (texto
/// fixo, sem o conteúdo da pessoa).
#[derive(Debug, Default, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct Conferencia {
    /// O que a spec diz que é obrigatório e falta ou está errado: impede de continuar.
    #[serde(serialize_with = "tipos_dos_erros")]
    #[cfg_attr(feature = "specta", specta(type = Vec<String>))]
    pub erros: Vec<Erro>,
    /// O que só se avisa: não impede.
    pub avisos: Vec<AvisoRascunho>,
    /// As matérias (posição em `Rascunho::materias`) com erro de nome e o código do erro
    /// (`nome_de_materia_invalido` ou `nome_de_materia_repetido`), para a tela apontar a linha.
    pub materias_com_erro: Vec<(u32, String)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub enum AvisoRascunho {
    /// O plano tem menos de 4 semanas (arredondado para baixo).
    PlanoCurto { semanas: u8 },
}

fn tipos_dos_erros<S: serde::Serializer>(erros: &[Erro], s: S) -> Result<S::Ok, S::Error> {
    s.collect_seq(erros.iter().map(Erro::tipo))
}

/// O retrato do plano que a coluna da direita do assistente mostra; nada nele é calculado na
/// interface.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct Previa {
    /// "Bom dia, <nome>", ou "Bom dia" sem nome. A hora do dia (boa tarde, boa noite) é da tela.
    pub saudacao: String,
    /// As fases do modelo, com a grade gerada na primeira; vazio enquanto as datas não valem.
    pub fases: Vec<Fase>,
    /// As matérias marcadas, em ordem.
    pub materias: Vec<MateriaDoRascunho>,
    /// A semana: uma célula por dia de estudo e bloco. Os ids de matéria são provisórios, de 1 a
    /// n, na ordem das matérias marcadas (os mesmos do Começar num banco sem matérias).
    pub semana: Vec<Celula>,
    /// Nome e quantidade de assuntos de cada matéria marcada, na mesma ordem.
    pub assuntos_por_materia: Vec<(String, u32)>,
    /// Meses inteiros do início à data limite; 0 sem data limite válida.
    pub meses: u32,
    /// O plano tem 6 meses ou mais (a tela põe o cartão de IA em destaque).
    pub plano_longo: bool,
    /// Semanas da reta final que vale até a data limite, se for um número exato.
    pub semanas_da_reta_final: Option<u32>,
    /// Se os assuntos cabem, como a Configuração dirá logo depois do Começar; `None` enquanto o
    /// rascunho tem erro.
    pub fim: Option<FimDoPlano>,
    /// Se "Matérias diferentes" e "Uma matéria só" dão grades diferentes: só então há o que
    /// escolher.
    pub escolhe_uso: bool,
}

/// O que `ler_com_motivo` achou na pasta.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Leitura {
    Rascunho(Box<Rascunho>),
    /// Não há arquivo: o assistente ainda não foi começado.
    Ausente,
    /// O arquivo existe, mas não abre ou é de uma versão desconhecida: quem chama registra um
    /// aviso (sem conteúdo da pessoa nem caminho) e segue como se não houvesse rascunho.
    Ilegivel,
}

impl Rascunho {
    /// O rascunho de quem acabou de escolher o modelo: início na próxima segunda depois de
    /// `hoje`, e os padrões do modelo. ENEM: "ENEM <ano>", data limite no primeiro domingo de
    /// novembro com pelo menos 4 semanas, reta final Padrão, as 6 matérias marcadas e 4 h de
    /// tempo livre por semana. Do zero: nome e data limite vazios, reta final Sem, nenhuma
    /// matéria e nenhum tempo livre. Em ambos: blocos e dias padrão.
    #[must_use]
    pub fn novo(modelo: Modelo, hoje: Date) -> Rascunho {
        let inicio = hoje.nth_weekday(1, Weekday::Monday).unwrap_or(hoje);
        let (nome_plano, limite, reta_final, materias, tempo_livre) = match modelo {
            Modelo::Enem => {
                let limite = modelos::data_limite_enem(inicio);
                (
                    format!("ENEM {}", limite.year()),
                    Some(limite),
                    RetaFinal::Padrao,
                    modelos::materias_enem()
                        .into_iter()
                        .zip(0_u8..)
                        .map(|(m, posicao)| MateriaDoRascunho {
                            nome: m.nome,
                            icone: m.icone,
                            cor: m.cor,
                            marcada: true,
                            modelo: Some(posicao),
                            assuntos: Vec::new(),
                        })
                        .collect(),
                    240,
                )
            }
            Modelo::DoZero => (String::new(), None, RetaFinal::Sem, Vec::new(), 0),
        };
        Rascunho {
            versao: VERSAO,
            modelo,
            passo: 1,
            perfil: Perfil::default(),
            nome_plano,
            inicio,
            limite,
            reta_final,
            materias,
            blocos: modelos::blocos_padrao(),
            dias_ativos: modelos::dias_padrao(),
            tempo_livre_minutos_semana: tempo_livre,
            uso_do_periodo: UsoDoPeriodo::default(),
        }
    }

    /// Confere um passo: 1 Perfil, 2 Datas, 3 Matérias, 4 Dia, 5 Assuntos; qualquer outro número
    /// (o Resumo, ou o Começar) confere todos. Só é erro o que a spec diz que é obrigatório
    /// (datas válidas, pelo menos uma matéria, pelo menos um bloco e um dia, horários sem se
    /// sobrepor, e os limites de tamanho); o resto é aviso. Os assuntos nunca dão erro.
    #[must_use]
    pub fn conferir(&self, passo: u8) -> Conferencia {
        let todos = !(1..=5).contains(&passo);
        let mut c = Conferencia::default();
        if todos || passo == 1 {
            c.erros
                .extend(operacoes::conferir_perfil(&self.perfil).err());
        }
        if todos || passo == 2 {
            self.conferir_datas(&mut c);
        }
        if todos || passo == 3 {
            self.conferir_materias(&mut c);
        }
        if todos || passo == 4 {
            c.erros
                .extend(operacoes::conferir_blocos(&self.blocos, &self.dias_ativos).err());
        }
        c
    }

    fn conferir_datas(&self, c: &mut Conferencia) {
        let Some(limite) = self.limite else {
            c.erros.push(Erro::SemDataLimite);
            return;
        };
        if limite > LIMITE_MAXIMO {
            c.erros.push(Erro::LimiteLongeDemais);
            return;
        }
        if limite <= self.inicio {
            c.erros.push(Erro::LimiteAntesDoInicio);
            return;
        }
        let dias = (limite - self.inicio).get_days();
        if dias / 7 < SEMANAS_MINIMAS {
            let semanas = u8::try_from(dias / 7).unwrap_or(0);
            c.avisos.push(AvisoRascunho::PlanoCurto { semanas });
        }
    }

    fn conferir_materias(&self, c: &mut Conferencia) {
        let mut vistos = BTreeSet::new();
        let mut marcadas = 0_usize;
        for (i, m) in self.materias.iter().enumerate().filter(|(_, m)| m.marcada) {
            marcadas += 1;
            let nome = m.nome.trim();
            let erro = if nome.is_empty() || nome.chars().count() > NOME_MATERIA {
                Erro::NomeDeMateriaInvalido(m.nome.clone())
            } else if !vistos.insert(nome.to_lowercase()) {
                Erro::NomeDeMateriaRepetido(nome.to_owned())
            } else {
                continue;
            };
            c.materias_com_erro
                .push((u32::try_from(i).unwrap_or(u32::MAX), erro.tipo().to_owned()));
            c.erros.push(erro);
        }
        if marcadas == 0 {
            c.erros.push(Erro::SemMateria);
        }
    }

    /// Os ids que cada matéria do rascunho terá, na mesma ordem de `materias`: `Some` só nas
    /// marcadas, contando de `primeiro` (1 na prévia).
    fn ids(&self, primeiro: u32) -> Vec<Option<MateriaId>> {
        let mut proximo = primeiro;
        self.materias
            .iter()
            .map(|m| {
                m.marcada.then(|| {
                    let id = MateriaId(proximo);
                    proximo = proximo.saturating_add(1);
                    id
                })
            })
            .collect()
    }

    fn grade(&self, ids: &[Option<MateriaId>], uso: UsoDoPeriodo) -> Vec<Celula> {
        // no ENEM a grade tem uma posição por matéria do modelo, achada pelo campo `modelo`; as
        // matérias acrescentadas pela pessoa ficam sem célula
        let do_modelo: Vec<Option<MateriaId>>;
        let posicoes = match self.modelo {
            Modelo::Enem => {
                do_modelo = (0_u8..)
                    .take(modelos::materias_enem().len())
                    .map(|posicao| {
                        self.materias
                            .iter()
                            .zip(ids)
                            .find(|(m, _)| m.marcada && m.modelo == Some(posicao))
                            .and_then(|(_, id)| *id)
                    })
                    .collect();
                &do_modelo[..]
            }
            Modelo::DoZero => ids,
        };
        modelos::grade(self.modelo, posicoes, &self.blocos, &self.dias_ativos, uso)
    }

    /// A reta final que vale: a Padrão (`DIAS_DA_RETA_FINAL` dias antes do limite) que cairia no início do plano
    /// ou antes dele vira Sem, porque plano curto começa sem reta final (spec do assistente).
    fn reta_final_efetiva(&self, limite: Date) -> RetaFinal {
        match self.reta_final {
            RetaFinal::Padrao
                if limite.saturating_sub(modelos::DIAS_DA_RETA_FINAL.days()) <= self.inicio =>
            {
                RetaFinal::Sem
            }
            outra => outra,
        }
    }

    /// As fases do modelo com a grade na primeira (as seguintes herdam); vazio se as datas não
    /// valem.
    fn fases_com_grade(&self, ids: &[Option<MateriaId>]) -> Vec<Fase> {
        let Some(limite) = self.limite.filter(|l| *l > self.inicio) else {
            return Vec::new();
        };
        let mut fases = modelos::fases(
            self.modelo,
            self.inicio,
            limite,
            self.reta_final_efetiva(limite),
        );
        if let Some(primeira) = fases.first_mut() {
            primeira.grade = Some(self.grade(ids, self.uso_do_periodo));
        }
        fases
    }

    /// Meses inteiros do início à data limite (0 sem data limite depois do início).
    fn meses(&self) -> u32 {
        let Some(limite) = self.limite.filter(|l| *l > self.inicio) else {
            return 0;
        };
        self.inicio
            .until((jiff::Unit::Month, limite))
            .map_or(0, |s| u32::try_from(s.get_months()).unwrap_or(0))
    }

    /// O retrato do plano com o que há até agora, visto em `agora`; não grava nada.
    #[must_use]
    pub fn previa(&self, agora: DateTime) -> Previa {
        let ids = self.ids(1);
        let marcadas: Vec<&MateriaDoRascunho> =
            self.materias.iter().filter(|m| m.marcada).collect();
        let nome = self.perfil.nome.trim();
        let fases = self.fases_com_grade(&ids);
        Previa {
            saudacao: if nome.is_empty() {
                "Bom dia".to_owned()
            } else {
                format!("Bom dia, {nome}")
            },
            meses: self.meses(),
            plano_longo: self.meses() >= MESES_DE_PLANO_LONGO,
            semanas_da_reta_final: self.limite.and_then(|limite| {
                let reta = fases.iter().find(|f| f.tipo == TipoFase::SoSimulados)?;
                let dias = (limite - reta.inicio).get_days();
                (dias > 0 && dias % 7 == 0).then(|| u32::try_from(dias / 7).unwrap_or(0))
            }),
            fases,
            materias: marcadas.iter().map(|m| (*m).clone()).collect(),
            semana: self.grade(&ids, self.uso_do_periodo),
            // no do zero o uso não conta, e as duas saem iguais
            escolhe_uso: self.grade(&ids, UsoDoPeriodo::Variado)
                != self.grade(&ids, UsoDoPeriodo::UmaMateria),
            assuntos_por_materia: marcadas
                .iter()
                .map(|m| {
                    (
                        m.nome.clone(),
                        u32::try_from(nomes(&m.assuntos).count()).unwrap_or(u32::MAX),
                    )
                })
                .collect(),
            fim: self.fim(agora),
        }
    }

    /// O fim do plano que o Começar criaria num banco vazio. Qualquer erro dá `None`: a conta nunca
    /// derruba a prévia.
    fn fim(&self, agora: DateTime) -> Option<FimDoPlano> {
        let mut plano = Estado::default();
        let ops = self.operacoes(&plano).ok()?;
        rotina::aplicar(&mut plano, &ops).ok()?;
        rotina::ler(&plano, agora).map(|r| r.fim)
    }

    /// As operações do Começar, a partir do `estado` lido dentro da transação: o perfil, o plano
    /// (datas, blocos, dias, tempo livre e fases com a grade), as matérias marcadas, as categorias
    /// de lembrete do modelo e os assuntos (tipo Aula, 1 bloco) na ordem. Os ids de matéria e de
    /// categoria seguem o maior que já existe, e os de assunto vêm de `operacoes::proximo_assunto`.
    ///
    /// # Errors
    /// O primeiro erro de `conferir` de todos os passos.
    pub(crate) fn operacoes(&self, estado: &Estado) -> Result<Vec<Operacao>, Erro> {
        if let Some(erro) = self.conferir(0).erros.into_iter().next() {
            return Err(erro);
        }
        let limite = self.limite.ok_or(Erro::SemDataLimite)?;
        let maior = estado.materias.keys().map(|m| m.0).max().unwrap_or(0);
        let ids = self.ids(maior.saturating_add(1));
        let mut operacoes = vec![
            Operacao::DefinirPerfil(self.perfil.clone()),
            Operacao::DefinirPlano {
                nome: self.nome_plano.trim().to_owned(),
                inicio: self.inicio,
                limite,
                fases: self.fases_com_grade(&ids),
                blocos: self.blocos.clone(),
                dias_ativos: self.dias_ativos.clone(),
                tempo_livre_minutos_semana: self.tempo_livre_minutos_semana,
            },
        ];
        let mut proximo = operacoes::proximo_assunto(estado).0;
        let mut assuntos = Vec::new();
        for (m, id) in self.materias.iter().zip(&ids) {
            let Some(id) = *id else { continue };
            operacoes.push(Operacao::CriarMateria(
                id,
                Materia {
                    nome: m.nome.trim().to_owned(),
                    icone: m.icone.clone(),
                    cor: m.cor.clone(),
                    apagada: None,
                },
            ));
            for nome in nomes(&m.assuntos) {
                assuntos.push(Operacao::InserirAssunto {
                    assunto: Assunto {
                        id: AssuntoId(proximo),
                        materia: id,
                        nome: nome.to_owned(),
                        blocos: 1,
                        adiamentos: 0,
                        tipo: TipoAssunto::Aula,
                    },
                    antes_de: None,
                });
                proximo = proximo.saturating_add(1);
            }
        }
        // a "Aula" pode ter vindo da migração, com o plano de antes desfeito
        let existe = |nome: &str| {
            let mut categorias = estado.categorias.values();
            categorias.any(|c| c.nome.trim().to_lowercase() == nome.to_lowercase())
        };
        let maior = estado.categorias.keys().map(|c| c.0).max().unwrap_or(0);
        operacoes.extend(
            (maior.saturating_add(1)..)
                .map(CategoriaId)
                .zip(
                    modelos::categorias(self.modelo)
                        .into_iter()
                        .filter(|c| !existe(&c.nome)),
                )
                .map(|(id, c)| Operacao::CriarCategoria(id, c)),
        );
        if self.modelo == Modelo::Enem {
            operacoes.extend(criar_categorias_de_simulado(estado));
        }
        operacoes.extend(assuntos);
        Ok(operacoes)
    }
}

/// As categorias de simulado prontas que faltam em `estado`; o nome de uma apagada está livre, mas o
/// número dela, não.
pub(crate) fn criar_categorias_de_simulado(estado: &Estado) -> impl Iterator<Item = Operacao> {
    let existe = |nome: &str| {
        let mut categorias = estado.categorias_de_simulado.values();
        categorias.any(|c| c.apagada.is_none() && c.nome.to_lowercase() == nome.to_lowercase())
    };
    let maior = estado.categorias_de_simulado.keys().map(|c| c.0).max();
    (maior.unwrap_or(0).saturating_add(1)..)
        .map(CategoriaDeSimuladoId)
        .zip(
            modelos::categorias_de_simulado()
                .into_iter()
                .filter(move |c| !existe(&c.nome)),
        )
        .map(|(id, c)| Operacao::CriarCategoriaDeSimulado(id, c))
}

/// Os assuntos com texto, sem os espaços das pontas; os vazios saem.
fn nomes(assuntos: &[String]) -> impl Iterator<Item = &str> {
    assuntos.iter().map(|a| a.trim()).filter(|a| !a.is_empty())
}

/// Lê `rascunho.json` da `pasta` do banco. Sem arquivo, ou com um arquivo que não abre ou é de
/// versão desconhecida, devolve `Ok(None)`: o app volta ao Hoje vazio. Quem quiser registrar o
/// arquivo ruim usa `ler_com_motivo`.
///
/// # Errors
/// Nunca falha hoje; o `Result` fica para uma falha futura que não seja de formato.
pub fn ler(pasta: &Path) -> Result<Option<Rascunho>, Erro> {
    Ok(match ler_com_motivo(pasta)? {
        Leitura::Rascunho(r) => Some(*r),
        Leitura::Ausente | Leitura::Ilegivel => None,
    })
}

/// Como `ler`, mas diz se o `None` foi por não haver arquivo ou por ele estar ruim. O núcleo
/// não tem registro (log) próprio: quem chama registra o `Ilegivel` sem o conteúdo da pessoa nem
/// o caminho.
///
/// # Errors
/// Nunca falha hoje (veja `ler`).
pub fn ler_com_motivo(pasta: &Path) -> Result<Leitura, Erro> {
    let texto = match std::fs::read(pasta.join(ARQUIVO)) {
        Ok(texto) => texto,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Leitura::Ausente),
        Err(_) => return Ok(Leitura::Ilegivel),
    };
    let Ok(json) = serde_json::from_slice::<serde_json::Value>(&texto) else {
        return Ok(Leitura::Ilegivel);
    };
    if json.get("versao").and_then(serde_json::Value::as_u64) != Some(u64::from(VERSAO)) {
        return Ok(Leitura::Ilegivel);
    }
    Ok(serde_json::from_value(json).map_or(Leitura::Ilegivel, |r| Leitura::Rascunho(Box::new(r))))
}

/// Grava `r` em `rascunho.json` na `pasta`: escreve um arquivo temporário na mesma pasta e troca
/// o nome (atômico no mesmo disco), então um fechamento no meio da gravação nunca deixa o
/// arquivo pela metade.
///
/// # Errors
/// Falha de arquivo (`Erro::Io`) ou do JSON.
pub fn gravar(pasta: &Path, r: &Rascunho) -> Result<(), Erro> {
    let temporario = pasta.join(format!("{ARQUIVO}.tmp"));
    let escrever = || -> Result<(), Erro> {
        let mut arquivo = std::fs::File::create(&temporario)?;
        arquivo.write_all(&serde_json::to_vec(r)?)?;
        arquivo.sync_all()?;
        Ok(std::fs::rename(&temporario, pasta.join(ARQUIVO))?)
    };
    let resultado = escrever();
    if resultado.is_err() {
        // melhor esforço: o temporário não deve ficar para trás
        let _ = std::fs::remove_file(&temporario);
    }
    resultado
}

/// Apaga `rascunho.json` (o app chama depois do Começar); sem arquivo, não é erro.
///
/// # Errors
/// Falha de arquivo (`Erro::Io`) que não seja o arquivo não existir.
pub fn apagar(pasta: &Path) -> Result<(), Erro> {
    match std::fs::remove_file(pasta.join(ARQUIVO)) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.into()),
        _ => Ok(()),
    }
}
