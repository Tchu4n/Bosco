import { Text } from '@mantine/core';
import { XIcon } from '@phosphor-icons/react';
import { useId } from 'react';

import type { LinhaDeRevisao_Serialize as Linha, RespostaDaRevisao } from '../bindings';
import type { DadosRevisoes } from '../telas/tipos';
import { BotaoRedondo } from './BotaoRedondo';
import { BotaoDaLinha } from './LinhaDePendencia';
import { LinhaDoHoje, ListaDoHoje } from './QuestoesDoBloco';
import c from './QuestoesDoBloco.module.css';

const RESULTADOS: Record<RespostaDaRevisao, string> = { Revisou: 'revisada', VaiRever: 'vai rever', Dispensou: 'dispensada' };

/** Os assuntos para revisar dentro do bloco; a matéria só aparece no de Revisão, que junta várias. Só desenha. */
export function RevisoesDoBloco({ chave, noBloco: { abertas, respondidas }, aoResponder, aoDesmarcar, comMateria, ...lista }: DadosRevisoes & { comMateria?: boolean; deQuais?: string }) {
  const titulo = useId();
  const linha = (l: Linha) => {
    const resultado = l.resposta ? RESULTADOS[l.resposta.resposta] : '';
    const vista = l.vista_ha === 1 ? 'vista ontem' : `vista há ${l.vista_ha} dias`;
    const detalhe = [resultado || (l.de_novo && 'rever de novo'), vista].filter(Boolean).join(' · ');
    return (
      <LinhaDoHoje
        key={l.assunto}
        id={l.assunto}
        respondida={!!l.resposta}
        texto={l.nome}
        detalhe={detalhe}
        rotulo={[l.nome, resultado || detalhe, l.materia.nome].join(', ')}
        materia={comMateria ? l.materia : undefined}
        aoAlternar={() => (l.resposta ? aoDesmarcar(l) : aoResponder(l, 'Revisou'))}
      >
        {!l.resposta && (
          <>
            <BotaoDaLinha acao="Rever de novo" texto={l.nome} aoClicar={() => aoResponder(l, 'VaiRever')} />
            {/* o segundo clique de um clique duplo cairia na linha que entrou no lugar */}
            <BotaoRedondo rotulo={`Não precisa: ${l.nome}`} Icone={XIcon} tamanho={24} icone={14} aoClicar={(e) => e.detail < 2 && aoResponder(l, 'Dispensou')} />
          </>
        )}
      </LinhaDoHoje>
    );
  };
  return (
    <ListaDoHoje {...lista} data-lista-do-hoje={chave} data-revisoes aria-labelledby={titulo} abertas={abertas.map(linha)} respondidas={respondidas.map(linha)}>
      <Text id={titulo} className={c.titulo}>
        Para revisar
      </Text>
    </ListaDoHoje>
  );
}
