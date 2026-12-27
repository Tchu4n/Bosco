import { ActionIcon, Checkbox, Popover } from '@mantine/core';
import { CheckIcon, QuestionIcon } from '@phosphor-icons/react';
import { useRef, useState } from 'react';

import a from '../componentes/adesivo.module.css';
import caixaDeMarcar from '../telas/assistente/Assistente.module.css';
import c from './dicas.module.css';
import { marcado, Trilha, usarPilha, usarSublinhado } from './Palavra';
import { PAINEIS, type IdDoPainel } from './textos';

const TITULO = 'O que dá para fazer aqui';

/** O "?" da tela. O painel já abre preso e só abre com clique, Enter ou Espaço: nunca pelo mouse parado. */
export function AjudaDaTela({ painel }: { painel: IdDoPainel }) {
  const { itens, comMenu } = PAINEIS[painel];
  const [aberto, setAberto] = useState(false);
  const [sublinhado, sublinhar] = usarSublinhado();
  const alvo = useRef<HTMLButtonElement>(null);

  const focarOBotao = () => alvo.current?.focus({ preventScroll: true });
  const fechar = (devolverOFoco = focarOBotao) => {
    devolverOFoco();
    setAberto(false);
  };
  usarPilha(aberto, { presa: true, fechar });

  return (
    <Popover
      opened={aberto}
      // o clique fora; se ele levou o foco a um campo, o foco fica lá
      onChange={(o) => !o && fechar(() => void window.setTimeout(() => document.activeElement === document.body && focarOBotao()))}
      position="bottom-start"
      offset={6}
      width={340}
      withArrow={false}
      closeOnEscape={false}
      trapFocus
      classNames={{ dropdown: c.caixa }}
    >
      <Popover.Target>
        <ActionIcon
          ref={alvo}
          className={`${a.adesivo} ${c.interrogacao}`}
          aria-label={TITULO}
          radius="xl"
          vars={() => ({ root: { '--ai-size': '28px', '--ai-bg': 'var(--fundo-superficie)', '--ai-hover': 'var(--fundo-superficie)', '--ai-color': 'var(--contorno)', '--ai-hover-color': 'var(--contorno)', '--ai-bd': '0 solid transparent' } })}
          onClick={() => (aberto ? fechar() : setAberto(true))}
        >
          <QuestionIcon size={18} />
        </ActionIcon>
      </Popover.Target>
      <Popover.Dropdown data-presa>
        <Trilha value={['painel']}>
          {/* o foco vai para o texto, e não para a primeira palavra: o leitor de tela lê o título */}
          <div className={c.texto} tabIndex={-1} data-autofocus>
            <h2 className={c.titulo}>{TITULO}</h2>
            <ul className={c.itens}>
              {itens.map(([titulo, texto]) => (
                <li key={titulo}>
                  <strong>{marcado(titulo)}</strong> {marcado(texto)}
                </li>
              ))}
            </ul>
            {comMenu && <p className={c.desfazer}>Errou? Desfazer fica embaixo, no menu.</p>}
            <Checkbox
              label="Sublinhar as palavras com explicação"
              size="24px"
              checked={sublinhado}
              color="var(--ligado)"
              iconColor="var(--contorno)"
              icon={({ className }) => <CheckIcon className={className} weight="light" />}
              classNames={{ body: c.marcacao, inner: `${caixaDeMarcar.caixaInteira} ${a.adesivo} ${a.vazado}`, input: caixaDeMarcar.caixa, label: c.rotulo }}
              onChange={(e) => sublinhar(e.currentTarget.checked)}
            />
          </div>
        </Trilha>
      </Popover.Dropdown>
    </Popover>
  );
}
