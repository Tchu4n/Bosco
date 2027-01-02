import { TextInput } from '@mantine/core';
import { ArrowsClockwiseIcon, CheckIcon, PlusIcon, TrashIcon, WarningIcon, XIcon } from '@phosphor-icons/react';
import { useEffect, useRef, useState, type MouseEvent, type RefObject } from 'react';
import { flushSync } from 'react-dom';

import assistente from '../telas/assistente/Assistente.module.css';
import c from '../telas/Configuracao.module.css';
import { fraseDaFalha } from '../telas/frases-da-fila';
import { Recusa } from '../telas/modais/NaFila';
import a from './adesivo.module.css';
import blocoCss from './Bloco.module.css';
import { BotaoAdesivo } from './BotaoAdesivo';
import { BotaoRedondo } from './BotaoRedondo';
import { Selo } from './Selo';

/** Os dias que o campo diz; `null` quando não é um inteiro de 1 a 365 (o núcleo confere de novo). */
function dias(texto: string): number | null {
  const n = /^\d+$/.test(texto.trim()) ? Number(texto) : 0;
  return n >= 1 && n <= 365 ? n : null;
}

/** `lidos` são os da última leitura já passada aos campos, e `base`, os que se sabe gravados: outros quando a
 *  gravação daqui (`salvo`) ainda não foi relida. */
type Rascunho = { lidos: string; base: string; salvo?: boolean; textos: string[]; mudaram: boolean };
const rascunhoDe = (base: string, mudaram: boolean): Rascunho => ({ lidos: base, base, textos: (JSON.parse(base) as number[]).map(String), mudaram });

type Props = {
  /** Os intervalos que valem, em dias. */
  intervalos: number[];
  /** Grava, com o aviso do Desfazer; devolve o código da recusa. */
  aoSalvar: (dias: number[]) => Promise<string | undefined>;
  /** A gravação falhou com o cartão já fora da tela. */
  aoFalharFora: (frase: string | undefined) => void;
  ref: RefObject<HTMLElement | null>;
};

