import { Modal, Select, Text, type ComboboxItem } from '@mantine/core';
import { CalendarPlusIcon, CheckIcon, XIcon } from '@phosphor-icons/react';
import { useEffect, useState, useSyncExternalStore } from 'react';

import { commands } from '../../bindings';
import { BotaoAdesivo } from '../../componentes/BotaoAdesivo';
import { Selo } from '../../componentes/Selo';
import { textoDaHora } from '../assistente/formato-data';
import { dataLocal } from '../hoje-do-banco';
import { criarDiaLivre, filtrar, gruposDoBloco, podeAplicar, QUANTOS_SEM_BUSCA, rotuloDoAssunto, tituloDaJanela, type EstadoDaJanela, type Grupo, type Materia, type Opcao } from './estudar-no-dia';
import c from './Modais.module.css';
import { AvisoDoEfeito, propsDaJanela, Recusa } from './NaFila';

type Props = {
  dia: string;
  /** As matérias da semana: o nome da que já não tem nada a oferecer. */
  materias: Materia[];
  estado: EstadoDaJanela;
  aoEscolher: (bloco: number, assunto: number | null) => void;
  aoAplicar: () => void;
  aoFechar: () => void;
  aoIrParaOHoje: () => void;
  /** Depois de uma leitura que falhou. */
  aoTentarDeNovo: () => void;
};

/** A opção na lista: o nome inteiro (quebra, não corta) e, embaixo, a data e a parte. */
function opcaoNaLista({ option, checked }: { option: ComboboxItem; checked?: boolean }) {
  const o = option as Opcao;
  return (
    <div className={c.estudarOpcao} data-atrasada={o.atrasada || undefined}>
      <span className={c.estudarMarca}>{checked && <CheckIcon size={16} aria-hidden />}</span>
      <span>
        {o.nome}
        {o.detalhe && <span className={c.estudarDetalhe}>{o.detalhe}</span>}
      </span>
    </div>
  );
}

