import { Checkbox, Text } from '@mantine/core';
import { CheckIcon, PencilSimpleIcon, PlusIcon } from '@phosphor-icons/react';
import { useState } from 'react';

import a from '../../componentes/adesivo.module.css';
import { BotaoAdesivo } from '../../componentes/BotaoAdesivo';
import { PilulaMateria } from '../../componentes/PilulaMateria';
import c from './Assistente.module.css';
import { commands } from '../../bindings';
import { JanelaDaMateria } from '../modais/JanelaDaMateria';
import { acrescentarMateria, trocarMateria } from './edicao';
import type { PropsPasso } from './passo';
import { mensagemDoErro } from './textos';

/** Passo 3: o que você vai estudar? A lista de matérias, marcáveis e editáveis. */
export function Materias({ r, mudar, erros, materiasComErro, avisar }: PropsPasso) {
  // -1 = matéria nova; um número = a matéria que o lápis abriu
  const [editando, setEditando] = useState<number>();
  // a sugestão de cor e ícone da matéria nova vem do núcleo
  const [sugestao, setSugestao] = useState({ icone: '', cor: '' });
  const aberta = editando === undefined ? undefined : editando === -1 ? { ...sugestao, nome: '' } : r.materias[editando];

  function nova() {
    commands.sugestaoDeMateria(r.materias.length).then(
      (s) => {
        avisar(undefined);
        setSugestao(s);
        setEditando(-1);
      },
      () => avisar('Não deu para sugerir ícone e cor para a matéria nova. Tente de novo.'),
    );
  }

  return (
    <div className={c.campos}>
      <Text className={c.dica}>
        {r.modelo === 'Enem'
          ? 'Modelo ENEM: as matérias já vêm marcadas, com ícone e cor sugeridos. Desmarque o que não for estudar; o lápis troca ícone e cor.'
          : 'Do zero: escreva o nome de cada matéria. O ícone e a cor vêm sugeridos; o lápis troca.'}
      </Text>
      <div className={c.lista}>
        {r.materias.map((m, i) => {
          const problema = materiasComErro.find(([k]) => k === i)?.[1];
          return (
            <div key={i} className={c.linhaDeMateria} role="group" aria-label={m.nome}>
              <Checkbox
                aria-label={m.nome}
                size="24px"
                checked={m.marcada}
                color="var(--ligado)"
                iconColor="var(--contorno)"
                icon={({ className }) => <CheckIcon className={className} weight="light" />}
                classNames={{ inner: `${c.caixaInteira} ${a.adesivo} ${a.vazado}`, input: c.caixa }}
                onChange={(e) => {
                  const marcada = e.currentTarget.checked;
                  mudar((x) => trocarMateria(x, i, { marcada }));
                }}
              />
              <PilulaMateria nome={m.nome} icone={m.icone} cor={m.cor} esmaecida={!m.marcada} />
              {problema && (
                <Text className={c.erroDaLinha}>{mensagemDoErro(problema)}</Text>
              )}
              <button type="button" className={`${c.lapis} ${a.adesivo} foco`} aria-label={`Editar ${m.nome}`} onClick={() => setEditando(i)}>
                <PencilSimpleIcon size={18} />
              </button>
            </div>
          );
        })}
      </div>
      <div>
        <BotaoAdesivo type="button" tamanhoSelo={22} Icone={PlusIcon} onClick={nova}>
          Matéria
        </BotaoAdesivo>
      </div>
      {erros.includes('sem_materia') && <Text className={c.erro}>{mensagemDoErro('sem_materia')}</Text>}
      {aberta && (
        <JanelaDaMateria
          aberto
          nova={editando === -1}
          inicial={{ nome: aberta.nome, icone: aberta.icone, cor: aberta.cor }}
          aoFechar={() => setEditando(undefined)}
          aoSalvar={(d) => mudar((x) => (editando === -1 ? acrescentarMateria(x, d) : trocarMateria(x, editando ?? 0, d)))}
        />
      )}
    </div>
  );
}
