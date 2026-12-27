import { Menu, Text } from '@mantine/core';
import { CaretDownIcon, CheckIcon, DotsSixVerticalIcon, PlusIcon, TrayArrowDownIcon } from '@phosphor-icons/react';
import { useLayoutEffect, useRef, useState, type Ref } from 'react';

import type { AssuntoId, Configuracao_Serialize, LinhaDaFila, Lugar, MateriaId } from '../bindings';
import c from '../telas/Configuracao.module.css';
import { situacaoNaFila } from '../telas/frases-da-fila';
import { tiposDeAssunto } from '../telas/modais/formulario';
import a from './adesivo.module.css';
import blocoCss from './Bloco.module.css';
import { BotaoAdesivo } from './BotaoAdesivo';
import f from './FilaDaMateria.module.css';
import { iconeDaMateria } from './materia';
import { MenuDoAssunto } from './MenuDoAssunto';
import { usarArrastoDaFila } from './reordenar';
import { Selo } from './Selo';

type Props = {
  config: Configuracao_Serialize;
  hoje: string;
  tipoComo?: string;
  aoEscolherMateria: (id: MateriaId) => void;
  aoImportar: () => void;
  aoNovoAssunto: () => void;
  aoEditar?: (linha: LinhaDaFila) => void;
  /** Grava a posição nova; a promessa termina com a fila já relida, também na recusa. */
  aoMover?: (assunto: AssuntoId, lugar: Lugar) => Promise<void>;
  /** O cartão, que recebe o foco pela seção "Cursos e filas". */
  ref?: Ref<HTMLElement>;
};

/** A linha amarela: a tarefa atual do Hoje ou, sem ela, o próximo da fila. */
const destaque = (l: LinhaDaFila) => typeof l.situacao === 'object' && ('Atual' in l.situacao || 'Proximo' in l.situacao);
const aberto = (l: LinhaDaFila) => typeof l.situacao !== 'object' || !('Concluido' in l.situacao);

