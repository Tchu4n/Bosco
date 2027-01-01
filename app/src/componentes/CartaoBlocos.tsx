import { Alert, Radio, Text } from '@mantine/core';
import { CheckIcon, InfoIcon, SunIcon, WarningIcon, XIcon } from '@phosphor-icons/react';
import { useCallback, useEffect, useRef, useState, type RefObject } from 'react';

import { commands, type Bloco, type EfeitoNosHorarios_Serialize, type Horarios_Serialize, type PedidoDeHorarios_Deserialize, type Rotina_Serialize, type ValeDesde } from '../bindings';
import c from '../telas/Configuracao.module.css';
import { fraseDaFalha } from '../telas/frases-da-fila';
import { diaComData } from '../telas/frases-da-rotina';
import { avisoDosHorarios, frasesDosHorarios, fraseDeHojeNaoDa } from '../telas/frases-do-plano';
import { recusaDaFila } from '../telas/frases-do-efeito';
import { agoraLocal } from '../telas/hoje-do-banco';
import { data } from '../telas/modais/aplicar-a-troca';
import m from '../telas/modais/Modais.module.css';
import { Recusa } from '../telas/modais/NaFila';
import { somarDias } from '../telas/semana-do-banco';
import a from './adesivo.module.css';
import blocoCss from './Bloco.module.css';
import { BotaoAdesivo } from './BotaoAdesivo';
import { CamposDoDia } from './CamposDoDia';
import { Selo } from './Selo';

const opcao = { inner: `${c.bolinha} ${a.adesivo} ${a.liso}` };

/** Os que o passo "Dia" mostra embaixo do campo; os outros vão para o pé do cartão. */
const DOS_CAMPOS = ['sem_bloco', 'bloco_invalido', 'blocos_sobrepostos', 'sem_dia'];

type Valores = { blocos: (Bloco & { linha: number | null })[]; dias_ativos: number[]; tempo_livre_minutos_semana: number };
const valoresDe = (h: Horarios_Serialize): Valores => ({
  blocos: h.blocos.map(({ linha, bloco }) => ({ ...bloco, linha })),
  dias_ativos: [...h.dias_ativos].sort((a, b) => a - b),
  tempo_livre_minutos_semana: h.tempo_livre_minutos_semana,
});
const soBloco = ({ nome, inicio, fim }: Bloco): Bloco => ({ nome, inicio, fim });
const pedidoDe = (v: Valores, desde: ValeDesde): PedidoDeHorarios_Deserialize => ({ ...v, blocos: v.blocos.map((b) => ({ linha: b.linha, bloco: soBloco(b) })), desde });
const novoBloco = (blocos: Valores['blocos']) => commands.blocoNovo(blocos.map(soBloco)).then((b) => ({ ...b, linha: null }));

/** `n` muda quando os campos voltam aos gravados. `lidos` são os da última leitura já passada aos campos, e `base`, os que
 *  se sabe gravados: outros quando a gravação daqui (`salvo`) ainda não foi relida. `hoje` é o dia em que se escolheu "Hoje". */
type Rascunho = { n: number; lidos: string; base: string; salvo?: boolean; valores: Valores; hoje?: string; mudaram: boolean };
const rascunhoDe = (base: string, n: number, mudaram: boolean): Rascunho => ({ n, lidos: base, base, valores: JSON.parse(base) as Valores, mudaram });

type Lido = { pedido: string; dados: string; n: number; efeito?: EfeitoNosHorarios_Serialize; erro?: string };

type Props = {
  horarios: Horarios_Serialize;
  /** Hoje (AAAA-MM-DD): as datas levam o ano quando não é o deste. */
  hoje: string;
  /** A versão e o minuto da leitura: o efeito é pedido de novo. */
  versao: string | undefined;
  /** A da Grade: gravada daqui mesmo, a versão não muda e o efeito é outro. */
  rotina: Rotina_Serialize;
  /** Grava, com o aviso do Desfazer; devolve o código da recusa. */
  aoSalvar: (pedido: PedidoDeHorarios_Deserialize, aviso: string) => Promise<string | undefined>;
  /** A gravação falhou com o cartão já fora da tela. */
  aoFalharFora: (frase: string | undefined) => void;
  aoIrParaOHoje: () => void;
  ref: RefObject<HTMLElement | null>;
};

/** O cartão "Blocos e dias": o que se muda fica aqui até Salvar, com o efeito à vista.
 *  Só desenha; o efeito e quando ele começa vêm do núcleo. */
