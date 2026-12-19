import { Badge } from '@mantine/core';

import { coresDaMateria, iconeDaMateria } from './materia';
import c from './PilulaMateria.module.css';

type Props = { nome: string; icone: string; cor: string; esmaecida?: boolean };

/** Pílula de matéria (folha de componentes, seção 2): cor e ícone da matéria, nunca só a cor. */
export function PilulaMateria({ nome, icone, cor, esmaecida }: Props) {
  const Icone = iconeDaMateria(icone);
  const { fundo, texto } = coresDaMateria(cor);
  return (
    <Badge
      className={c.pilula}
      data-esmaecida={esmaecida || undefined}
      leftSection={<Icone size={14} />}
      vars={() => ({ root: { '--badge-bg': fundo, '--badge-color': texto, '--badge-bd': '0 solid transparent', '--badge-section-margin': '5px' } })}
    >
      {nome}
    </Badge>
  );
}
