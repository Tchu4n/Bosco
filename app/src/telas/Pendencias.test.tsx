import { MantineProvider } from '@mantine/core';
import { renderToStaticMarkup } from 'react-dom/server';
import { describe, expect, it, vi } from 'vitest';

import type { LinhaDePendencia_Serialize as Linha, Pendencias_Serialize } from '../bindings';
import { Pendencias } from './Pendencias';
import { PendenciasContexto, type Pendente } from './PendenciasContexto';
import { paginaExemplo, semPendencias } from './pendencias-exemplo';

// As peças da página sem navegador; o que se clica está em tests/pendencias.spec.ts.
const html = (pendencias: Pendencias_Serialize, hoje = '2027-01-11', semPlano = false) =>
  renderToStaticMarkup(
    <MantineProvider>
      <PendenciasContexto value={{ pendencias, hoje } as Pendente}>
        <Pendencias semPlano={semPlano} aoMontarPlano={vi.fn()} aoNavegar={vi.fn()} aoDesfazer={vi.fn()} aoRefazer={vi.fn()} />
      </PendenciasContexto>
    </MantineProvider>,
  );
/** O que se lê, sem as marcas. */
const texto = (marcas: string) => marcas.replace(/<style[^>]*>.*?<\/style>/gs, '').replace(/<[^>]+>/g, '|').replace(/\s*\|[\s|]*/g, '|');

const aulas = paginaExemplo.categorias;
const linha = (id: number, nome: string, tipo: Linha['lembrete']['tipo'], vez: string, e: Partial<Linha> = {}, referencia = ''): Linha => ({
  id,
  lembrete: { texto: nome, referencia, materia: null, criado: vez, tipo, apagado: null },
  materia: null,
  vez,
  estado: 'Aberta',
  aberta_ha: 0,
  ...e,
});
const so = (parte: Partial<Pendencias_Serialize>): Pendencias_Serialize => ({ ...semPendencias, categorias: aulas, ...parte });
const tarefa = (categoria: number, desde: string, repete: 'Nao' | 'TodaSemana' = 'Nao') => ({ Tarefa: { categoria, desde, repete, ate: null } });

describe('Pendências: as pílulas', () => {
  it('a semana, as pendências e o que é para hoje, como o núcleo conta', () => {
    const lido = texto(html(so({ semana: { numero: 2, total: 34 }, abertas: 9, para_hoje: 2 })));
    for (const pilula of ['Semana 2 de 34', '9 pendências', '2 para hoje']) expect(lido).toContain(`|${pilula}|`);
  });

  it('no singular, e fora do plano sem a da semana', () => {
    const lido = texto(html(so({ semana: null, abertas: 1, para_hoje: 0 })));
    expect(lido).toContain('|1 pendência|');
    expect(lido).toContain('|0 para hoje|');
    expect(lido).not.toContain('Semana 2');
  });
});

describe('Pendências: o filtro Questão', () => {
  it('mostra o número do núcleo, e não o de linhas', () => {
    expect(texto(html(so({ questoes: paginaExemplo.questoes, questoes_abertas: 7 })))).toContain('|Questão · 7|');
  });
});

describe('Pendências: os cartões', () => {
  const CARTOES = ['Para hoje', 'Questões para refazer', 'Esta semana', 'Com prazo longo'];
  /** Os cartões na ordem em que aparecem (o título é um `h2`). */
  const titulos = (marcas: string) => Array.from(marcas.matchAll(/<h2[^>]*>(.*?)<\/h2>/g), ([, miolo]) => texto(miolo).replaceAll('|', ''));

  it('os quatro, na ordem', () => {
    expect(titulos(html(paginaExemplo))).toEqual(CARTOES);
  });

  it('o vazio não aparece', () => {
    expect(titulos(html(so({ questoes: paginaExemplo.questoes, longo: paginaExemplo.longo })))).toEqual(['Questões para refazer', 'Com prazo longo']);
  });

  it('as linhas vêm na ordem do núcleo, sem reordenar', () => {
    const fora = [linha(1, 'Vence depois', tarefa(1, '2027-03-09'), '2027-03-09'), linha(2, 'Vence antes', tarefa(1, '2027-02-01'), '2027-02-01')];
    const lido = texto(html(so({ longo: fora })));
    expect(lido.indexOf('Vence depois')).toBeLessThan(lido.indexOf('Vence antes'));
  });

  it('Encerrados vem fechado, com a contagem', () => {
    const marcas = html(paginaExemplo);
    expect(texto(marcas)).toContain('Encerrados · 2');
    expect(marcas).toContain('aria-expanded="false"');
    expect(marcas).not.toContain('Isolada de quinta');
  });
});

describe('Pendências: os detalhes, palavra por palavra', () => {
  it('a questão', () => {
    const q = linha(3, 'Questão 12', 'Questao', '2027-01-11', { aberta_ha: 3 }, 'PDF, página 4');
    expect(texto(html(so({ questoes: [q] })))).toContain('|Questão · PDF, página 4 · aberta há 3 dias|');
  });

  it('a que se repete toda semana', () => {
    const l = linha(7, 'Isolada de humanas', tarefa(3, '2027-01-08', 'TodaSemana'), '2027-01-08');
    expect(texto(html(so({ esta_semana: [l] }), '2027-01-06'))).toContain('|Isolada · até sex 8 · toda sexta|');
  });

  it('a vencida', () => {
    const l = linha(1, 'Faltou aula', tarefa(1, '2027-01-09'), '2027-01-09', { estado: 'Venceu', aberta_ha: 9 });
    expect(texto(html(so({ hoje: [l] })))).toContain('|Aula · venceu sáb 9 · aberta há 9 dias|');
  });

  it('aberta hoje, aberta há 1 dia, e o ano quando é outro', () => {
    const lido = texto(html(paginaExemplo));
    expect(lido).toContain('|Questão · aberta hoje|');
    expect(lido).toContain('|Questão · aberta há 1 dia|');
    expect(lido).toContain('|Isolada · caderno azul · até sáb 5 fev 2028 · aberta há 1 dia|');
  });
});

describe('Pendências: vazia e sem plano', () => {
  it('sem nada: "Nada pendente" com + Lembrete, e o "?"', () => {
    const marcas = html(so({ semana: { numero: 2, total: 34 } }));
    expect(texto(marcas)).toContain('|Nada pendente|');
    expect(marcas).toContain('O que dá para fazer aqui');
  });

  it('sem plano: o mesmo quadro, com o botão que leva a montar o plano, sem "?" e sem + Lembrete', () => {
    const marcas = html({ ...semPendencias, tem_plano: false }, '2027-01-11', true);
    for (const t of ['Plano ainda não criado', 'Nada pendente', 'Montar o plano']) expect(texto(marcas)).toContain(`|${t}|`);
    expect(texto(marcas)).not.toContain('|Lembrete|');
    expect(marcas).not.toContain('O que dá para fazer aqui');
  });
});
