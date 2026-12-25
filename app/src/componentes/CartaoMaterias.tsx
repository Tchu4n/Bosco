import { PaletteIcon, PlusIcon } from '@phosphor-icons/react';
import type { Ref } from 'react';

import type { MateriaDaRotina_Serialize } from '../bindings';
import c from '../telas/Configuracao.module.css';
import a from './adesivo.module.css';
import blocoCss from './Bloco.module.css';
import { BotaoAdesivo } from './BotaoAdesivo';
import { PilulaMateria } from './PilulaMateria';
import { Selo } from './Selo';

type Props = {
  materias: MateriaDaRotina_Serialize[];
  aoNova: () => void;
  aoEditar: (m: MateriaDaRotina_Serialize) => void;
  ref?: Ref<HTMLElement>;
};

/** O cartão "Matérias e cores": uma pílula por matéria, que abre a edição. */
export function CartaoMaterias({ materias, aoNova, aoEditar, ref }: Props) {
  return (
    <section className={`${blocoCss.bloco} ${c.cartao} foco`} aria-labelledby="titulo-materias" ref={ref} tabIndex={-1}>
      <h2 className={blocoCss.etiqueta} id="titulo-materias">
        <Selo Icone={PaletteIcon} cor="var(--ligado)" />
        Matérias e cores
      </h2>
      <ul className={c.materias}>
        {materias.map((m) => {
          const semBloco = m.blocos_por_semana === 0 ? `sem-bloco-${m.id}` : undefined;
          return (
            <li key={m.id} className={c.materia}>
              <button type="button" className={`${a.adesivo} ${c.abrirMateria} foco`} data-materia={m.id} aria-label={`Editar ${m.nome}`} aria-describedby={semBloco} onClick={() => aoEditar(m)}>
                {/* o nome inteiro no hover (DESIGN); no botão, o `title` viraria descrição repetida */}
                <span className={c.pilulaDaMateria} title={m.nome}>
                  <PilulaMateria nome={m.nome} icone={m.icone} cor={m.cor} />
                </span>
              </button>
              {semBloco && (
                <span className={c.semBloco} id={semBloco}>
                  sem bloco na grade
                </span>
              )}
            </li>
          );
        })}
      </ul>
      <div className={c.botoes}>
        <BotaoAdesivo type="button" tipo="aceitar" Icone={PlusIcon} tamanhoSelo={22} onClick={aoNova}>
          Matéria
        </BotaoAdesivo>
      </div>
    </section>
  );
}
