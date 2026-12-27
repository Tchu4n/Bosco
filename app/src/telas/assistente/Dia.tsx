import { commands, type UsoDoPeriodo } from '../../bindings';
import { BotaoAdesivo } from '../../componentes/BotaoAdesivo';
import { CamposDoDia } from '../../componentes/CamposDoDia';
import c from './Assistente.module.css';
import type { PropsPasso } from './passo';

const USOS: [UsoDoPeriodo, string][] = [
  ['Variado', 'Matérias diferentes'],
  ['UmaMateria', 'Uma matéria só'],
];

/** Passo 4: como é o seu dia de estudo? Blocos, dias e tempo livre. */
export function Dia({ r, mudar, erros, marcar, avisar, previa }: PropsPasso) {
  // quem sabe se a escolha muda a grade é o núcleo; até a prévia nova chegar, vale a anterior
  const escolha = previa?.escolhe_uso && (
    <div>
      <div className={c.rotuloDeCampo} id="rotulo-uso">
        Quando um período tem mais de um bloco
      </div>
      <div className={c.opcoes} role="group" aria-labelledby="rotulo-uso">
        {USOS.map(([uso, nome]) => {
          const ligado = r.uso_do_periodo === uso;
          return (
            <BotaoAdesivo key={uso} type="button" aria-pressed={ligado} tipo={ligado ? 'ligado' : 'normal'} onClick={() => mudar((x) => ({ ...x, uso_do_periodo: uso }))}>
              {nome}
            </BotaoAdesivo>
          );
        })}
      </div>
    </div>
  );
  return <CamposDoDia valores={r} mudar={mudar} novoBloco={commands.blocoNovo} dividir={commands.dividirBloco} depoisDosDias={escolha} erros={erros} marcar={marcar} avisar={avisar} />;
}
