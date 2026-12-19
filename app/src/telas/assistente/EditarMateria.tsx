import { Modal, TextInput } from '@mantine/core';
import { CheckIcon, XIcon } from '@phosphor-icons/react';
import { useState } from 'react';

import { BotaoAdesivo } from '../../componentes/BotaoAdesivo';
import { coresDaMateria, iconeDaMateria } from '../../componentes/materia';
import { PilulaMateria } from '../../componentes/PilulaMateria';
import c from '../modais/Modais.module.css';
import { CORES_DE_MATERIA, ICONES_DE_MATERIA } from './edicao';
import e from './Assistente.module.css';

export type DadosDaMateria = { nome: string; icone: string; cor: string };

const NOMES_DAS_CORES = ['Roxo', 'Azul', 'Rosa', 'Verde', 'Laranja', 'Marrom', 'Verde-água'];
const NOMES_DOS_ICONES = ['Soma', 'Átomo', 'Frasco', 'DNA', 'Livro', 'Globo', 'Folha'];

type Props = { aberto: boolean; titulo: string; inicial: DadosDaMateria; aoFechar: () => void; aoSalvar: (m: DadosDaMateria) => void };

/** Nova matéria e Editar matéria: nome (até 24), cor e ícone entre os do tema (D3, D6). */
export function EditarMateria({ aberto, titulo, inicial, aoFechar, aoSalvar }: Props) {
  return (
    <Modal opened={aberto} onClose={aoFechar} title={titulo} centered closeButtonProps={{ 'aria-label': 'Fechar' }}>
      {/* O conteúdo só existe com o modal aberto: o formulário recomeça com os valores de agora. */}
      <Formulario inicial={inicial} aoFechar={aoFechar} aoSalvar={aoSalvar} />
    </Modal>
  );
}

function Formulario({ inicial, aoFechar, aoSalvar }: Omit<Props, 'aberto' | 'titulo'>) {
  const [v, setV] = useState(inicial);
  return (
    <form
      className={c.campos}
      onSubmit={(ev) => {
        ev.preventDefault();
        aoSalvar({ ...v, nome: v.nome.trim() });
        aoFechar();
      }}
    >
      <TextInput label="Nome da matéria" data-autofocus value={v.nome} maxLength={24} description={`${[...v.nome].length} de 24`} onChange={(ev) => setV({ ...v, nome: ev.currentTarget.value })} />
      <div>
        <div className={c.rotulo} id="rotulo-cor">
          Cor
        </div>
        <div className={e.opcoes} role="group" aria-labelledby="rotulo-cor">
          {CORES_DE_MATERIA.map((cor, i) => (
            <button key={cor} type="button" className={`${e.amostra} foco`} aria-label={NOMES_DAS_CORES[i]} aria-pressed={v.cor === cor} style={{ background: coresDaMateria(cor).fundo }} onClick={() => setV({ ...v, cor })} />
          ))}
        </div>
      </div>
      <div>
        <div className={c.rotulo} id="rotulo-icone">
          Ícone
        </div>
        <div className={e.opcoes} role="group" aria-labelledby="rotulo-icone">
          {ICONES_DE_MATERIA.map((icone, i) => {
            const Icone = iconeDaMateria(icone);
            return (
              <button key={icone} type="button" className={`${e.iconeOpcao} foco`} aria-label={NOMES_DOS_ICONES[i]} aria-pressed={v.icone === icone} onClick={() => setV({ ...v, icone })}>
                <Icone size={18} />
              </button>
            );
          })}
        </div>
      </div>
      <PilulaMateria nome={v.nome.trim() === '' ? 'Matéria' : v.nome.trim()} icone={v.icone} cor={v.cor} />
      <div className={c.rodape}>
        <BotaoAdesivo type="button" tipo="cancelar" Icone={XIcon} onClick={aoFechar}>
          Cancelar
        </BotaoAdesivo>
        <BotaoAdesivo type="submit" tipo="aceitar" Icone={CheckIcon} disabled={v.nome.trim() === ''}>
          Salvar
        </BotaoAdesivo>
      </div>
    </form>
  );
}
