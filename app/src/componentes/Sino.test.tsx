import { MantineProvider } from '@mantine/core';
import { renderToStaticMarkup } from 'react-dom/server';
import { describe, expect, it, vi } from 'vitest';

import { PendenciasContexto, type Pendente } from '../telas/PendenciasContexto';
import { semPendencias } from '../telas/pendencias-exemplo';
import { Aviso, type DadosAviso } from './Aviso';
import { Sino } from './Sino';

const html = (valor?: Partial<Pendente>) =>
  renderToStaticMarkup(
    <MantineProvider>
      <PendenciasContexto value={valor && ({ hoje: '2027-01-11', aberto: false, ...valor } as Pendente)}>
        <Sino />
      </PendenciasContexto>
    </MantineProvider>,
  );

describe('Sino', () => {
  it('diz por extenso o que é para hoje, e só pulsa com número', () => {
    const cheio = html({ pendencias: { ...semPendencias, sino: { numero: 2, lembretes: 1, questoes: 3 } } });
    expect(cheio).toContain('aria-label="Notificações: 1 lembrete e 3 questões para hoje"');
    expect(cheio).not.toContain('data-quieto');
    const vazio = html({ pendencias: semPendencias });
    expect(vazio).toContain('aria-label="Notificações: nada para hoje"');
    expect(vazio).toContain('data-quieto');
  });

  it('sem provedor, fica quieto', () => {
    expect(html()).toContain('data-quieto');
    expect(html()).toContain('aria-label="Notificações: nada para hoje"');
  });
});

describe('Aviso', () => {
  const aviso = (dados: DadosAviso) =>
    renderToStaticMarkup(
      <MantineProvider>
        <Aviso aviso={dados} aoFechar={vi.fn()} />
      </MantineProvider>,
    );

  it('a ação entra no lugar do Desfazer, e a falha não tem botão', () => {
    expect(aviso({ texto: 'Feita', aoDesfazer: vi.fn() })).toContain('Desfazer');
    const comVer = aviso({ texto: '1 lembrete para hoje', acao: { rotulo: 'Ver', Icone: () => null, aoClicar: vi.fn() } as unknown as DadosAviso['acao'] });
    expect(comVer).toContain('Ver');
    expect(comVer).not.toContain('Desfazer');
    expect(aviso({ texto: 'Este lembrete mudou. Confira de novo.', falha: true })).not.toContain('<button');
  });
});
