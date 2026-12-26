import { ActionIcon, NumberInput, Popover, Text, TextInput } from '@mantine/core';
import { useRef, useState } from 'react';
import { MoonStarsIcon, PlusIcon, QuestionIcon, SunHorizonIcon, SunIcon, TrashIcon, ClockIcon } from '@phosphor-icons/react';

import type { Bloco } from '../bindings';
import c from '../telas/assistente/Assistente.module.css';
import { CampoHora } from '../telas/assistente/Campos';
import { acrescentarBloco, alternarDia, mudarBloco, tirarBloco } from '../telas/assistente/edicao';
import { textoDaHora } from '../telas/assistente/formato-data';
import type { PropsPasso } from '../telas/assistente/passo';
import { mensagemDoErro } from '../telas/assistente/textos';
import { BotaoAdesivo } from './BotaoAdesivo';
import { Selo } from './Selo';

const SELOS = [
  { Icone: SunIcon, cor: 'var(--selo-manha)' },
  { Icone: SunHorizonIcon, cor: 'var(--selo-tarde)' },
  { Icone: MoonStarsIcon, cor: 'var(--selo-noite)' },
];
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
} & Pick<PropsPasso, 'erros' | 'avisar'>;

/** Blocos, dias de estudo e tempo livre: o passo "Dia" do assistente e o cartão da Configuração. */
export function CamposDoDia<V extends Valores>({ valores, mudar, novoBloco, erros, marcar, avisar }: Props<V>) {
  const [criando, setCriando] = useState(false); // um clique só por resposta do núcleo
  // cada bloco tem um id só da tela: tirar o do meio não passa o nome e as horas dele para o de baixo
  const [ids, setIds] = useState(() => valores.blocos.map((_, i) => i));
  const proximoId = useRef(valores.blocos.length);
  const erroDosBlocos = ERROS_DOS_BLOCOS.find((e) => erros.includes(e));
  return (
    <div className={c.campos}>
      <div className={c.blocos}>
        {valores.blocos.map((b, i) => {
          const { Icone, cor } = SELOS[i] ?? { Icone: ClockIcon, cor: 'var(--fundo-superficie)' };
          return (
            <div key={ids[i] ?? i} className={c.bloco} role="group" aria-label={`Bloco ${i + 1}`}>
              <Selo Icone={Icone} cor={cor} tamanho={28} />
              <TextInput label="Nome" aria-label={`Nome do bloco ${i + 1}`} value={b.nome} onChange={(e) => { const nome = e.currentTarget.value; mudar((x) => mudarBloco(x, i, { nome })); }} />
              <CampoHora id={`inicio-${ids[i]}`} rotulo="Início" aria-label={`Início do bloco ${i + 1}`} valor={textoDaHora(b.inicio)} marcar={marcar} aoLer={(h) => h && mudar((x) => mudarBloco(x, i, { inicio: h }))} />
              <CampoHora id={`fim-${ids[i]}`} rotulo="Fim" aria-label={`Fim do bloco ${i + 1}`} valor={textoDaHora(b.fim)} marcar={marcar} aoLer={(h) => h && mudar((x) => mudarBloco(x, i, { fim: h }))} />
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
