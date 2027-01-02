import { Checkbox, Menu, Text } from '@mantine/core';
import { CheckIcon, DotsThreeVerticalIcon, PencilSimpleIcon, TrashIcon } from '@phosphor-icons/react';
import { useState } from 'react';

import type { CategoriaDaLista, LinhaDePendencia_Serialize as Linha } from '../bindings';
import menu from '../telas/Configuracao.module.css';
import { detalhesDaLinha, iconeDaLinha } from '../telas/pendencias-do-banco';
import a from './adesivo.module.css';
import { BotaoAdesivo } from './BotaoAdesivo';
import { BotaoRedondo } from './BotaoRedondo';
import c from './LinhaDePendencia.module.css';
import { PilulaMateria } from './PilulaMateria';
import t from './Tarefa.module.css';

/** O círculo de concluir de um lembrete, na página e no painel do sino. */
export function CirculoDeConcluir({ feito, rotulo, aoAlternar, aoFocar }: { feito: boolean; rotulo: string; aoAlternar: () => void; aoFocar?: () => void }) {
  return (
    <Checkbox
      className={t.caixa}
      classNames={{ inner: `${t.caixaInteira} ${a.adesivo} ${a.rente}`, input: t.caixaEntrada }}
      radius="xl"
      checked={feito}
      onFocus={aoFocar}
      // o segundo clique de um clique duplo desfaria o primeiro
      onChange={(e) => (e.nativeEvent as MouseEvent).detail < 2 && aoAlternar()}
      icon={({ className }) => <CheckIcon className={className} />}
      aria-label={rotulo}
      vars={() => ({ root: { '--checkbox-size': '28px', '--checkbox-color': 'var(--cumprida-selo)', '--checkbox-icon-color': 'var(--texto-invertido)' } })}
    />
  );
}

/** O botão escrito de uma linha: "Errei de novo" e "Rever de novo". */
export function BotaoDaLinha({ acao, texto, aoClicar }: { acao: string; texto: string; aoClicar: () => void }) {
  return (
    // o segundo clique de um clique duplo cairia na linha que entrou no lugar
    <BotaoAdesivo type="button" className={c.errei} aria-label={`${acao}: ${texto}`} onClick={(e) => e.detail < 2 && aoClicar()}>
      {acao}
    </BotaoAdesivo>
  );
}

/** "Errei de novo", na página e no Hoje. */
export function ErreiDeNovo({ texto, aoErrar }: { texto: string; aoErrar: () => void }) {
  return <BotaoDaLinha acao="Errei de novo" texto={texto} aoClicar={aoErrar} />;
}

type Props = {
  linha: Linha;
  categorias: CategoriaDaLista[];
  /** Hoje, AAAA-MM-DD. */
  hoje: string;
  /** Sem ela (a encerrada), não há círculo. */
  aoAlternar?: () => void;
  /** "Errei de novo": só na questão aberta. */
  aoErrar?: () => void;
  aoEditar: () => void;
  aoApagar: () => void;
  /** Algo da linha recebeu o foco, o menu dela inclusive. */
  aoFocar: (li: HTMLElement) => void;
};

/** Uma linha da página Pendências. Só desenha. */
export function LinhaDePendencia({ linha, categorias, hoje, aoAlternar, aoErrar, aoEditar, aoApagar, aoFocar }: Props) {
  const [aberto, setAberto] = useState(false);
  const { texto } = linha.lembrete;
  const detalhes = detalhesDaLinha(linha, categorias, hoje);
  const Icone = iconeDaLinha(linha, categorias);
  const { materia } = linha;
  return (
    <li className={c.linha} data-linha={linha.id} data-estado={linha.estado} onFocus={(e) => aoFocar(e.currentTarget)}>
      {aoAlternar ? <CirculoDeConcluir feito={linha.estado === 'Feita' || linha.estado === 'ErrouDeNovo'} rotulo={`${texto}, ${detalhes}`} aoAlternar={aoAlternar} /> : <span className={c.semCirculo} />}
      <div className={c.textos}>
        <Text className={c.texto} data-texto title={texto}>
          {texto}
        </Text>
        <Text className={c.detalhes} title={detalhes}>
          <Icone size={14} aria-hidden /> {detalhes}
        </Text>
      </div>
      {aoErrar && <ErreiDeNovo texto={texto} aoErrar={aoErrar} />}
      {materia && <PilulaMateria nome={materia.nome} icone={materia.icone} cor={materia.cor} />}
      <Menu opened={aberto} onChange={setAberto} position="bottom-end" classNames={{ dropdown: menu.menu, item: menu.menuItem }}>
        <Menu.Target>
          <BotaoRedondo rotulo={`Opções de ${texto}`} Icone={DotsThreeVerticalIcon} tamanho={28} icone={18} aoClicar={() => setAberto((x) => !x)} />
        </Menu.Target>
        <Menu.Dropdown>
          <Menu.Item leftSection={<PencilSimpleIcon size={16} />} onClick={aoEditar}>
            Editar
          </Menu.Item>
          <Menu.Item leftSection={<TrashIcon size={16} />} onClick={aoApagar}>
            Apagar
          </Menu.Item>
        </Menu.Dropdown>
      </Menu>
    </li>
  );
}
