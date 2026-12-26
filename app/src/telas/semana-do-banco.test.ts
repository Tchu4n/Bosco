import { describe, expect, it, vi } from 'vitest';

import type { Efeito_Serialize, Semana_Serialize } from '../bindings';
import { aplicar } from './modais/aplicar-a-troca';
import { alvoDoFoco, criarSemana, fraseDaRecusa, pilulasDaSemana } from './semana-do-banco';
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
    mudarSemana: vi.fn(async (): Promise<Efeito_Serialize[]> => []),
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
    expect(fraseDaRecusa('toString')).toBe('Não deu para gravar. Tente de novo.'); // nome que todo objeto herda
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

  it('a semana entra pelo lado para onde a pessoa andou; ao abrir, ao reler e ao chegar de outra tela, por nenhum', async () => {
    const { c } = falso();
    const loja = criarSemana(c, relogio);
    await loja.consultar();
    expect(loja.estado().sentido).toBeUndefined();
    await loja.ir(1);
    expect(loja.estado().sentido).toBe('depois');
    await loja.ir(-1);
    expect(loja.estado().sentido).toBe('antes');
    await loja.ir(1);
    await loja.estaSemana(); // o botão, com a tela aberta
    expect(loja.estado().sentido).toBe('antes');
    // o menu monta a tela com a semana de antes: o lado sai já, senão ela deslizaria ao abrir
    const chegando = loja.estaSemana(true);
    expect(loja.estado().sentido).toBeUndefined();
    await chegando;
    await loja.irPara('2027-01-20');
    expect(loja.estado().sentido).toBeUndefined();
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
  // a sexta à noite com Matemática e sem tarefa: tempo livre, ou a fila que acabou
  const comMateriaSemTarefa = (tempo_livre: boolean): Semana_Serialize => ({
    ...semanaExemplo,
    dias: semanaExemplo.dias.map((d) => (d.dia === '2027-01-15' ? { ...d, celulas: d.celulas.map((x) => (x.bloco === 2 ? { ...x, conteudo: { Materia: 1 }, tempo_livre } : x)) } : d)),
  });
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

  it('escolher o que a célula já tem também abre a janela; aplicar sem efeito diz "Nada a fazer" e ela fica aberta', async () => {
    const { loja } = montar();
    await loja.consultar();
    loja.abrirMenu('2027-01-12', 1);
    loja.escolher({ Materia: 3 });
    expect(loja.estado().menu).toBeUndefined();
    const aberta = loja.estado().troca;
    expect(aberta).toMatchObject({ chave: '2027-01-12:1', de: quimica, para: quimica });
    if (!aberta) return;
    const mudarSemana = vi.fn(() => Promise.reject(new Error('lote_vazio')));
    expect(await aplicar({ mudarSemana }, aberta.troca, 'SoEstaSemana', '2027-01-12T09:30:00')).toEqual({ tipo: 'nada', frase: 'Nada a fazer: a semana já está assim.' });
    expect(loja.estado().troca).toBe(aberta);
  });

  it('a matéria sem tarefa só é tempo livre se o núcleo diz: a fila que acabou não é', async () => {
    const f = falso([comMateriaSemTarefa(false)]);
    const loja = criarSemana(f.c, relogio);
    await loja.consultar();
    loja.abrirMenu('2027-01-15', 2);
    loja.escolher('Livre');
    expect(loja.estado().troca?.deTempoLivre).toBe(false);
  });

  it('com a janela aberta, desfazer e refazer não fazem nada; depois de fechar, voltam a valer', async () => {
    const { loja, c } = montar();
    await loja.consultar();
    await loja.reorganizada('Terça à tarde virou Física só nesta semana: Nenhuma matéria mudou de data.');
    loja.abrirMenu('2027-01-12', 1);
    loja.escolher({ Materia: 2 });
    const antes = loja.estado();
    await loja.voltar('desfazer');
    await loja.voltar('refazer');
    expect(c.desfazer).not.toHaveBeenCalled();
    expect(c.refazer).not.toHaveBeenCalled();
    expect(loja.estado()).toBe(antes);
    loja.fecharTroca();
    await loja.voltar('desfazer');
    expect(c.desfazer).toHaveBeenCalledTimes(1);
  });

  it('o pedido de foco na célula é limpo depois de usado', async () => {
    const { loja } = montar();
    await loja.consultar();
    loja.abrirMenu('2027-01-12', 1);
    loja.escolher({ Materia: 2 });
    loja.fecharTroca();
    expect(loja.estado().focarCelula).toBe('2027-01-12:1');
    loja.focou();
    expect(loja.estado().focarCelula).toBeUndefined();
  });

  it('trocar de semana limpa o menu e o pedido de foco; o minuto que vira na mesma semana, não', async () => {
    const f = falso();
    let agora = new Date(2027, 0, 12, 9, 30);
    const loja = criarSemana(f.c, () => agora);
    await loja.consultar();
    loja.abrirMenu('2027-01-12', 1);
    loja.escolher({ Materia: 2 });
    loja.fecharTroca();
    agora = new Date(2027, 0, 12, 9, 31);
    await loja.consultar();
    expect(loja.estado().focarCelula).toBe('2027-01-12:1');
    await loja.ir(1);
    expect(loja.estado().focarCelula).toBeUndefined();
    await loja.ir(-1);
    loja.abrirMenu('2027-01-12', 1);
    agora = new Date(2027, 0, 12, 9, 32);
    await loja.consultar();
    expect(loja.estado().menu).toEqual({ dia: '2027-01-12', bloco: 1 });
    await loja.ir(1);
    expect(loja.estado().menu).toBeUndefined();
  });

  it('o foco vai para a célula; se ela não está mais na tela, para o título', () => {
    const celula = {} as HTMLElement;
    const titulo = {} as HTMLElement;
    const raiz = (achado: HTMLElement | null) => ({ querySelector: vi.fn(() => achado) });
    const com = raiz(celula);
    expect(alvoDoFoco('2027-01-12:1', titulo, com)).toBe(celula);
    expect(com.querySelector).toHaveBeenCalledWith('[data-celula="2027-01-12:1"]');
    expect(alvoDoFoco('2027-01-12:1', titulo, raiz(null))).toBe(titulo);
  });

  it('uma falha ao ler versao_dados depois de aplicar não segura a janela, o cartão nem a releitura, e o erro aparece', async () => {
    const { loja, c, gravarFora } = montar();
    await loja.consultar();
    loja.abrirMenu('2027-01-12', 1);
    loja.escolher({ Materia: 2 });
    const leituras = c.semana.mock.calls.length;
    c.versaoDados.mockRejectedValueOnce(new Error('banco travado'));
    await loja.reorganizada('Terça à tarde virou Física só nesta semana: Nenhuma matéria mudou de data.');
    expect(loja.estado().troca).toBeUndefined();
    expect(loja.estado().cartao).toBeDefined();
    expect(c.semana.mock.calls.length).toBe(leituras + 1);
    expect(loja.estado().erro).toBe('banco travado');
    // o cartão continua saindo quando outra conexão grava
    await loja.consultar();
    expect(loja.estado().cartao).toBeDefined();
    gravarFora();
    await loja.consultar();
    expect(loja.estado().cartao).toBeUndefined();
  });

  it('se a releitura também falha, a consulta seguinte relê a semana', async () => {
    const { loja, c } = montar();
    await loja.consultar();
    const leituras = c.semana.mock.calls.length;
    c.versaoDados.mockRejectedValueOnce(new Error('banco travado')).mockRejectedValueOnce(new Error('banco travado'));
    await loja.reorganizada('Terça à tarde virou Física só nesta semana: Nenhuma matéria mudou de data.');
    expect(loja.estado().erro).toBe('banco travado');
    await loja.consultar();
    expect(c.semana.mock.calls.length).toBe(leituras + 1);
    expect(loja.estado().cartao).toBeDefined();
  });

  it('se só a leitura da semana falha depois de aplicar, a consulta seguinte relê e o erro sai', async () => {
    const { loja, c } = montar();
    await loja.consultar();
    const leituras = c.semana.mock.calls.length;
    c.semana.mockRejectedValueOnce(new Error('banco travado'));
    await loja.reorganizada('Terça à tarde virou Física só nesta semana: Nenhuma matéria mudou de data.');
    expect(loja.estado().erro).toBe('banco travado');
    await loja.consultar(); // a mesma versão e o mesmo minuto
    expect(c.semana.mock.calls.length).toBe(leituras + 2);
    expect(loja.estado().erro).toBeUndefined();
    await loja.consultar(); // já leu: não repete
    expect(c.semana.mock.calls.length).toBe(leituras + 2);
  });

  it('Revisão, Simulado, Livre e atividade fixa viram pílulas neutras; o tempo livre vem do núcleo', async () => {
    const s = comMateriaSemTarefa(true);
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

describe('a célula de um dia com outros blocos', () => {
  it('a janela "Aplicar a troca" leva o nome do bloco daquele dia', async () => {
    const dias = semanaExemplo.dias.map((d) => (d.dia === '2027-01-14' ? { ...d, blocos: [d.blocos[0], d.blocos[2]], celulas: d.celulas.slice(0, 2) } : d));
    const loja = criarSemana(falso([{ ...semanaExemplo, dias }]).c, relogio);
    await loja.estaSemana();
    loja.abrirMenu('2027-01-14', 1);
    loja.escolher({ Materia: 2 });
    expect(loja.estado().troca).toMatchObject({ troca: { Celula: { dia: '2027-01-14', bloco: 1 } }, bloco: 'Noite' });
  });
});

describe('o tipo do dia e a troca de dias (D3, D4)', () => {
  const quimica: Efeito_Serialize = { materia: 3, nome: 'Química', dias: 7, blocos: 0, termina: '2027-09-01', passa_do_limite: false, passa_do_evento: false, apertada: true, perde: true };
  const montar = async () => {
    const f = falso([semanaExemplo]);
    const loja = criarSemana(f.c, relogio);
    await loja.consultar();
    return { ...f, loja };
  };

  it('escolher o tipo grava na hora, sem janela, e devolve o cartão e o toast', async () => {
    const { loja, c } = await montar();
    c.mudarSemana.mockResolvedValueOnce([quimica]);
    loja.abrirMenuDoDia('2027-01-16', 'tipo');
    expect(loja.estado().menu).toEqual({ dia: '2027-01-16', doDia: 'tipo' });
    const textos = await loja.mudarTipo('Simulado');
    expect(c.mudarSemana).toHaveBeenCalledWith({ TipoDoDia: { dia: '2027-01-16', tipo: 'Simulado' } }, '2027-01-12T09:30:00');
    expect(textos).toEqual({ cartao: 'Sábado virou simulado na semana 2: Química foi adiada 1 semana.', toast: 'Sábado virou simulado' });
    expect(loja.estado().menu).toBeUndefined();
    expect(loja.estado().troca).toBeUndefined();
  });

  it('o cartão diz o ano quando a matéria termina em outro ano (o hoje é o do relógio da loja)', async () => {
    const cartaoEm = async (ano: number) => {
      const f = falso([semanaExemplo]);
      const loja = criarSemana(f.c, () => new Date(ano, 0, 12, 9, 30));
      await loja.consultar();
      f.c.mudarSemana.mockResolvedValueOnce([{ ...quimica, termina: '2041-01-14', passa_do_evento: true }]);
      loja.abrirMenuDoDia('2027-01-16', 'tipo');
      return (await loja.mudarTipo('Folga'))?.cartao;
    };
    expect(await cartaoEm(2040)).toContain('Química termina 14 jan 2041, depois');
    expect(await cartaoEm(2041)).toContain('Química termina 14 jan, depois');
  });

  it('o clique duplo grava uma vez só', async () => {
    const { loja, c } = await montar();
    loja.abrirMenuDoDia('2027-01-16', 'tipo');
    const [primeiro, segundo] = await Promise.all([loja.mudarTipo('Folga'), loja.mudarTipo('Folga')]);
    expect(c.mudarSemana).toHaveBeenCalledTimes(1);
    expect(primeiro?.toast).toBe('Sábado virou folga');
    expect(segundo).toBeUndefined();
  });

  it('o tipo que o dia já tem (lote_vazio) só fecha o menu, sem toast e sem erro', async () => {
    const { loja, c } = await montar();
    c.mudarSemana.mockRejectedValueOnce('lote_vazio');
    loja.abrirMenuDoDia('2027-01-16', 'tipo');
    expect(await loja.mudarTipo('Simulado')).toBeUndefined();
    expect(loja.estado()).toMatchObject({ menu: undefined });
    expect(loja.estado().erro).toBeUndefined();
    expect(loja.estado().toast).toBeUndefined();
  });

  it('a recusa e a falha do banco aparecem, e nada mais muda', async () => {
    const { loja, c } = await montar();
    const semana = loja.estado().semana;
    for (const [codigo, frase] of [
      ['dia_passado', 'Esse dia já passou: o passado não muda.'],
      ['database is locked', 'Não deu para gravar. Tente de novo.'],
    ]) {
      c.mudarSemana.mockRejectedValueOnce(codigo);
      loja.abrirMenuDoDia('2027-01-16', 'tipo');
      expect(await loja.mudarTipo('Folga')).toBeUndefined();
      expect(loja.estado().erro).toBe(frase);
      expect(loja.estado().semana).toBe(semana);
      expect(loja.estado().cartao).toBeUndefined();
    }
  });

  it('trocar terça com quinta abre a janela para os dois dias; sobre o próprio dia, nada', async () => {
    const { loja } = await montar();
    loja.abrirMenuDoDia('2027-01-12', 'troca');
    loja.trocarDias('2027-01-12', '2027-01-14');
    expect(loja.estado().menu).toBeUndefined();
    expect(loja.estado().troca).toEqual({ chave: '2027-01-12:troca', troca: { Dias: { a: '2027-01-12', b: '2027-01-14' } } });
    loja.fecharTroca();
    expect(loja.estado().focarCelula).toBe('2027-01-12:troca');
    loja.trocarDias('2027-01-12', '2027-01-12');
    expect(loja.estado().troca).toBeUndefined();
  });

  it('o toast entra com o cartão e sai em qualquer desfazer, em outra mudança e quando outra conexão grava', async () => {
    const { loja, gravarFora } = await montar();
    const aplicada = () => loja.reorganizada('Terça e quinta trocaram de lugar só nesta semana: Nenhuma matéria mudou de data.', 'Terça e quinta trocaram de lugar');
    await aplicada();
    expect(loja.estado().toast).toBe('Terça e quinta trocaram de lugar');
    await loja.voltar('desfazer');
    expect(loja.estado().toast).toBeUndefined();
    await aplicada();
    loja.trocarDias('2027-01-13', '2027-01-14'); // com a janela aberta o Desfazer não vale: o toast sai
    expect(loja.estado().toast).toBeUndefined();
    loja.fecharTroca();
    await aplicada();
    loja.abrirMenu('2027-01-12', 1);
    loja.escolher({ Materia: 2 });
    expect(loja.estado().toast).toBeUndefined();
    await aplicada();
    await loja.reorganizada('Terça à tarde virou Física só nesta semana: Nenhuma matéria mudou de data.'); // o Desfazer seria desta
    expect(loja.estado().toast).toBeUndefined();
    await aplicada();
    gravarFora();
    await loja.consultar();
    expect(loja.estado().toast).toBeUndefined();
  });

  it('o toast some no prazo, e quem volta à Semana pelo menu ou pelo Mês não o encontra (o último lote já pode ser outro)', async () => {
    const { loja } = await montar();
    const aplicada = () => loja.reorganizada('Sábado virou folga na semana 2: Nenhuma matéria mudou de data.', 'Sábado virou folga');
    await aplicada();
    loja.fecharToast();
    expect(loja.estado().toast).toBeUndefined();
    expect(loja.estado().cartao).toBeDefined();
    await aplicada();
    await loja.ir(1); // as setas não o tiram
    expect(loja.estado().toast).toBeDefined();
    await loja.estaSemana(true);
    expect(loja.estado().toast).toBeUndefined();
    await aplicada();
    await loja.irPara('2027-01-13');
    expect(loja.estado().toast).toBeUndefined();
  });

  it('os menus do dia e da célula nunca ficam abertos juntos; trocar de semana fecha o do dia, o minuto que vira não', async () => {
    const f = falso();
    let agora = new Date(2027, 0, 12, 9, 30);
    const loja = criarSemana(f.c, () => agora);
    await loja.consultar();
    loja.abrirMenu('2027-01-12', 1);
    loja.abrirMenuDoDia('2027-01-16', 'tipo');
    expect(loja.estado().menu).toEqual({ dia: '2027-01-16', doDia: 'tipo' });
    agora = new Date(2027, 0, 12, 9, 31);
    await loja.consultar();
    expect(loja.estado().menu).toEqual({ dia: '2027-01-16', doDia: 'tipo' });
    await loja.ir(1);
    expect(loja.estado().menu).toBeUndefined();
  });
});

describe('durante a gravação, o Desfazer não vale (seria de outra mudança)', () => {
  const CARTAO = 'Sábado virou folga na semana 2: Nenhuma matéria mudou de data.';
  const montar = async () => {
    const f = falso([semanaExemplo]);
    const loja = criarSemana(f.c, relogio);
    await loja.consultar();
    return { ...f, loja };
  };
  type Montado = Awaited<ReturnType<typeof montar>>;
  /** Uma resposta do núcleo que só chega quando o teste solta. */
  function presa<T>() {
    let soltar: (v: T) => void = () => undefined;
    let recusar: (e: unknown) => void = () => undefined;
    const resposta = new Promise<T>((ok, falha) => ([soltar, recusar] = [ok, falha]));
    return { resposta, soltar, recusar };
  }
  /** O que a tela faz ao escolher Folga no sábado. */
  const folga = async ({ loja }: Montado) => {
    loja.abrirMenuDoDia('2027-01-16', 'tipo');
    const textos = await loja.mudarTipo('Folga');
    if (textos) await loja.reorganizada(textos.cartao, textos.toast);
  };
  const nadaSeDesfaz = async ({ loja, c }: Montado) => {
    await loja.voltar('desfazer');
    await loja.voltar('refazer');
    expect(c.desfazer).not.toHaveBeenCalled();
    expect(c.refazer).not.toHaveBeenCalled();
  };
  const desfazVale = async ({ loja, c }: Montado) => {
    await loja.voltar('desfazer');
    expect(c.desfazer).toHaveBeenCalledTimes(1);
  };

  it('gravando o tipo do dia, até o cartão e o toast entrarem; depois o Desfazer vale', async () => {
    const m = await montar();
    const gravacao = presa<Efeito_Serialize[]>();
    const versao = presa<string>();
    m.c.mudarSemana.mockReturnValueOnce(gravacao.resposta);
    const escolha = folga(m);
    await nadaSeDesfaz(m);
    m.c.versaoDados.mockReturnValueOnce(versao.resposta); // a leitura entre a gravação e o cartão
    gravacao.soltar([]);
    await vi.waitFor(() => expect(m.c.versaoDados).toHaveLastReturnedWith(versao.resposta));
    await nadaSeDesfaz(m);
    expect(m.loja.estado().cartao).toBeUndefined();
    versao.soltar('1');
    await escolha;
    expect(m.loja.estado()).toMatchObject({ cartao: CARTAO, toast: 'Sábado virou folga' });
    await desfazVale(m);
  });

  it('o toast da mudança anterior some quando a gravação do tipo começa', async () => {
    const m = await montar();
    await m.loja.reorganizada('Terça e quinta trocaram de lugar só nesta semana: Nenhuma matéria mudou de data.', 'Terça e quinta trocaram de lugar');
    const gravacao = presa<Efeito_Serialize[]>();
    m.c.mudarSemana.mockReturnValueOnce(gravacao.resposta);
    const escolha = folga(m);
    expect(m.loja.estado().toast).toBeUndefined();
    gravacao.soltar([]);
    await escolha;
    expect(m.loja.estado().toast).toBe('Sábado virou folga');
  });

  it('gravando o tipo do dia, "Aplicar a troca" não abre (a gravação a fecharia sozinha)', async () => {
    const m = await montar();
    const gravacao = presa<Efeito_Serialize[]>();
    m.c.mudarSemana.mockReturnValueOnce(gravacao.resposta);
    const escolha = folga(m);
    m.loja.trocarDias('2027-01-12', '2027-01-14');
    expect(m.loja.estado().troca).toBeUndefined();
    m.loja.abrirMenu('2027-01-12', 1);
    m.loja.escolher({ Materia: 2 });
    expect(m.loja.estado().troca).toBeUndefined();
    gravacao.soltar([]);
    await escolha;
    m.loja.trocarDias('2027-01-12', '2027-01-14');
    expect(m.loja.estado().troca).toBeDefined();
  });

  it('depois de Aplicar, entre a janela fechar e o cartão entrar; o tipo do dia também espera', async () => {
    const m = await montar();
    m.loja.trocarDias('2027-01-12', '2027-01-14');
    const versao = presa<string>();
    m.c.versaoDados.mockReturnValueOnce(versao.resposta);
    const aplicada = m.loja.reorganizada('Terça e quinta trocaram de lugar só nesta semana: Nenhuma matéria mudou de data.', 'Terça e quinta trocaram de lugar');
    await nadaSeDesfaz(m);
    m.loja.abrirMenuDoDia('2027-01-16', 'tipo');
    expect(await m.loja.mudarTipo('Folga')).toBeUndefined();
    expect(m.c.mudarSemana).not.toHaveBeenCalled();
    versao.soltar('1');
    await aplicada;
    expect(m.loja.estado().toast).toBe('Terça e quinta trocaram de lugar');
    await desfazVale(m);
  });

  it.each(['dia_passado', 'lote_vazio', 'database is locked'])('a recusa, o "nada a fazer" e a falha liberam tudo de novo (%s)', async (codigo) => {
    const m = await montar();
    const gravacao = presa<Efeito_Serialize[]>();
    m.c.mudarSemana.mockReturnValueOnce(gravacao.resposta);
    const escolha = folga(m);
    await nadaSeDesfaz(m);
    gravacao.recusar(codigo);
    await escolha;
    await desfazVale(m);
    m.loja.trocarDias('2027-01-12', '2027-01-14');
    expect(m.loja.estado().troca).toBeDefined();
    m.loja.fecharTroca();
    await folga(m);
    expect(m.loja.estado().toast).toBe('Sábado virou folga');
  });

  it('a falha ao ler a versão depois de gravar também libera', async () => {
    const m = await montar();
    m.c.versaoDados.mockRejectedValueOnce(new Error('banco travado'));
    await folga(m);
    expect(m.loja.estado().cartao).toBe(CARTAO);
    await desfazVale(m);
  });
});

describe('criarSemana: "Estudar neste dia" (Plano 8)', () => {
  async function aberta() {
    const f = falso();
    const loja = criarSemana(f.c, relogio);
    await loja.consultar();
    loja.abrirMenuDoDia('2027-01-17', 'tipo');
    loja.abrirEstudar('2027-01-17');
    return { ...f, loja };
  }

  it('abrir fecha o menu; fechar devolve o foco ao nome do dia', async () => {
    const { loja } = await aberta();
    expect(loja.estado()).toMatchObject({ estudando: '2027-01-17', menu: undefined });
    loja.fecharEstudar();
    expect(loja.estado()).toMatchObject({ estudando: undefined, focarCelula: '2027-01-17:tipo' });
  });

  it('com a janela aberta, o Desfazer não age', async () => {
    const { loja, c } = await aberta();
    await loja.voltar('desfazer');
    expect(c.desfazer).not.toHaveBeenCalled();
  });

  it('a mudança gravada fecha a janela, com o foco no nome do dia, o cartão e o toast', async () => {
    const { loja } = await aberta();
    await loja.reorganizada('Nenhuma matéria muda de data.', '1 tarefa no domingo 17');
    expect(loja.estado()).toMatchObject({ estudando: undefined, focarCelula: '2027-01-17:tipo', cartao: 'Nenhuma matéria muda de data.', toast: '1 tarefa no domingo 17' });
  });

  it('com uma gravação a caminho, abrir não faz nada', async () => {
    const f = falso();
    const loja = criarSemana(f.c, relogio);
    await loja.consultar();
    loja.abrirMenuDoDia('2027-01-16', 'tipo');
    const gravando = loja.mudarTipo('Folga');
    loja.abrirEstudar('2027-01-17');
    expect(loja.estado().estudando).toBeUndefined();
    await gravando;
  });
});
