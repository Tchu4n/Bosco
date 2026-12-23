import { describe, expect, it, vi } from 'vitest';

import type { Semana_Serialize } from '../bindings';
import { criarSemana, fraseDaRecusa, pilulasDaSemana } from './semana-do-banco';
import { semanaExemplo } from './semana-exemplo';

// Um plano de quatro semanas com a reta final na terceira: o núcleo dá N, M e K de cada uma.
const semanasDoPlano: Semana_Serialize[] = [
  { ...semanaExemplo, segunda: '2027-01-04', numero: 1, total: 2, evento: 'RetaFinal', semanas_ate_evento: 2, anterior: false, seguinte: true },
  { ...semanaExemplo, segunda: '2027-01-11', numero: 2, total: 2, evento: 'RetaFinal', semanas_ate_evento: 1, anterior: true, seguinte: true },
  { ...semanaExemplo, segunda: '2027-01-18', numero: 3, total: 4, evento: 'DataLimite', semanas_ate_evento: 1, anterior: true, seguinte: true },
  { ...semanaExemplo, segunda: '2027-01-25', numero: 4, total: 4, evento: 'DataLimite', semanas_ate_evento: 0, anterior: true, seguinte: false },
];

/** O falso do núcleo: `semana(dia)` devolve a semana do plano que contém o dia. */
function falso(semanas = semanasDoPlano) {
  let versao = '1';
  const c = {
    semana: vi.fn(async (dia: string) => {
      const s = semanas.findLast((x) => x.segunda <= dia) ?? semanas[0];
      return s;
    }),
    versaoDados: vi.fn(async () => versao),
    desfazer: vi.fn(async () => true),
    refazer: vi.fn(async () => true),
  };
  return { c, gravarFora: () => (versao = String(Number(versao) + 1)) };
}
const relogio = () => new Date(2027, 0, 12, 9, 30); // terça, 12 de janeiro

describe('fraseDaRecusa', () => {
  it('traduz os três códigos da Semana', () => {
    expect(fraseDaRecusa('dia_passado')).toBe('Esse dia já passou: o passado não muda.');
    expect(fraseDaRecusa('bloco_ja_comecou')).toBe('Esse bloco já começou: escolha um bloco que ainda não começou.');
    expect(fraseDaRecusa('dia_nao_trocavel')).toBe('Esse dia não pode ser trocado.');
  });
  it('traduz também as recusas que a janela "Aplicar a troca" recebe', () => {
    expect(fraseDaRecusa('materia_inexistente')).toBe('Essa matéria não existe mais: feche a janela e escolha de novo.');
    expect(fraseDaRecusa('bloco_inexistente')).toBe('Esse bloco não existe mais na grade: feche a janela e escolha de novo.');
    expect(fraseDaRecusa('dia_fora_do_plano')).toBe('Esse dia está fora do plano.');
  });
  it('uma falha que não é código conhecido vira o pedido para tentar de novo', () => {
    expect(fraseDaRecusa('database is locked')).toBe('Não deu para gravar. Tente de novo.');
  });
});

describe('pilulasDaSemana', () => {
  it('mostra N de M, a segunda e o domingo, e as semanas até o evento da semana mostrada', () => {
    expect(pilulasDaSemana(semanaExemplo)).toEqual(['Semana 2 de 34', '11 a 17 de janeiro', '33 semanas até a reta final']);
  });
  it('no ramo da data limite, e no singular', () => {
    expect(pilulasDaSemana(semanasDoPlano[2])[2]).toBe('1 semana até a data limite');
    expect(pilulasDaSemana(semanasDoPlano[3])[2]).toBe('0 semanas até a data limite');
  });
  it('a semana que vira o mês leva os dois meses', () => {
    expect(pilulasDaSemana({ ...semanaExemplo, segunda: '2027-01-25' })[1]).toBe('25 a 31 de janeiro');
    expect(pilulasDaSemana({ ...semanaExemplo, segunda: '2026-12-28' })[1]).toBe('28 de dezembro a 3 de janeiro');
  });
});

