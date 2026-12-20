import { TextInput } from '@mantine/core';
import { useEffect, useRef, useState } from 'react';

import { lerData, lerDiaMes, lerHora, mascara, mascaraHora } from './formato-data';

type Base = {
  rotulo: string;
  /** O texto que o rascunho tem agora (só vale na primeira vez: depois o campo guarda o que a pessoa digita). */
  valor: string;
  /** Erro vindo do núcleo, embaixo do campo. */
  erro?: string;
  descricao?: string;
  /** Diz à tela se o texto do campo vale; enquanto não vale, Continuar espera. */
  marcar: (id: string, ruim: boolean) => void;
  id: string;
  placeholder?: string;
  className?: string;
  'aria-label'?: string;
};

type Lido<T> = { aoLer: (v: T | null) => void; opcional?: boolean };

type Config<T> = { mascarar: (t: string) => string; completo: (t: string) => boolean; ler: (t: string) => T | undefined; aviso: string; incompleto: string };

/** Campo de texto com máscara (D7: sem calendário, sem dependência nova). O que vale vai ao
 *  rascunho; o que ainda não vale fica só aqui, marcado, e a tela espera. */
function CampoMascarado<T>({ valor, erro, descricao, marcar, id, rotulo, placeholder, className, aoLer, opcional, config, 'aria-label': ariaLabel }: Base & Lido<T> & { config: Config<T> }) {
  const [texto, setTexto] = useState(valor);
  const atual = useRef(texto);
  atual.current = texto;
  // o rascunho mudou por fora (outra linha, outro campo): o campo segue; o que a pessoa digita e vale já é igual
  useEffect(() => {
    if (valor !== atual.current) {
      setTexto(valor);
      marcar(id, false);
    }
  }, [valor, id, marcar]);
  // campo que some (bloco tirado, passo trocado) não deixa marca de inválido para trás
  useEffect(() => () => marcar(id, false), [id, marcar]);
  const [saiu, setSaiu] = useState(false);
  const cheio = config.completo(texto);
  const lido = cheio ? config.ler(texto) : undefined;
  const local = cheio && lido === undefined ? config.aviso : saiu && texto !== '' && !cheio ? config.incompleto : undefined;

  return (
    <TextInput
      className={className}
      label={rotulo}
      aria-label={ariaLabel}
      description={descricao}
      placeholder={placeholder}
      inputMode="numeric"
      value={texto}
      error={local ?? erro}
      onBlur={() => setSaiu(true)}
      onChange={(e) => {
        const t = config.mascarar(e.currentTarget.value);
        const ok = config.completo(t) ? config.ler(t) : undefined;
        setTexto(t);
        marcar(id, t === '' ? !opcional : ok === undefined);
        if (t === '' && opcional) aoLer(null);
        else if (ok !== undefined) aoLer(ok);
      }}
    />
  );
}

const dataCompleta = (t: string) => t.length === 14;
export function CampoData(p: Base & { aoLer: (iso: string | null) => void; opcional?: boolean }) {
  return <CampoMascarado {...p} config={{ mascarar: (t) => mascara(t, 3), completo: dataCompleta, ler: lerData, aviso: 'Essa data não existe.', incompleto: 'Complete o dia, o mês e o ano.' }} />;
}

export function CampoDiaMes(p: Base & { aoLer: (v: { dia: number; mes: number } | null) => void }) {
  return <CampoMascarado {...p} opcional config={{ mascarar: (t) => mascara(t, 2), completo: (t) => t.length === 7, ler: lerDiaMes, aviso: 'Esse dia não existe. Confira o dia e o mês.', incompleto: 'Complete o dia e o mês.' }} />;
}

export function CampoHora(p: Base & { aoLer: (hora: string | null) => void }) {
  return <CampoMascarado {...p} config={{ mascarar: mascaraHora, completo: (t) => t.length === 5, ler: lerHora, aviso: 'Essa hora não existe.', incompleto: 'Escreva a hora como 06:00.' }} />;
}
