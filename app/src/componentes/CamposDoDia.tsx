import { ActionIcon, Menu, NumberInput, Popover, Text, TextInput } from '@mantine/core';
import { useCallback, useEffect, useRef, useState, type ReactNode } from 'react';
import { ArrowsSplitIcon, MoonStarsIcon, PlusIcon, QuestionIcon, SunHorizonIcon, SunIcon, TrashIcon } from '@phosphor-icons/react';

import type { Bloco } from '../bindings';
import c from '../telas/assistente/Assistente.module.css';
import { CampoHora } from '../telas/assistente/Campos';
import { acrescentarBloco, alternarDia, dividirEm, mudarBloco, tirarBloco } from '../telas/assistente/edicao';
import { textoDaHora } from '../telas/assistente/formato-data';
import type { PropsPasso } from '../telas/assistente/passo';
import { mensagemDoErro } from '../telas/assistente/textos';
import menu from '../telas/Configuracao.module.css';
import { periodo } from '../telas/hoje-do-banco';
import { BotaoAdesivo } from './BotaoAdesivo';
import { Selo } from './Selo';

const SELOS = {
  manha: { Icone: SunIcon, cor: 'var(--selo-manha)' },
  tarde: { Icone: SunHorizonIcon, cor: 'var(--selo-tarde)' },
  noite: { Icone: MoonStarsIcon, cor: 'var(--selo-noite)' },
};
const FALHA_AO_DIVIDIR = 'Não deu para dividir o bloco. Confira o início e o fim.';
const DIAS = ['Seg', 'Ter', 'Qua', 'Qui', 'Sex', 'Sáb', 'Dom'];
const ERROS_DOS_BLOCOS = ['sem_bloco', 'bloco_invalido', 'blocos_sobrepostos'];

type Valores = { blocos: Bloco[]; dias_ativos: number[]; tempo_livre_minutos_semana: number };

type Props<V extends Valores> = {
  /** Para trocar os valores por outros (descartar, reler), monte de novo com outra `key`. */
  valores: V;
  /** Recebe a mudança a aplicar aos valores de agora. O que o bloco tem a mais acompanha o bloco. */
  mudar: (f: (v: V) => V) => void;
  /** O bloco que "+ Bloco" acrescenta, já no tipo de quem usa. */
  novoBloco: (blocos: V['blocos']) => Promise<V['blocos'][number]>;
  /** Precisa ser estável (useCallback): os campos de hora limpam a marca quando ela muda. */
  marcar: PropsPasso['marcar'];
  /** As partes de um bloco, pelo núcleo. Sem ela não há o botão Dividir. */
  dividir?: (bloco: V['blocos'][number], partes: number) => Promise<V['blocos']>;
  /** Vai entre os dias de estudo e o tempo livre. */
  depoisDosDias?: ReactNode;
} & Pick<PropsPasso, 'erros' | 'avisar'>;