describe('criarSemana', () => {
  it('abre na semana de hoje, lida na primeira consulta', async () => {
    const { c } = falso();
    const loja = criarSemana(c, relogio);
    await loja.consultar();
    expect(c.semana).toHaveBeenCalledWith('2027-01-12', '2027-01-12T09:30:00');
    expect(loja.estado().semana?.segunda).toBe('2027-01-11');
  });

  it('as setas pedem a semana vizinha, e não andam para fora do plano', async () => {
    const { c } = falso();
    const loja = criarSemana(c, relogio);
    await loja.consultar();
    await loja.ir(1);
    expect(c.semana).toHaveBeenLastCalledWith('2027-01-18', expect.any(String));
    await loja.ir(-1);
    await loja.ir(-1);
    expect(c.semana).toHaveBeenLastCalledWith('2027-01-04', expect.any(String));
    const chamadas = c.semana.mock.calls.length;
    await loja.ir(-1); // a primeira semana não tem anterior
    expect(c.semana).toHaveBeenCalledTimes(chamadas);
  });

  it('Esta semana volta para a de hoje', async () => {
    const { c } = falso();
    const loja = criarSemana(c, relogio);
    await loja.consultar();
    await loja.ir(1);
    await loja.ir(1);
    await loja.estaSemana();
    expect(c.semana).toHaveBeenLastCalledWith('2027-01-12', expect.any(String));
    expect(loja.estado().semana?.segunda).toBe('2027-01-11');
  });

  it('escolher um dia no Mês abre a semana desse dia e pede o foco no título "Semana N"', async () => {
    const { c } = falso();
    const loja = criarSemana(c, relogio);
    await loja.consultar();
    expect(loja.estado().focar).toBeFalsy();
    await loja.irPara('2027-01-27');
    expect(c.semana).toHaveBeenLastCalledWith('2027-01-27', expect.any(String));
    expect(loja.estado().semana?.numero).toBe(4);
    expect(loja.estado().focar).toBe(true);
  });

  it('só a escolha no Mês pede o foco; cada escolha pede de novo, e as outras leituras não', async () => {
    const { c } = falso();
    let agora = new Date(2027, 0, 12, 9, 30);
    const loja = criarSemana(c, () => agora);
    await loja.consultar();
    await loja.irPara('2027-01-20');
    // a segunda escolha recomeça o pedido: a tela vê o foco desligar e ligar de novo
    const vistos: (boolean | undefined)[] = [];
    const sair = loja.assinar(() => vistos.push(loja.estado().focar));
    await loja.irPara('2027-01-05');
    expect(vistos).toEqual([false, true]);
    sair();
    agora = new Date(2027, 0, 12, 9, 31);
    await loja.consultar(); // o minuto virou: relê sem pedir o foco
    expect(loja.estado().focar).toBe(false);
    await loja.irPara('2027-01-20');
    await loja.estaSemana(); // o botão "Esta semana": o foco fica no botão
    expect(loja.estado().focar).toBe(false);
    await loja.estaSemana(true); // o item Calendário do menu: a semana de hoje, com o foco no título
    expect(loja.estado().semana?.segunda).toBe('2027-01-11');
    expect(loja.estado().focar).toBe(true);
  });

  it('abrir a tela lê a semana uma vez: a consulta da montagem não repete a leitura a caminho', async () => {
    const { c } = falso();
    const loja = criarSemana(c, relogio);
    const abrir = loja.estaSemana(true); // o menu
    await loja.consultar(); // a montagem da tela, com a leitura do menu a caminho
    await abrir;
    expect(c.semana).toHaveBeenCalledTimes(1);
    expect(loja.estado().focar).toBe(true);
    await loja.consultar(); // nada mudou desde a leitura do menu
    expect(c.semana).toHaveBeenCalledTimes(1);
  });

  it('uma gravação de fora depois de a leitura do menu ver a versão ainda relê', async () => {
    const { c, gravarFora } = falso();
    const loja = criarSemana(c, relogio);
    await loja.estaSemana(true);
    gravarFora();
    await loja.consultar();
    expect(c.semana).toHaveBeenCalledTimes(2);
  });

  it('andando por todas as semanas do plano, N nunca passa de M', async () => {
    const { c } = falso();
    const loja = criarSemana(c, () => new Date(2027, 0, 4, 8));
    await loja.consultar();
    const vistas: string[] = [];
    for (;;) {
      const s = loja.estado().semana;
      if (!s) throw new Error('sem semana');
      vistas.push(pilulasDaSemana(s)[0]);
      expect(s.numero).toBeLessThanOrEqual(s.total);
      if (!s.seguinte) break;
      await loja.ir(1);
    }
    expect(vistas).toEqual(['Semana 1 de 2', 'Semana 2 de 2', 'Semana 3 de 4', 'Semana 4 de 4']);
  });

  it('o cartão "Semana reorganizada" não existe sem mudança nesta sessão', async () => {
    const { c } = falso();
    const loja = criarSemana(c, relogio);
    await loja.consultar();
    expect(loja.estado().cartao).toBeUndefined();
  });

  it('o desfazer do menu tira o cartão e relê a semana; o refazer não o traz de volta', async () => {
    const { c } = falso();
    const loja = criarSemana(c, relogio);
    await loja.consultar();
    await loja.reorganizada('Sábado virou folga na semana 2: Química foi adiada 1 semana.');
    expect(loja.estado().cartao).toBe('Sábado virou folga na semana 2: Química foi adiada 1 semana.');
    const leituras = c.semana.mock.calls.length;
    await loja.voltar('desfazer');
    expect(c.desfazer).toHaveBeenCalledTimes(1);
    expect(loja.estado().cartao).toBeUndefined();
    expect(c.semana.mock.calls.length).toBe(leituras + 1);
    await loja.voltar('refazer');
    expect(c.refazer).toHaveBeenCalledTimes(1);
    expect(loja.estado().cartao).toBeUndefined();
    expect(c.semana.mock.calls.length).toBe(leituras + 2);
  });

  it('tirarCartao tira o cartão', async () => {
    const { c } = falso();
    const loja = criarSemana(c, relogio);
    await loja.consultar();
    await loja.reorganizada('Sábado virou folga na semana 2: Química foi adiada 1 semana.');
    loja.tirarCartao();
    expect(loja.estado().cartao).toBeUndefined();
  });

  it('uma mudança vinda de fora (versao_dados) tira o cartão e relê a semana', async () => {
    const { c, gravarFora } = falso();
    const loja = criarSemana(c, relogio);
    await loja.consultar();
    await loja.reorganizada('Terça e quinta trocaram de lugar só nesta semana: Nenhuma matéria mudou de data.');
    const leituras = c.semana.mock.calls.length;
    await loja.consultar(); // nada mudou: nem relê, nem tira o cartão
    expect(c.semana.mock.calls.length).toBe(leituras);
    expect(loja.estado().cartao).toBeDefined();
    gravarFora();
    await loja.consultar();
    expect(loja.estado().cartao).toBeUndefined();
    expect(c.semana.mock.calls.length).toBe(leituras + 1);
  });

  it('relê a mesma semana quando o minuto (e a data) muda', async () => {
    const { c } = falso();
    let agora = new Date(2027, 0, 12, 23, 59);
    const loja = criarSemana(c, () => agora);
    await loja.consultar();
    await loja.ir(1);
    agora = new Date(2027, 0, 13, 0, 0);
    await loja.consultar();
    expect(c.semana).toHaveBeenLastCalledWith('2027-01-18', '2027-01-13T00:00:00');
  });

  it('uma resposta atrasada não volta a semana, e dois cliques rápidos andam duas semanas', async () => {
    const { c } = falso();
    const loja = criarSemana(c, relogio);
    await loja.consultar();
    // a primeira resposta (a semana de 18) chega por último
    let soltar: () => void = () => undefined;
    const real = c.semana.getMockImplementation();
    c.semana.mockImplementationOnce(
      (dia: string) =>
        new Promise((ok) => {
          soltar = () => void real?.(dia).then(ok);
        }),
    );
    const primeiro = loja.ir(1);
    const segundo = loja.ir(1);
    await segundo;
    expect(c.semana).toHaveBeenLastCalledWith('2027-01-25', expect.any(String));
    expect(loja.estado().semana?.segunda).toBe('2027-01-25');
    soltar();
    await primeiro;
    expect(loja.estado().semana?.segunda).toBe('2027-01-25');
    expect(loja.estado().dia).toBe('2027-01-25');
  });

  it('a falha de leitura fica no aviso e some na leitura seguinte', async () => {
    const { c } = falso();
    c.semana.mockRejectedValueOnce(new Error('banco travado'));
    const loja = criarSemana(c, relogio);
    await loja.consultar();
    expect(loja.estado().erro).toBe('banco travado');
    await loja.estaSemana();
    expect(loja.estado().erro).toBeUndefined();
  });
});