/** "Estudar neste dia": uma linha por bloco. Só desenha o que recebe. */
export function JanelaEstudarNoDia(p: Props) {
  const { lido, escolhas, gravando, fechado, aviso, semLeitura, pendente } = p.estado;
  const hoje = dataLocal();
  const blocos = fechado ? [] : (lido?.blocos ?? []);
  const ontem = !fechado && !!lido?.ontem_sem_resposta;
  const todosAcabaram = blocos.length > 0 && blocos.every((b) => b.estado === 'JaAcabou');
  const abertos = blocos.filter((b) => b.estado === 'Aberto');
  const nada = lido?.materias.length === 0 && abertos.length > 0 && abertos.every((b) => b.tarefas.length === 0);
  const nomeDaMateria = (id: number) => p.materias.find((m) => m.id === id)?.nome ?? '';
  const efeito = !fechado && lido?.muda && !ontem ? { chave: '', efeitos: lido.efeitos } : undefined;
  return (
    <Modal
      {...propsDaJanela(true, gravando, p.aoFechar)}
      opened
      closeOnClickOutside={false}
      size={580}
      title={
        <span className={c.ontemTitulo}>
          <Selo Icone={CalendarPlusIcon} cor="var(--ligado-claro)" tamanho={28} />
          {tituloDaJanela(p.dia)}
        </span>
      }
    >
      <div className={c.campos}>
        {fechado && (
          <div className={c.erro} role="alert">
            {fechado}
          </div>
        )}
        {blocos.map((b, i) => {
          const acabou = b.estado === 'JaAcabou';
          const escolha = escolhas.find((e) => e.bloco === i);
          const valor = escolha ? (escolha.assunto ?? null) : (b.tarefas[0]?.assunto ?? null);
          const grupos = lido && b.estado === 'Aberto' ? gruposDoBloco(lido, i, p.materias, hoje) : [];
          return (
            <div key={i} className={c.estudarBloco} data-acabou={acabou || undefined}>
              <div className={c.estudarNome}>
                <Text className={c.rotulo}>{b.bloco.nome}</Text>
                <Text className={c.dica}>{`${textoDaHora(b.bloco.inicio)} às ${textoDaHora(b.bloco.fim)}`}</Text>
              </div>
              {b.estado === 'Aberto' ? (
                <Select
                  aria-label={b.bloco.nome}
                  placeholder="Escolher assunto"
                  title={grupos.flatMap((g) => g.items).find((o) => o.value === String(valor))?.label}
                  data={grupos}
                  value={valor === null ? null : String(valor)}
                  onChange={(v) => p.aoEscolher(i, v === null ? null : Number(v))}
                  searchable
                  filter={({ options, search }) => filtrar(options as Grupo[], search)}
                  renderOption={opcaoNaLista}
                  nothingFoundMessage="Nenhum assunto com esse nome"
                  allowDeselect={false}
                  // reescolher o que já está não muda o valor, e o texto da busca ficaria: o Mantine
                  // devolve o rótulo ao perder o foco, que volta em seguida
                  onOptionSubmit={(v) => {
                    if (v !== String(valor)) return;
                    const campo = document.activeElement as HTMLInputElement;
                    campo.blur();
                    campo.focus();
                  }}
                  clearable
                  clearButtonProps={{
                    // o Mantine o tira do Tab; e `aria-hidden="false"` ainda o esconderia do trap de foco
                    tabIndex: 0,
                    'aria-hidden': undefined,
                    'aria-label': `Esvaziar ${b.bloco.nome}`,
                    className: 'foco',
                    // o botão some com o que ele apagou: o foco fica no seletor
                    onClick: (e) => e.currentTarget.closest('.mantine-Input-wrapper')?.querySelector('input')?.focus(),
                  }}
                  // pelo teclado, a lista abre com a seta ou digitando, e não só de passar o foco
                  openOnFocus={false}
                  onFocus={(e) => e.currentTarget.select()}
                  // o clique põe o cursor no meio do nome, e a busca digitada entraria ali. O WebKitGTK o põe
                  // depois deste evento: por isso a seleção espera a vez dela
                  onClick={(e) => {
                    const campo = e.currentTarget;
                    if (campo.value === campo.title) setTimeout(() => campo.select());
                  }}
                  maxDropdownHeight={280}
                  disabled={gravando || grupos.length === 0}
                  classNames={{ input: c.estudarCampo, dropdown: c.estudarLista }}
                />
              ) : (
                <div className={c.estudarParado}>
                  {acabou && <Text className={c.dica}>já acabou</Text>}
                  {b.tarefas.map((t) => (
                    <Text key={`${t.assunto}-${t.parte}`} className={c.estudarTarefa}>
                      {rotuloDoAssunto(t, nomeDaMateria(t.materia))}
                    </Text>
                  ))}
                </div>
              )}
            </div>
          );
        })}
        {!fechado && todosAcabaram && (
          <Text className={c.dica} role="status">
            Os blocos de hoje já acabaram.
          </Text>
        )}
        {!fechado && abertos.length === 0 && blocos.length > 0 && !todosAcabaram && (
          <Text className={c.dica} role="status">
            Nenhum bloco deste dia pode mudar agora.
          </Text>
        )}
        {!fechado && nada && (
          <Text className={c.dica} role="status">
            Todos os assuntos já estão planejados para antes deste dia.
          </Text>
        )}
        {abertos.length > 0 && lido?.materias.some((m) => m.assuntos.length > QUANTOS_SEM_BUSCA) && <Text className={c.dica}>A lista mostra os 10 próximos de cada matéria. Para os outros, busque pelo nome.</Text>}
        {/* sem efeito a mostrar ele fica invisível, guardando o lugar; na recusa, na falha de leitura
            (o efeito seria o de antes) e no dia fechado, sai */}
        {!ontem && !fechado && !semLeitura && <AvisoDoEfeito efeito={{ visto: efeito, atual: pendente ? undefined : efeito, calculando: pendente }} />}
        {ontem && <Recusa codigo="ontem_sem_resposta" aoIrParaOHoje={p.aoIrParaOHoje} />}
        {!fechado && aviso && (
          <div className={c.erro} role="alert">
            {aviso}
          </div>
        )}
        {!fechado && semLeitura && (
          <>
            <div className={c.erro} role="alert">
              {semLeitura}
            </div>
            <div>
              <BotaoAdesivo
                type="button"
                onClick={(e) => {
                  // o botão some quando a leitura dá certo: o foco vai para o primeiro campo, ou para o X
                  const janela = e.currentTarget.closest('[role="dialog"]');
                  (janela?.querySelector<HTMLElement>('input:enabled') ?? janela?.querySelector('button'))?.focus();
                  p.aoTentarDeNovo();
                }}
              >
                Tentar de novo
              </BotaoAdesivo>
            </div>
          </>
        )}
        <div className={`${c.rodape} ${c.rodapeFixo}`}>
          <BotaoAdesivo type="button" tipo="cancelar" Icone={XIcon} disabled={gravando} onClick={p.aoFechar}>
            Cancelar
          </BotaoAdesivo>
          <BotaoAdesivo type="button" tipo="aceitar" Icone={CheckIcon} disabled={!podeAplicar(p.estado)} onClick={p.aoAplicar}>
            Aplicar
          </BotaoAdesivo>
        </div>
      </div>
    </Modal>
  );
}

type PropsDoContainer = Pick<Props, 'dia' | 'materias' | 'aoFechar' | 'aoIrParaOHoje'> & {
  /** A versão dos dados e o minuto: quando mudam, o dia é lido de novo (um bloco pode ter acabado). */
  versao: string;
  /** Gravou: a tela desmonta a janela e mostra o cartão e o toast. */
  aoAplicado: (cartao: string, toast: string) => void;
};

/** A janela com o estado (`criarDiaLivre`). */
export function EstudarNoDia({ versao, aoAplicado, ...props }: PropsDoContainer) {
  const [loja] = useState(() => criarDiaLivre(commands, props.dia));
  const estado = useSyncExternalStore(loja.assinar, loja.estado);
  useEffect(() => void loja.ler(), [loja, versao]);
  return <JanelaEstudarNoDia {...props} estado={estado} aoTentarDeNovo={() => void loja.ler()} aoEscolher={(b, a) => void loja.escolher(b, a)} aoAplicar={() => void loja.aplicar().then((r) => r && aoAplicado(r.cartao, r.toast))} />;
}