export function CartaoBlocos({ horarios, hoje, versao, rotina, aoSalvar, aoFalharFora, aoIrParaOHoje, ref }: Props) {
  const gravados = JSON.stringify(valoresDe(horarios));
  const [rascunho, setRascunho] = useState(() => rascunhoDe(gravados, 0, false));
  const [ruins, setRuins] = useState<ReadonlySet<string>>(new Set<string>()); // horas pela metade ou inexistentes
  const [falhaNoBloco, setFalhaNoBloco] = useState<string>();
  const [lido, setLido] = useState<Lido>();
  const [recusa, setRecusa] = useState<string>();
  const [gravando, setGravando] = useState(false);
  const travado = useRef(false); // vale já no segundo Enter, antes de o botão redesenhar
  const montado = useRef(false);
  useEffect(() => {
    montado.current = true;
    return () => void (montado.current = false);
  }, []);
  // estável: os campos de hora limpam a marca quando ela muda
  const marcar = useCallback((id: string, ruim: boolean) => {
    setRuins((antes) => {
      if (antes.has(id) === ruim) return antes;
      const depois = new Set(antes);
      if (ruim) depois.add(id);
      else depois.delete(id);
      return depois;
    });
  }, []);

  // gravados por outro caminho (a IA, o Desfazer), o cartão mostra os de agora
  if (!gravando && rascunho.lidos !== gravados) {
    setRascunho(rascunhoDe(gravados, rascunho.n + 1, !rascunho.salvo));
    setRecusa(undefined);
  }
  const { n, valores } = rascunho;
  // virou o dia, o "Hoje" escolhido era outro
  const desde: ValeDesde = rascunho.hoje === hoje ? 'Hoje' : 'Amanha';
  const mudado = ruins.size > 0 || JSON.stringify(valores) !== rascunho.base;
  const pedido = mudado && ruins.size === 0 ? JSON.stringify(pedidoDe(valores, desde)) : undefined;
  const dados = JSON.stringify([versao, hoje, rotina]);
  const atual = lido && lido.pedido === pedido && lido.dados === dados && lido.n === n ? lido : undefined;
  // até a resposta nova chegar, o efeito de antes fica, esmaecido
  const visto = mudado && lido?.n === n ? lido : undefined;

  useEffect(() => {
    if (pedido === undefined || gravando || (lido?.pedido === pedido && lido.dados === dados && lido.n === n)) return;
    let vale = true;
    const responder = (resposta: Pick<Lido, 'efeito' | 'erro'>) => {
      if (!vale) return;
      setRecusa(undefined);
      setLido({ pedido, dados, n, ...resposta });
    };
    const espera = setTimeout(() => {
      commands.efeitoNosHorarios(JSON.parse(pedido) as PedidoDeHorarios_Deserialize, agoraLocal()).then(
        (efeito) => responder({ efeito }),
        (e: unknown) => {
          // "Hoje" deixou de dar: com "Amanhã" o efeito vem com o motivo
          if (String(e) !== 'hoje_nao_da') return responder({ erro: String(e) });
          if (vale) setRascunho((r) => ({ ...r, hoje: undefined }));
        },
      );
    }, 300);
    return () => {
      vale = false;
      clearTimeout(espera);
    };
  }, [pedido, dados, n, gravando, lido]);

  // o bloco pedido antes de Cancelar, que chega depois, não entra
  const mudar = useCallback(
    (f: (v: Valores) => Valores) => {
      setRecusa(undefined);
      setRascunho((r) => (r.n === n ? { ...r, valores: f(r.valores), mudaram: false } : r));
    },
    [n],
  );
  const efeito = visto?.efeito;
  const erro = visto?.erro;
  const codigo = recusa ?? (erro !== undefined && !DOS_CAMPOS.includes(erro) && erro !== 'lote_vazio' ? erro : undefined);
  // a recusa que o app conhece pede ação fora daqui; a falha do banco deixa tentar de novo
  const pode = atual?.efeito !== undefined && !gravando && (recusa === undefined || recusaDaFila(recusa, '') === '');

  async function salvar() {
    if (!pode || pedido === undefined || !atual?.efeito || travado.current) return;
    travado.current = true;
    setGravando(true);
    setRecusa(undefined);
    const falha = await aoSalvar(JSON.parse(pedido) as PedidoDeHorarios_Deserialize, avisoDosHorarios(atual.efeito.sem_materia));
    travado.current = false;
    if (!montado.current) return falha === undefined ? undefined : aoFalharFora(fraseDaFalha(falha));
    setGravando(false);
    // com "Amanhã" o efeito vem com o motivo
    if (falha === 'hoje_nao_da') return setRascunho((r) => ({ ...r, hoje: undefined }));
    if (falha !== undefined) return setRecusa(falha);
    setRascunho((r) => ({ ...r, base: JSON.stringify(r.valores), salvo: true, hoje: undefined }));
    ref.current?.focus();
  }
  function cancelar() {
    if (gravando) return;
    setRascunho((r) => ({ ...rascunhoDe(r.base, n + 1, false), lidos: r.lidos, salvo: r.salvo }));
    setRecusa(undefined);
    setFalhaNoBloco(undefined);
    ref.current?.focus();
  }

  const frases = efeito ? frasesDosHorarios(efeito, hoje, rotina.fim.nao_terminam.length > 0) : [];
  const vermelho = frases.some((f) => f.vermelha);
  const naoDa = efeito?.hoje_nao_da ?? undefined;

  return (
    <section className={`${blocoCss.bloco} ${c.cartao} foco`} aria-labelledby="titulo-blocos" ref={ref} tabIndex={-1}>
      <h2 className={blocoCss.etiqueta} id="titulo-blocos">
        <Selo Icone={SunIcon} cor="var(--selo-manha)" />
        Blocos e dias
      </h2>
      {horarios.terminou ? (
        <Text className={c.dica}>O plano terminou em {data(horarios.terminou, hoje)}.</Text>
      ) : (
        <>
          {/* gravando, o que se digitasse seria trocado pelos gravados */}
          <div className={c.blocosEDias} inert={gravando}>
            <CamposDoDia key={n} valores={valores} mudar={mudar} novoBloco={novoBloco} erros={erro !== undefined && DOS_CAMPOS.includes(erro) ? [erro] : []} marcar={marcar} avisar={setFalhaNoBloco} />
          </div>
          {falhaNoBloco && (
            <Text className={c.erro} role="alert">
              {falhaNoBloco}
            </Text>
          )}
          <div className={c.naoSalvo} role="status">
            {(rascunho.mudaram || mudado) && (
              <span>
                <WarningIcon size={18} aria-hidden />
                {rascunho.mudaram ? 'Os blocos mudaram. Confira de novo.' : 'Mudanças não salvas'}
              </span>
            )}
          </div>
          {mudado && (
            <div className={c.confirmacao}>
              {/* recusado só o "Hoje", dá para voltar a "Amanhã" */}
              {(efeito ? efeito.pergunta : desde === 'Hoje') && (
                <Radio.Group label="Vale a partir de:" value={desde} onChange={(v) => setRascunho((r) => ({ ...r, hoje: v === 'Hoje' ? hoje : undefined }))}>
                  <div className={c.desde}>
                    <Radio value="Hoje" label={`Hoje, ${diaComData(hoje, hoje)}`} disabled={naoDa !== undefined || gravando} description={naoDa && fraseDeHojeNaoDa(naoDa)} classNames={naoDa !== undefined || gravando ? undefined : opcao} />
                    <Radio value="Amanha" label={`Amanhã, ${diaComData(somarDias(hoje, 1), hoje)}`} disabled={gravando} classNames={gravando ? undefined : opcao} />
                  </div>
                </Radio.Group>
              )}
              <div className={m.efeito} role="status">
                {efeito && (
                  <Alert role="none" className={m.ontemInfo} data-tipo="info" data-excede={vermelho || undefined} data-velho={!atual || undefined} icon={vermelho ? <WarningIcon size={18} /> : <InfoIcon size={18} />}>
                    {frases.map((f, i) => (
                      <div key={i} className={m.efeitoFrase} data-vermelha={f.vermelha || undefined}>
                        {f.texto}
                      </div>
                    ))}
                  </Alert>
                )}
              </div>
              {codigo !== undefined && <Recusa codigo={codigo} falha={fraseDaFalha(codigo, recusa === undefined ? 'Não deu para calcular o efeito.' : undefined)} aoIrParaOHoje={aoIrParaOHoje} />}
              <div className={c.botoes}>
                {/* sem o blur: a frase da hora pela metade empurraria o botão antes do clique */}
                <BotaoAdesivo type="button" tipo="cancelar" Icone={XIcon} aria-disabled={gravando || undefined} data-disabled={gravando || undefined} onMouseDown={(e) => e.preventDefault()} onClick={cancelar}>
                  Cancelar
                </BotaoAdesivo>
                {/* desligado sem `disabled`, para o foco não se perder */}
                <BotaoAdesivo type="button" tipo="aceitar" Icone={CheckIcon} aria-disabled={!pode || undefined} data-disabled={!pode || undefined} onClick={() => void salvar()}>
                  Salvar
                </BotaoAdesivo>
              </div>
            </div>
          )}
        </>
      )}
    </section>
  );
}