/** O cartão "Cursos e filas": a fila inteira de uma matéria, com a troca de matéria no título. */
export function FilaDaMateria({ config, hoje, tipoComo, aoEscolherMateria, aoImportar, aoNovoAssunto, aoEditar, aoMover, ref }: Props) {
  const materia = config.materias.find((m) => m.id === config.materia);
  const nome = materia?.nome ?? '';
  const lista = useRef<HTMLOListElement>(null);
  const titulo = useRef<HTMLHeadingElement>(null);
  const focarCartao = () => titulo.current?.closest('section')?.focus();
  // a fila que acabou de aparecer mostra a linha amarela; só a lista rola, sem animar, e a releitura não a move
  useLayoutEffect(() => {
    const ol = lista.current;
    const linha = ol?.querySelector<HTMLElement>('[data-destaque]');
    if (ol && linha) ol.scrollTop = linha.offsetTop - (ol.clientHeight - linha.offsetHeight) / 2;
  }, [config.materia]);

  const abertos = config.linhas.filter(aberto).map((l) => l.assunto);
  const mover = (assunto: AssuntoId, lugar: Lugar) =>
    void aoMover?.(assunto, lugar).then(() => {
      lista.current?.querySelector(`[data-assunto="${assunto}"]`)?.scrollIntoView({ block: 'nearest' });
      // o React devolve o foco à alça que mudou de lugar; sem ela, ele se perderia
      if (document.activeElement === document.body) focarCartao();
    });
  // o menu da alça, montado desde o começo: se nascesse aberto, o Mantine não devolveria o foco no Esc
  const [menu, setMenu] = useState<{ assunto?: AssuntoId; nome: string; alca: HTMLElement | null; aberto: boolean }>({ nome: '', alca: null, aberto: false });
  const fecharMenu = () => setMenu((m) => ({ ...m, aberto: false }));
  const arrasto = usarArrastoDaFila(mover, fecharMenu);
  // a releitura tirou a alça do menu aberto (o assunto ganhou parte feita ou sumiu)
  const semAlca = menu.aberto && !config.linhas.some((l) => l.assunto === menu.assunto && l.solto);
  useLayoutEffect(() => {
    if (!semAlca) return;
    fecharMenu();
    focarCartao();
  }, [semAlca]);

  const botoes = (
    <div className={c.botoes}>
      <BotaoAdesivo type="button" Icone={TrayArrowDownIcon} tamanhoSelo={22} onClick={aoImportar}>
        Importar cronograma
      </BotaoAdesivo>
      <BotaoAdesivo type="button" tipo="aceitar" Icone={PlusIcon} tamanhoSelo={22} onClick={aoNovoAssunto}>
        Assunto
      </BotaoAdesivo>
    </div>
  );

  return (
    <section className={`${blocoCss.bloco} ${c.cartao} foco`} aria-labelledby="titulo-fila" ref={ref} tabIndex={-1}>
      <h2 className={`${blocoCss.etiqueta} ${a.adesivo} ${a.rente}`} id="titulo-fila" ref={titulo}>
        <Menu position="bottom-start" middlewares={{ flip: true, shift: true, size: true }} classNames={{ dropdown: `${c.menu} ${f.materias}`, item: c.menuItem }}>
          <Menu.Target>
            <button type="button" className={`${c.titulo} foco`} title={nome}>
              <Selo Icone={iconeDaMateria(materia?.icone ?? '')} cor="var(--selo-pendencia)" />
              Cursos e filas · {nome}
              <CaretDownIcon size={16} />
            </button>
          </Menu.Target>
          <Menu.Dropdown>
            {config.materias.map((m) => {
              const Icone = iconeDaMateria(m.icone);
              return (
                <Menu.Item
                  key={m.id}
                  leftSection={<Icone size={18} />}
                  rightSection={m.id === config.materia ? <CheckIcon size={16} aria-label="escolhida" /> : undefined}
                  onClick={() => aoEscolherMateria(m.id)}
                >
                  {m.nome}
                </Menu.Item>
              );
            })}
          </Menu.Dropdown>
        </Menu>
      </h2>
      {config.linhas.length === 0 ? (
        <>
          <Text className={c.dica}>{nome} ainda não tem assuntos.</Text>
          {botoes}
        </>
      ) : (
        <>
          <Text className={c.dica}>A ordem da fila é a ordem em que os assuntos entram nos blocos de {nome}. Arraste para reordenar.</Text>
          {botoes}
          <ol
            key={config.materia} // a rolagem é de cada matéria
            className={`${c.lista} ${f.lista}`}
            ref={lista}
            {...arrasto}
            // Enter segurado, na alça ou no menu dela, abriria e escolheria de novo a cada repetição
            onKeyDownCapture={(e) => e.repeat && e.key === 'Enter' && e.preventDefault()}
          >
            {config.linhas.map((l, i) => (
              <li key={l.assunto} className={`${c.linha} ${f.linha} ${a.adesivo} ${a.liso}`} data-assunto={l.assunto} data-aberto={aberto(l) || undefined} data-destaque={destaque(l) || undefined}>
                {l.solto ? (
                  <button
                    type="button"
                    className={`${c.alca} ${f.alca} foco`}
                    draggable
                    aria-label={`Mover ${l.nome}`}
                    aria-haspopup="menu"
                    aria-expanded={menu.aberto && menu.assunto === l.assunto}
                    onClick={(e) => setMenu({ assunto: l.assunto, nome: l.nome, alca: e.currentTarget, aberto: !(menu.aberto && menu.assunto === l.assunto) })}
                  >
                    <DotsSixVerticalIcon size={18} />
                  </button>
                ) : (
                  <span className={c.alca} />
                )}
                <button type="button" className={`${c.abrir} foco`} onClick={() => aoEditar?.(l)}>
                  <span className={c.numero}>{String(i + 1).padStart(2, '0')}</span>
                  <span className={c.nome} title={l.nome}>
                    {l.nome}
                  </span>
                  <span className={c.resto}>{tipoComo ?? tiposDeAssunto.find((t) => t.valor === l.tipo)?.rotulo}</span>
                  <span className={c.resto}>{situacaoNaFila(l, hoje)}</span>
                </button>
              </li>
            ))}
            <MenuDoAssunto {...menu} abertos={abertos} aoFechar={fecharMenu} aoMover={mover} />
          </ol>
        </>
      )}
    </section>
  );
}
