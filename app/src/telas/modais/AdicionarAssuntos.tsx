import { Modal } from '@mantine/core';
import { ClipboardTextIcon, PencilSimpleIcon } from '@phosphor-icons/react';
import { useState } from 'react';

import { BotaoAdesivo } from '../../componentes/BotaoAdesivo';
import { ColarLista } from './ColarLista';
import type { OpcaoMateria } from './formulario';
import c from './Modais.module.css';
import { NovoAssunto } from './NovoAssunto';

type Props = {
  /** A matéria de onde a pessoa abriu; sem ela, nada aparece. */
  materia?: OpcaoMateria;
  aoFechar: () => void;
  /** Chamado depois de gravar: o Hoje relê o dia na hora (a gravação desta conexão não muda `versao_dados`). */
  aoGravado: () => void | Promise<void>;
};

/** "Adicionar assuntos" do Hoje: escolhe entre Digitar e Colar lista; os dois gravam pelo núcleo. */
export function AdicionarAssuntos({ materia, aoFechar, aoGravado }: Props) {
  const [modo, setModo] = useState<'escolha' | 'digitar' | 'colar'>('escolha');
  const fechar = () => {
    setModo('escolha');
    aoFechar();
  };
  return (
    <>
      <Modal opened={materia !== undefined && modo === 'escolha'} onClose={fechar} title={`Adicionar assuntos de ${materia?.nome ?? ''}`} centered closeButtonProps={{ 'aria-label': 'Fechar' }}>
        <div className={c.tipos}>
          <BotaoAdesivo type="button" Icone={PencilSimpleIcon} onClick={() => setModo('digitar')}>
            Digitar
          </BotaoAdesivo>
          <BotaoAdesivo type="button" Icone={ClipboardTextIcon} onClick={() => setModo('colar')}>
            Colar lista
          </BotaoAdesivo>
        </div>
      </Modal>
      {materia && <NovoAssunto aberto={modo === 'digitar'} materias={[materia]} materia={materia.id} aoFechar={fechar} aoGravado={aoGravado} />}
      {materia && <ColarLista aberto={modo === 'colar'} materia={materia} aoFechar={fechar} aoGravado={aoGravado} />}
    </>
  );
}