/** O cartão "Intervalos das revisões": o que se muda fica aqui até Salvar, como em "Blocos e dias". */
export function CartaoRevisao({ intervalos, aoSalvar, aoFalharFora, ref }: Props) {
  const gravados = JSON.stringify(intervalos);
  const [rascunho, setRascunho] = useState(() => rascunhoDe(gravados, false));
  const [recusa, setRecusa] = useState<string>();
  const [gravando, setGravando] = useState(false);
  const [novo, setNovo] = useState<number>(); // o recém-criado não acusa o vazio antes de a pessoa passar por ele
  const travado = useRef(false); // vale já no segundo Enter, antes de o botão redesenhar
  const lista = useRef<HTMLDivElement>(null);
  const mais = useRef<HTMLButtonElement>(null);
  const montado = useRef(false);
  useEffect(() => {
    montado.current = true;
    return () => void (montado.current = false);
  }, []);

  // gravados por outro caminho (a IA, o Desfazer), o cartão mostra os de agora
  if (!gravando && rascunho.lidos !== gravados) {
    setRascunho(rascunhoDe(gravados, !rascunho.salvo));
    setRecusa(undefined);
    setNovo(undefined);
  }
  const { textos } = rascunho;
  const numeros = textos.map(dias);
  const erros = numeros.map((n, i) => {
    if (n === null) return i === novo && textos[i] === '' ? undefined : 'De 1 a 365 dias.';
    const antes = numeros[i - 1];
    return antes != null && n <= antes ? 'Cada revisão vem depois da anterior.' : undefined;
  });
  const mudado = JSON.stringify(numeros) !== rascunho.base;
  const pode = !gravando && !numeros.includes(null) && erros.every((e) => e === undefined);

  function mudar(novos: string[]) {
    setRecusa(undefined);
    setNovo(undefined);
    setRascunho((r) => ({ ...r, textos: novos, mudaram: false }));
  }
  // sem o blur no "+" e na lixeira: a frase do campo vazio empurraria o botão antes de o clique terminar
  const semBlur = (e: MouseEvent) => e.preventDefault();
  const focar = (i: number) => lista.current?.querySelectorAll('input')[i]?.focus();
  function acrescentar() {
    flushSync(() => {
      mudar([...textos, '']);
      setNovo(textos.length);
    });
    focar(textos.length);
  }
  function tirar(i: number) {
    flushSync(() => mudar(textos.filter((_, j) => j !== i)));
    // o que tomou o lugar, o de antes ou, sem nenhum, o "+"
    if (textos.length > 1) focar(Math.min(i, textos.length - 2));
    else mais.current?.focus();
  }

  async function salvar() {
    if (!pode || travado.current) return;
    travado.current = true;
    setGravando(true);
    setRecusa(undefined);
    const falha = await aoSalvar(numeros as number[]);
    travado.current = false;
    if (!montado.current) return falha === undefined ? undefined : aoFalharFora(fraseDaFalha(falha));
    setGravando(false);
    if (falha !== undefined) return setRecusa(falha);
    setRascunho((r) => ({ ...r, base: JSON.stringify(numeros), salvo: true }));
    ref.current?.focus();
  }
  function cancelar() {
    if (gravando) return;
    setRascunho((r) => ({ ...rascunhoDe(r.base, false), lidos: r.lidos, salvo: r.salvo }));
    setRecusa(undefined);
    setNovo(undefined);
    ref.current?.focus();
  }

  return (
    <section className={`${blocoCss.bloco} ${c.cartao} foco`} aria-labelledby="titulo-intervalos" ref={ref} tabIndex={-1}>
      <h2 className={blocoCss.etiqueta} id="titulo-intervalos">
        <Selo Icone={ArrowsClockwiseIcon} cor="var(--ligado)" />
        Intervalos das revisões
      </h2>
      {/* gravando, o que se digitasse seria trocado pelos gravados */}
      <div className={`${c.blocosEDias} ${c.intervalos}`} ref={lista} inert={gravando}>
        {textos.map((texto, i) => (
          <div key={i} className={c.intervalo}>
            <TextInput
              label={`Rev ${i + 1}`}
              aria-label={`Rev ${i + 1}, em dias`}
              inputMode="numeric"
              value={texto}
              error={erros[i]}
              rightSection={<span className={c.unidade}>{texto.trim() === '1' ? 'dia' : 'dias'}</span>}
              rightSectionWidth={48}
              onChange={(e) => mudar(textos.map((t, j) => (j === i ? e.currentTarget.value : t)))}
              onBlur={() => setNovo(undefined)}
            />
            <button type="button" className={`${assistente.lixeira} ${a.adesivo} foco`} aria-label={`Tirar Rev ${i + 1}`} onMouseDown={semBlur} onClick={() => tirar(i)}>
              <TrashIcon size={18} />
            </button>
          </div>
        ))}
        {textos.length < 6 && (
          <div className={c.maisUm} onMouseDown={semBlur}>
            <BotaoRedondo ref={mais} rotulo="Acrescentar revisão" Icone={PlusIcon} aoClicar={acrescentar} />
          </div>
        )}
      </div>
      <div className={c.naoSalvo} role="status">
        {(rascunho.mudaram || mudado) && (
          <span>
            <WarningIcon size={18} aria-hidden />
            {rascunho.mudaram ? 'Os intervalos mudaram. Confira de novo.' : 'Mudanças não salvas'}
          </span>
        )}
      </div>
      {mudado && (
        <div className={c.confirmacao}>
          {recusa !== undefined && <Recusa codigo={recusa} falha={fraseDaFalha(recusa)} />}
          <div className={c.botoes}>
            <BotaoAdesivo type="button" tipo="cancelar" Icone={XIcon} aria-disabled={gravando || undefined} data-disabled={gravando || undefined} onMouseDown={semBlur} onClick={cancelar}>
              Cancelar
            </BotaoAdesivo>
            {/* desligado sem `disabled`, para o foco não se perder */}
            <BotaoAdesivo type="button" tipo="aceitar" Icone={CheckIcon} aria-disabled={!pode || undefined} data-disabled={!pode || undefined} onClick={() => void salvar()}>
              Salvar
            </BotaoAdesivo>
          </div>
        </div>
      )}
    </section>
  );
}
