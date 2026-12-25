// Reordenar a fila de uma matéria: onde o assunto cai, o arrasto nativo da lista e o aviso com Desfazer.
import { useCallback, useEffect, useMemo, useRef, useState, type DragEvent } from 'react';

import { TIPO_DO_ASSUNTO } from '../arrasto';
import type { AssuntoId, Lugar } from '../bindings';
import type { EstadoDaConfiguracao, LojaDaConfiguracao } from '../telas/configuracao-do-banco';
import { filaReordenada } from '../telas/frases-da-fila';
import type { DadosAviso } from './Aviso';

/** O lugar de quem entra na frente do aberto de número `posicao` (o total deles = depois do último);
 *  `undefined` quando o assunto já está ali. */
export function lugarEm(abertos: AssuntoId[], assunto: AssuntoId, posicao: number): Lugar | undefined {
  const atual = abertos.indexOf(assunto);
  if (posicao === atual || posicao === atual + 1) return undefined;
  return posicao === 0 ? 'Comeco' : { DepoisDe: abertos[posicao - 1] };
}

/** Onde o assunto cairia com o mouse na altura `y`: só entre os abertos (`data-aberto`) que estão na tela. */
function alvoEm(ol: HTMLElement, y: number, assunto: AssuntoId) {
  const linhas = [...ol.querySelectorAll<HTMLElement>('[data-aberto]')];
  const i = linhas.findIndex((li) => {
    const { top, height } = li.getBoundingClientRect();
    return y < top + height / 2;
  });
  const posicao = i < 0 ? linhas.length : i;
  const lugar = lugarEm(
    linhas.map((li) => Number(li.dataset.assunto)),
    assunto,
    posicao,
  );
  return lugar && { lugar, linha: linhas[i < 0 ? linhas.length - 1 : i], lado: i < 0 ? 'depois' : 'antes' };
}

/** A linha que mostra onde vai cair, direto no DOM: um estado redesenharia a fila (até 155 linhas) a cada movimento. */
function marcar(ol: HTMLElement, alvo?: ReturnType<typeof alvoEm>) {
  const antes = ol.querySelector<HTMLElement>('[data-cair]');
  if (antes !== alvo?.linha) antes?.removeAttribute('data-cair');
  if (alvo?.linha) alvo.linha.dataset.cair = alvo.lado;
}

const BORDA = 40; // px da borda da lista em que ela rola
const PASSO = 10; // px a cada 16 ms

/** O arrastar nativo na lista: só vale o assunto que saiu de uma alça dela; o resto o documento recusa (`recusarArrastos`). */
export function usarArrastoDaFila(aoMover: (assunto: AssuntoId, lugar: Lugar) => void, aoPegar: () => void) {
  const arrastado = useRef<AssuntoId>(undefined);
  const y = useRef(0);
  const rolando = useRef<ReturnType<typeof setInterval>>(undefined);

  /** O assunto arrastado, enquanto ele tem alça: a releitura pode tirá-la no meio do arrasto. */
  const daqui = (ol: HTMLElement) => (ol.querySelector(`[data-assunto="${arrastado.current}"] [draggable]`) ? arrastado.current : undefined);
  const parar = () => {
    clearInterval(rolando.current);
    rolando.current = undefined;
  };
  const limpar = (ol: HTMLElement) => {
    parar();
    marcar(ol);
  };
  // por relógio, e não pelo `dragover`: na WebKitGTK ele só vem quando o mouse se mexe. Para sozinho
  // fora da borda, no fim da lista ou se a lista saiu da tela.
  const rolar = (ol: HTMLElement) => {
    const assunto = daqui(ol);
    if (assunto === undefined) return limpar(ol);
    const { top, bottom } = ol.getBoundingClientRect();
    const sentido = y.current < top + BORDA ? -1 : y.current > bottom - BORDA ? 1 : 0;
    const antes = ol.scrollTop;
    ol.scrollTop += sentido * PASSO;
    if (ol.scrollTop === antes) parar();
    else marcar(ol, alvoEm(ol, y.current, assunto));
  };

  const sobre = (e: DragEvent<HTMLOListElement>) => {
    const ol = e.currentTarget;
    const assunto = daqui(ol);
    if (assunto === undefined || !e.dataTransfer.types.includes(TIPO_DO_ASSUNTO)) return;
    e.preventDefault();
    e.dataTransfer.dropEffect = 'move';
    y.current = e.clientY;
    marcar(ol, alvoEm(ol, y.current, assunto));
    rolando.current ??= setInterval(() => rolar(ol), 16);
  };

  return {
    onDragStart(e: DragEvent<HTMLOListElement>) {
      const linha = e.target instanceof HTMLElement && e.target.draggable ? e.target.closest<HTMLElement>('[data-assunto]') : null;
      if (!linha) return;
      aoPegar();
      const ol = e.currentTarget;
      // na própria alça: se a releitura a tirar da lista, o `dragend` não chega ao `<ol>`
      e.target.addEventListener(
        'dragend',
        () => {
          arrastado.current = undefined;
          limpar(ol);
        },
        { once: true },
      );
      arrastado.current = Number(linha.dataset.assunto);
      e.dataTransfer.setData(TIPO_DO_ASSUNTO, String(arrastado.current));
      e.dataTransfer.effectAllowed = 'move';
      e.dataTransfer.setDragImage(linha, 20, linha.offsetHeight / 2);
    },
    // ao passar para outra linha só vem o `dragenter`: com o mouse parado ali, o `dragover` não viria
    onDragEnter: sobre,
    onDragOver: sobre,
    onDragLeave(e: DragEvent<HTMLOListElement>) {
      // passar de uma linha para outra também é `dragleave`, e a WebKit não diz para onde (`relatedTarget`)
      const { left, right, top, bottom } = e.currentTarget.getBoundingClientRect();
      if (e.clientX <= left || e.clientX >= right || e.clientY <= top || e.clientY >= bottom) limpar(e.currentTarget);
    },
    onDrop(e: DragEvent<HTMLOListElement>) {
      const ol = e.currentTarget;
      limpar(ol);
      // o valor pode vir de outro programa: só o assunto que saiu daqui
      const assunto = daqui(ol);
      if (assunto === undefined || e.dataTransfer.getData(TIPO_DO_ASSUNTO) !== String(assunto)) return;
      e.preventDefault();
      const alvo = alvoEm(ol, e.clientY, assunto);
      if (alvo) aoMover(assunto, alvo.lugar);
    },
  };
}