describe('a edição da célula (D6, D7)', () => {
  const montar = () => {
    const f = falso([semanaExemplo]);
    return { ...f, loja: criarSemana(f.c, relogio) };
  };
  const quimica = { nome: 'Química', icone: 'flask', cor: 'materia/qui' };
  const fisica = { nome: 'Física', icone: 'atom', cor: 'materia/fis' };

  it('a versão dos dados lida fica no estado: a janela relê as opções quando ela muda', async () => {
    const { loja, gravarFora } = montar();
    await loja.consultar();
    expect(loja.estado().versao).toBe('1');
    gravarFora();
    await loja.consultar();
    expect(loja.estado().versao).toBe('2');
  });

  it('clicar abre o menu da célula; escolher outra matéria fecha o menu e abre "Aplicar a troca" com o lápis', async () => {
    const { loja } = montar();
    await loja.consultar();
    loja.abrirMenu('2027-01-12', 1);
    expect(loja.estado().menu).toEqual({ dia: '2027-01-12', bloco: 1 });
    loja.escolher({ Materia: 2 });
    expect(loja.estado().menu).toBeUndefined();
    expect(loja.estado().troca).toEqual({
      chave: '2027-01-12:1',
      troca: { Celula: { dia: '2027-01-12', bloco: 1, conteudo: { Materia: 2 } } },
      de: quimica,
      para: fisica,
      bloco: 'Tarde',
      deTempoLivre: false,
    });
  });

  it('escolher o que a célula já tem só fecha o menu', async () => {
    const { loja } = montar();
    await loja.consultar();
    loja.abrirMenu('2027-01-12', 1);
    loja.escolher({ Materia: 3 });
    expect(loja.estado().menu).toBeUndefined();
    expect(loja.estado().troca).toBeUndefined();
  });

  it('Revisão, Simulado, Livre e atividade fixa viram pílulas neutras; o bloco de matéria sem tarefa é tempo livre', async () => {
    const s = { ...semanaExemplo, dias: semanaExemplo.dias.map((d) => (d.dia === '2027-01-15' ? { ...d, celulas: d.celulas.map((x) => (x.bloco === 2 ? { ...x, conteudo: { Materia: 1 } } : x)) } : d)) };
    const f = falso([s]);
    const loja = criarSemana(f.c, relogio);
    await loja.consultar();
    loja.abrirMenu('2027-01-15', 2);
    loja.escolher('Livre');
    expect(loja.estado().troca).toMatchObject({ de: { nome: 'Matemática' }, para: { nome: 'Livre', icone: '', cor: '' }, bloco: 'Noite', deTempoLivre: true });
    loja.fecharTroca();
    loja.abrirMenu('2027-01-13', 1);
    loja.escolher({ AtividadeFixa: 'Treinamento ENEM 3' });
    expect(loja.estado().troca).toMatchObject({ de: { nome: 'Revisão', icone: '', cor: '' }, para: { nome: 'Treinamento ENEM 3' }, deTempoLivre: false });
  });

  it('Cancelar, Esc e o X fecham sem gravar: o lápis sai e o foco volta à célula', async () => {
    const { loja, c } = montar();
    await loja.consultar();
    loja.abrirMenu('2027-01-12', 1);
    loja.escolher({ Materia: 2 });
    const leituras = c.semana.mock.calls.length;
    loja.fecharTroca();
    expect(loja.estado().troca).toBeUndefined();
    expect(loja.estado().focarCelula).toBe('2027-01-12:1');
    expect(loja.estado().cartao).toBeUndefined();
    expect(c.semana.mock.calls.length).toBe(leituras);
    loja.abrirMenu('2027-01-12', 1); // abrir de novo zera o pedido, para o próximo fechar focar outra vez
    expect(loja.estado().focarCelula).toBeUndefined();
  });

  it('depois de aplicar: a janela fecha, o cartão aparece, a semana é relida e o foco volta à célula', async () => {
    const { loja, c } = montar();
    await loja.consultar();
    loja.abrirMenu('2027-01-12', 1);
    loja.escolher({ Materia: 2 });
    const leituras = c.semana.mock.calls.length;
    const texto = 'Terça à tarde virou Física só nesta semana: Química foi adiada 1 semana; Física adianta 1 bloco.';
    await loja.reorganizada(texto);
    expect(loja.estado().troca).toBeUndefined();
    expect(loja.estado().cartao).toBe(texto);
    expect(loja.estado().focarCelula).toBe('2027-01-12:1');
    expect(c.semana.mock.calls.length).toBe(leituras + 1);
    await loja.voltar('desfazer'); // Desfazer o tira
    expect(loja.estado().cartao).toBeUndefined();
  });
});