/** Blocos, dias de estudo e tempo livre: o passo "Dia" do assistente e o cartão da Configuração. */
export function CamposDoDia<V extends Valores>({ valores, mudar, novoBloco, dividir, depoisDosDias, erros, marcar, avisar }: Props<V>) {
  const [criando, setCriando] = useState(false); // um clique só por resposta do núcleo
  // cada bloco tem um id só da tela: tirar o do meio não passa o nome e as horas dele para o de baixo
  const [ids, setIds] = useState(() => valores.blocos.map((_, i) => i));
  const proximoId = useRef(valores.blocos.length);
  const idsDeAgora = useRef(ids); // a resposta do núcleo acha a linha pelo id, mesmo que outra tenha saído
  idsDeAgora.current = ids;
  const blocosDeAgora = useRef(valores.blocos);
  blocosDeAgora.current = valores.blocos;
  const montado = useRef(false);
  useEffect(() => {
    montado.current = true;
    return () => void (montado.current = false);
  }, []);
  const horasRuins = useRef(new Set<string>());
  const dividindo = useRef(false);
  const [aFocar, setAFocar] = useState<number>(); // o nome que recebe o foco ao nascer
  const marcarHora = useCallback(
    (id: string, ruim: boolean) => {
      if (ruim) horasRuins.current.add(id);
      else horasRuins.current.delete(id);
      marcar(id, ruim);
    },
    [marcar],
  );
  const horaRuim = (id: number) => horasRuins.current.has(`inicio-${id}`) || horasRuins.current.has(`fim-${id}`);
  function dividirBloco(bloco: V['blocos'][number], id: number, partes: number) {
    if (!dividir || dividindo.current) return;
    // a hora pela metade não chegou aos valores: dividir apagaria o que está escrito
    if (horaRuim(id)) return avisar(FALHA_AO_DIVIDIR);
    dividindo.current = true;
    // a resposta que chega tarde não passa por cima do que a pessoa fez: saiu do passo ou mexeu na linha
    const linhaIntacta = () => {
      const i = idsDeAgora.current.indexOf(id);
      const b = blocosDeAgora.current[i];
      return montado.current && b && !horaRuim(id) && b.nome === bloco.nome && b.inicio === bloco.inicio && b.fim === bloco.fim ? i : undefined;
    };
    dividir(bloco, partes).then(
      (novos) => {
        dividindo.current = false;
        const i = linhaIntacta();
        if (i === undefined) return;
        const novosIds = novos.map(() => proximoId.current++);
        avisar(undefined);
        setAFocar(novosIds[0]);
        setIds((v) => v.flatMap((x) => (x === id ? novosIds : [x])));
        mudar((x) => dividirEm(x, i, novos));
      },
      () => {
        dividindo.current = false;
        if (linhaIntacta() !== undefined) avisar(FALHA_AO_DIVIDIR);
      },
    );
  }
  const erroDosBlocos = ERROS_DOS_BLOCOS.find((e) => erros.includes(e));
  return (
    <div className={c.campos}>
      <div className={c.blocos}>
        {valores.blocos.map((b, i) => {
          const { Icone, cor } = SELOS[periodo(b.inicio)];
          return (
            <div key={ids[i] ?? i} className={c.bloco} role="group" aria-label={`Bloco ${i + 1}`} data-dividir={dividir ? true : undefined}>
              <Selo Icone={Icone} cor={cor} tamanho={28} />
              <TextInput label="Nome" aria-label={`Nome do bloco ${i + 1}`} autoFocus={ids[i] === aFocar} value={b.nome} onChange={(e) => { const nome = e.currentTarget.value; mudar((x) => mudarBloco(x, i, { nome })); }} />
              <CampoHora id={`inicio-${ids[i]}`} rotulo="Início" aria-label={`Início do bloco ${i + 1}`} valor={textoDaHora(b.inicio)} marcar={marcarHora} aoLer={(h) => h && mudar((x) => mudarBloco(x, i, { inicio: h }))} />
              <CampoHora id={`fim-${ids[i]}`} rotulo="Fim" aria-label={`Fim do bloco ${i + 1}`} valor={textoDaHora(b.fim)} marcar={marcarHora} aoLer={(h) => h && mudar((x) => mudarBloco(x, i, { fim: h }))} />
              {dividir && (
                <Menu position="bottom-end" classNames={{ dropdown: menu.menu, item: menu.menuItem }}>
                  <Menu.Target>
                    <button type="button" className={`${c.dividir} foco`} aria-label={`Dividir bloco ${i + 1}`}>
                      <ArrowsSplitIcon size={18} />
                    </button>
                  </Menu.Target>
                  <Menu.Dropdown>
                    {[2, 3].map((partes) => (
                      <Menu.Item key={partes} onClick={() => dividirBloco(b, ids[i], partes)}>
                        Em {partes} blocos
                      </Menu.Item>
                    ))}
                  </Menu.Dropdown>
                </Menu>
              )}
              <button type="button" className={`${c.lixeira} foco`} aria-label={`Tirar bloco ${i + 1}`} onClick={() => {
                  setIds((v) => v.filter((_, j) => j !== i));
                  mudar((x) => tirarBloco(x, i));
                }}>
                <TrashIcon size={18} />
              </button>
            </div>
          );
        })}
      </div>
      <div className={c.acoesDosBlocos}>
        <BotaoAdesivo
          type="button"
          Icone={PlusIcon}
          disabled={criando}
          onClick={() => {
            setCriando(true);
            novoBloco(valores.blocos).then(
              (b) => {
                avisar(undefined);
                setIds((v) => [...v, proximoId.current++]);
                mudar((x) => acrescentarBloco(x, b));
                setCriando(false);
              },
              () => {
                avisar('Não deu para acrescentar o bloco. Tente de novo.');
                setCriando(false);
              },
            );
          }}
        >
          Bloco
        </BotaoAdesivo>
        <Popover width={300} trapFocus returnFocus position="bottom-start" withArrow>
          <Popover.Target>
            <ActionIcon className="foco" variant="default" radius="xl" aria-label="Ajuda sobre os blocos">
              <QuestionIcon size={18} />
            </ActionIcon>
          </Popover.Target>
          <Popover.Dropdown>
            <Text size="sm">
              Cada bloco recebe uma matéria por vez. Para estudar duas matérias no mesmo período, crie dois blocos menores — por exemplo, Tarde 1 (14:00–16:00) e Tarde 2 (16:00–18:00) — e cada um ganha a sua matéria na grade.
            </Text>
          </Popover.Dropdown>
        </Popover>
      </div>
      {erroDosBlocos && <Text className={c.erro}>{mensagemDoErro(erroDosBlocos)}</Text>}

      <div>
        <div className={c.rotuloDeCampo} id="rotulo-dias">
          Dias de estudo
        </div>
        <div className={c.opcoes} role="group" aria-labelledby="rotulo-dias">
          {DIAS.map((nome, i) => {
            const ligado = valores.dias_ativos.includes(i + 1);
            return (
              <BotaoAdesivo key={nome} type="button" aria-pressed={ligado} tipo={ligado ? 'ligado' : 'normal'} onClick={() => mudar((x) => alternarDia(x, i + 1))}>
                {nome}
              </BotaoAdesivo>
            );
          })}
        </div>
        {erros.includes('sem_dia') && <Text className={c.erro}>{mensagemDoErro('sem_dia')}</Text>}
      </div>
      {depoisDosDias}

      <div>
        <div className={c.rotuloDeCampo}>Tempo livre planejado</div>
        <div className={c.tempoLivre}>
          <NumberInput
            label="Quanto (horas)"
            className={c.campoCurto}
            min={0}
            max={168}
            step={0.5}
            decimalScale={1}
            allowNegative={false}
            value={valores.tempo_livre_minutos_semana / 60}
            onChange={(n) => typeof n === 'number' && mudar((x) => ({ ...x, tempo_livre_minutos_semana: Math.round(n * 60) }))}
          />
          <TextInput label="Por" className={c.campoCurto} value="semana" readOnly />
          <Text className={c.dica}>Folga que o Bosco não enche. Se algo atrasa, entra aqui antes de empurrar a fila.</Text>
        </div>
      </div>
    </div>
  );
}
