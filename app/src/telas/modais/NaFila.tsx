// O que o Novo assunto e a lista colada têm em comum (Plano 5): a janela, a fila da matéria, o
// efeito pedido ao núcleo, a gravação e a recusa. Regra nenhuma: tudo vem dos comandos.
import { Alert, ScrollArea } from '@mantine/core';
import { InfoIcon, WarningIcon } from '@phosphor-icons/react';
import { useEffect, useState } from 'react';

import { commands, type Configuracao_Serialize, type EfeitoNaFila_Serialize, type MateriaId, type MudancaNaFila_Deserialize, type MudancaNaRotina_Deserialize, type MudancaNoPlano, type PedidoDeHorarios_Deserialize } from '../../bindings';
import { BotaoAdesivo } from '../../componentes/BotaoAdesivo';
import { frasesDaFila, recusaDaFila } from '../frases-do-efeito';
import { agoraLocal, dataLocal } from '../hoje-do-banco';
import c from './Modais.module.css';

/** O jeito das janelas do design (como "Aplicar a troca"); só na fila: o Hoje e o assistente não mudam. */
const janelaDaFila = {
  overlayProps: { color: 'var(--sobreposicao)', backgroundOpacity: 1 },
  scrollAreaComponent: ScrollArea.Autosize,
  classNames: { title: c.ontemTituloCaixa, content: c.ontemJanela, header: c.ontemTopo, body: c.ontemCorpoJanela, close: c.ontemFechar },
};

/** Como o `maxLength`, contando letras como o núcleo (um emoji é uma): o que não coube sai do fim do que entrou. */
export function ateOLimite(campo: HTMLInputElement, limite: number): string {
  const { value, selectionEnd } = campo;
  const sobra = [...value].length - limite;
  if (sobra <= 0) return value;
  const fim = selectionEnd ?? value.length;
  const antes = [...value.slice(0, fim)].slice(0, -sobra).join('');
  campo.value = antes + value.slice(fim);
  campo.setSelectionRange(antes.length, antes.length);
  return campo.value;
}

/** Gravando, a janela não fecha: a recusa ainda pode chegar, e o que foi digitado fica. */
export const propsDaJanela = (naFila: boolean, gravando: boolean, aoFechar: () => void) => ({
  ...(naFila ? janelaDaFila : {}),
  centered: true,
  closeButtonProps: { 'aria-label': 'Fechar', disabled: gravando },
  onClose: () => {
    // o Esc chega a todas as janelas abertas: com o "Ficou de ontem" por cima, é só dele
    if (!gravando && !document.querySelector('[data-janela-por-cima]')) aoFechar();
  },
});

/** Ligado desde a gravação até a janela ser reaberta: enquanto ela sai, os botões não voltam, e o
 *  segundo clique de um duplo não grava de novo. Só a recusa desliga. */
export function usarGravando(aberto: boolean) {
  const [gravando, setGravando] = useState(false);
  useEffect(() => {
    if (aberto) setGravando(false);
  }, [aberto]);
  return [gravando, setGravando] as const;
}

/** A fila de `materia` como a Configuração a vê; sem `fila` nem `erro`, ainda está lendo. Quando a
 *  `leitura` da tela muda (a IA gravou, o minuto virou), é lida de novo. */
export function usarFila(materia: MateriaId, ligada: boolean, leitura?: string): { fila?: Configuracao_Serialize; erro?: string } {
  const [lida, setLida] = useState<{ materia: MateriaId; fila?: Configuracao_Serialize }>();
  useEffect(() => {
    if (!ligada) return;
    let atual = true;
    const guardar = (r?: Configuracao_Serialize | null) => atual && setLida({ materia, fila: r?.materia === materia ? r : undefined });
    commands.configuracao(materia, agoraLocal()).then(guardar, () => guardar());
    return () => void (atual = false);
  }, [materia, ligada, leitura]);
  if (lida?.materia !== materia) return {};
  return lida.fila ? { fila: lida.fila } : { erro: 'Não deu para ler a fila. Tente de novo.' };
}

type Resposta = { chave: string; efeitos?: EfeitoNaFila_Serialize[]; erro?: string };

/** `atual` é a resposta desta mudança; `visto`, a última que chegou, só para a janela não pular enquanto
 *  a nova não vem. */
export type Efeito = { atual?: Resposta; visto?: Resposta; calculando: boolean };

/** O efeito de `mudanca`, pedido 200 ms depois da última alteração; resposta de outro pedido não vale. Com
 *  outra `leitura` ele é pedido de novo, e o de antes fica até a resposta chegar. */