type AvisoDaFila = { texto: string; lote: number; versao?: string; desfeito?: boolean };
const ultimoLote = (lido: EstadoDaConfiguracao) => lido.historico?.linhas[0];

/** Move um assunto e mostra "Fila de Química reordenada", com o Desfazer daquele lote e de nenhum outro.
 *  `avisar` dá o mesmo aviso a outra gravação da tela. */
export function usarReordenar(loja: LojaDaConfiguracao, lido: EstadoDaConfiguracao) {
  const [aviso, setAviso] = useState<AvisoDaFila>();
  const { versao, historico } = lido;
  // outra gravação (a IA, uma janela, o Ctrl+Z) tomou a vez: o aviso perde o sentido. O já desfeito fica
  // até o prazo, apagado: o segundo clique de um clique duplo não cai no que está embaixo dele.
  useEffect(() => {
    setAviso((a) => (a && !a.desfeito && (a.versao !== versao || a.lote !== historico?.linhas[0]?.lote) ? undefined : a));
  }, [versao, historico]);

  /** `gravar` devolve o código da recusa; sem ele e com um lote novo, o aviso mostra `texto`. */
  const avisar = useCallback(
    async (texto: string, gravar: () => Promise<string | undefined>) => {
      const antes = ultimoLote(loja.estado())?.lote;
      const recusa = await gravar();
      const depois = loja.estado();
      const linha = ultimoLote(depois);
      if (recusa !== undefined) return recusa; // nada gravado
      // a IA gravou no meio, ou o Histórico não foi relido: não há o que o botão desfaça com certeza
      const nosso = linha?.autor === 'Pessoa' && linha.lote !== antes;
      setAviso(nosso ? { texto, lote: linha.lote, versao: depois.versao } : undefined);
    },
    [loja],
  );
  const mover = useCallback(
    async (assunto: AssuntoId, lugar: Lugar) => {
      const { config } = loja.estado();
      const nome = config?.materias.find((m) => m.id === config.materia)?.nome ?? '';
      // o motivo da recusa fica no `erro` da loja
      await avisar(filaReordenada(nome), async () => ((await loja.mudar({ Mover: { assunto, lugar } })) ? undefined : ''));
    },
    [loja, avisar],
  );
  // estável entre renders: um objeto novo reiniciaria o prazo do aviso
  const dados = useMemo<DadosAviso | undefined>(
    () =>
      aviso && {
        texto: aviso.texto,
        desfeito: aviso.desfeito,
        aoDesfazer: () => {
          setAviso({ ...aviso, desfeito: true });
          void loja.desfazerLote(aviso.lote).then(() => {
            if (ultimoLote(loja.estado())?.lote === aviso.lote) setAviso(aviso); // não desfez: dá para tentar de novo
          });
        },
      },
    [aviso, loja],
  );
  const fecharAviso = useCallback(() => setAviso(undefined), []);
  return { mover, avisar, aviso: dados, fecharAviso };
}
