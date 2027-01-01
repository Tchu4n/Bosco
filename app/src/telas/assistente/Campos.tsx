import { TextInput } from '@mantine/core';
import { useEffect, useLayoutEffect, useRef, useState, type ReactNode } from 'react';

import { DATA, DIA_MES, editar, HORA, lerData, lerDiaMes, lerHora, parteEm, type Formato } from './formato-data';

type Base = {
  rotulo: string;
  /** O texto que o rascunho tem agora (só vale na primeira vez: depois o campo guarda o que a pessoa digita). */
  valor: string;
  /** Erro vindo do núcleo, embaixo do campo. */
  erro?: ReactNode;
  descricao?: string;
  /** Diz à tela se o texto do campo vale; enquanto não vale, Continuar espera. */
  marcar: (id: string, ruim: boolean) => void;
  id: string;
  placeholder?: string;
  className?: string;
  desligado?: boolean;
  'aria-label'?: string;
  /** Um texto curto dentro do campo, antes do que se digita ("sex,"). */
  antes?: string;
};

type Lido<T> = { aoLer: (v: T | null) => void; opcional?: boolean };

type Config<T> = { formato: Formato; ler: (t: string) => T | undefined; aviso: string; incompleto: string };

/** Campo de texto com máscara (D7: sem calendário, sem dependência nova). O que vale vai ao
 *  rascunho; o que ainda não vale fica só aqui, marcado, e a tela espera. Clicar seleciona só o dia, o mês ou o ano. */
function CampoMascarado<T>({ valor, erro, descricao, marcar, id, rotulo, placeholder, className, desligado, antes, aoLer, opcional, config, 'aria-label': ariaLabel }: Base & Lido<T> & { config: Config<T> }) {
  const { formato } = config;
  const campo = useRef<HTMLInputElement>(null);
  // objeto novo a cada edição: o cursor vai para o lugar mesmo quando o texto não muda
  const [{ texto, selecao }, setCampo] = useState<{ texto: string; selecao?: [number, number] }>({ texto: valor });
  useLayoutEffect(() => {
    if (selecao && document.activeElement === campo.current) campo.current?.setSelectionRange(...selecao);
  }, [selecao]);
  const atual = useRef(texto);
  atual.current = texto;
  // o rascunho mudou por fora (outra linha, outro campo): o campo segue; o que a pessoa digita e vale já é igual
  useEffect(() => {
    if (valor !== atual.current) {
      setCampo({ texto: valor });
      marcar(id, false);
    }
  }, [valor, id, marcar]);
  // campo que some (bloco tirado, passo trocado) não deixa marca de inválido para trás
  useEffect(() => () => marcar(id, false), [id, marcar]);
  const [saiu, setSaiu] = useState(false);
  const completo = (t: string) => t.length === formato.tamanhos.reduce((x, y) => x + y) + formato.junta.length * (formato.tamanhos.length - 1);
  const cheio = completo(texto);
  const lido = cheio ? config.ler(texto) : undefined;
  const local = cheio && lido === undefined ? config.aviso : saiu && texto !== '' && !cheio ? config.incompleto : undefined;

  return (
    <TextInput
      ref={campo}
      className={className}
      label={rotulo}
      aria-label={ariaLabel}
      description={descricao}
      leftSection={antes}
      leftSectionWidth={antes ? 44 : undefined}
      placeholder={placeholder}
      disabled={desligado}
      inputMode="numeric"
      value={texto}
      error={local ?? erro}
      onFocus={() => setSaiu(false)}
      onBlur={() => setSaiu(true)}
      onMouseDown={(e) => {
        // sem isto, o clique numa parte já selecionada só desfaz a seleção, e depois do onClick
        if (!e.shiftKey) e.currentTarget.setSelectionRange(0, 0);
      }}
      onClick={(e) => {
        const el = e.currentTarget;
        // quem arrastou para selecionar fica com o que selecionou
        if (el.selectionStart === el.selectionEnd) el.setSelectionRange(...parteEm(texto, el.selectionStart ?? 0, formato));
      }}
      onChange={(e) => {
        const { value, selectionStart } = e.currentTarget;
        const editado = editar(texto, value, selectionStart ?? value.length, formato, (e.nativeEvent as InputEvent).inputType === 'deleteContentForward');
        const t = editado.texto;
        const ok = completo(t) ? config.ler(t) : undefined;
        setCampo(editado);
        marcar(id, t === '' ? !opcional : ok === undefined);
        if (t === '' && opcional) aoLer(null);
        else if (ok !== undefined) aoLer(ok);
      }}
    />
  );
}

export function CampoData(p: Base & { aoLer: (iso: string | null) => void; opcional?: boolean }) {
  return <CampoMascarado {...p} config={{ formato: DATA, ler: lerData, aviso: 'Essa data não existe.', incompleto: 'Complete o dia, o mês e o ano.' }} />;
}

export function CampoDiaMes(p: Base & { aoLer: (v: { dia: number; mes: number } | null) => void }) {
  return <CampoMascarado {...p} opcional config={{ formato: DIA_MES, ler: lerDiaMes, aviso: 'Esse dia não existe. Confira o dia e o mês.', incompleto: 'Complete o dia e o mês.' }} />;
}

export function CampoHora(p: Base & { aoLer: (hora: string | null) => void }) {
  return <CampoMascarado {...p} config={{ formato: HORA, ler: lerHora, aviso: 'Essa hora não existe.', incompleto: 'Escreva a hora como 06:00.' }} />;
}