export function usarEfeito(mudanca: MudancaNaFila_Deserialize | null, leitura?: string): Efeito {
  const chave = mudanca && JSON.stringify(mudanca);
  const [lido, setLido] = useState<Resposta>();
  useEffect(() => {
    if (!chave) return;
    let atual = true;
    const espera = setTimeout(() => {
      commands.efeitoNaFila(JSON.parse(chave) as MudancaNaFila_Deserialize, agoraLocal()).then(
        (efeitos) => atual && setLido({ chave, efeitos }),
        (e: unknown) => atual && setLido({ chave, erro: String(e) }),
      );
    }, 200);
    return () => {
      atual = false;
      clearTimeout(espera);
    };
  }, [chave, leitura]);
  const atual = lido?.chave === chave ? lido : undefined;
  return { atual, visto: chave ? lido : undefined, calculando: chave !== null && !atual };
}

/** Grava e relê; "nada a fazer" não é erro. Devolve o código da recusa. */
async function gravar(comando: () => Promise<unknown>, aoGravado?: () => void | Promise<void>): Promise<string | undefined> {
  try {
    await comando();
  } catch (e) {
    if (e !== 'lote_vazio') return String(e);
  }
  try {
    await aoGravado?.();
  } catch {
    // já está gravado: a falha ao reler não segura a janela nem vira recusa
  }
}

export const gravarNaFila = (mudanca: MudancaNaFila_Deserialize, aoGravado?: () => void | Promise<void>) => gravar(() => commands.mudarFila(mudanca, agoraLocal()), aoGravado);

/** O nome e as datas do plano. */
export const gravarNoPlano = (mudanca: MudancaNoPlano, aoGravado?: () => void | Promise<void>) => gravar(() => commands.mudarPlano(mudanca, agoraLocal()), aoGravado);

/** O perfil e as matérias (e, na grade, as células). `ouvir` vê a resposta do núcleo: o id da matéria
 *  criada, ou o `lote_vazio` que aqui não é recusa. */
export const gravarNaRotina = (mudanca: MudancaNaRotina_Deserialize, aoGravado?: () => void | Promise<void>, ouvir: (resposta: Promise<MateriaId | null>) => Promise<unknown> = (r) => r) =>
  gravar(() => ouvir(commands.mudarRotina(mudanca, agoraLocal())), aoGravado);

/** O cartão Blocos e dias. */
export const gravarNosHorarios = (pedido: PedidoDeHorarios_Deserialize, aoGravado?: () => void | Promise<void>) => gravar(() => commands.mudarHorarios(pedido, agoraLocal()), aoGravado);

/** O cartão Intervalos das revisões. */
export const gravarIntervalos = (dias: number[], aoGravado?: () => void | Promise<void>) => gravar(() => commands.definirIntervalos(dias), aoGravado);

export function Recusa({ codigo, falha, aoIrParaOHoje }: { codigo: string; falha?: string; aoIrParaOHoje?: () => void }) {
  return (
    <>
      <div className={c.erro} role="alert">
        {recusaDaFila(codigo, falha)}
      </div>
      {codigo === 'ontem_sem_resposta' && aoIrParaOHoje && (
        <div>
          <BotaoAdesivo type="button" onClick={aoIrParaOHoje}>
            Ir para o Hoje
          </BotaoAdesivo>
        </div>
      )}
    </>
  );
}

type PropsDoAviso = {
  efeito: Efeito;
  /** Quantas frases cabem sem a janela crescer. */
  reserva?: number;
  nota?: string;
  /** A gravação já mostra a recusa dela: a do efeito não se repete. */
  semRecusa?: boolean;
  aoIrParaOHoje?: () => void;
};

/** O aviso azul (vermelho quando passa do evento). Sem o que dizer, fica invisível mas ocupa o lugar;
 *  calculando, o efeito anterior fica esmaecido. */
export function AvisoDoEfeito({ efeito: { atual, visto, calculando }, reserva = 1, nota, semRecusa, aoIrParaOHoje }: PropsDoAviso) {
  const frases = visto?.efeitos ? frasesDaFila(visto.efeitos, dataLocal()) : [];
  const vermelho = frases.some((f) => f.vermelha);
  const vazio = frases.length === 0;
  return (
    <>
      <div className={c.efeito} role="status" aria-busy={calculando}>
        <Alert role="none" className={c.ontemInfo} data-tipo="info" data-excede={vermelho || undefined} data-velho={(!atual && !vazio) || undefined} data-vazio={vazio || undefined} icon={vermelho ? <WarningIcon size={18} /> : <InfoIcon size={18} />}>
          {frases.map((f) => (
            <div key={f.texto} className={c.efeitoFrase} data-vermelha={f.vermelha || undefined}>
              {f.texto}
            </div>
          ))}
          {Array.from({ length: Math.max(reserva - frases.length, 0) }, (_, i) => (
            <div key={i} className={c.efeitoFrase}>
              {'\u00a0'}
            </div>
          ))}
          {nota && <div>{vazio ? '\u00a0' : nota}</div>}
        </Alert>
      </div>
      {!semRecusa && visto?.erro && visto.erro !== 'lote_vazio' && <Recusa codigo={visto.erro} falha="Não deu para calcular o efeito." aoIrParaOHoje={aoIrParaOHoje} />}
    </>
  );
}
