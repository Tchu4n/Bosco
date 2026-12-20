import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

import { esperarAntesDeFechar, Gravador } from './gravador';

const ok = { erros: [], avisos: [], materias_com_erro: [] };

beforeEach(() => vi.useFakeTimers());
afterEach(() => vi.useRealTimers());

describe('Gravador', () => {
  it('junta várias mudanças numa gravação só, com a última', async () => {
    const gravar = vi.fn().mockResolvedValue(ok);
    const g = new Gravador<string>(gravar, vi.fn(), vi.fn(), 300);
    g.agendar('a');
    g.agendar('ab');
    g.agendar('abc');
    expect(gravar).not.toHaveBeenCalled();
    await vi.advanceTimersByTimeAsync(300);
    expect(gravar).toHaveBeenCalledTimes(1);
    expect(gravar).toHaveBeenCalledWith('abc');
  });

  it('descarregar grava na hora o que estava esperando e devolve a conferência', async () => {
    const gravar = vi.fn().mockResolvedValue({ erros: ['sem_materia'], avisos: [], materias_com_erro: [] });
    const g = new Gravador<string>(gravar, vi.fn(), vi.fn(), 300);
    g.agendar('x');
    expect(await g.descarregar()).toEqual({ erros: ['sem_materia'], avisos: [], materias_com_erro: [] });
    expect(gravar).toHaveBeenCalledTimes(1);
    await vi.advanceTimersByTimeAsync(1000);
    expect(gravar).toHaveBeenCalledTimes(1);
  });

  it('só a resposta da última gravação vai para a tela', async () => {
    const respostas: ((c: typeof ok) => void)[] = [];
    const enviados: string[] = [];
    const gravar = (r: string) => {
      enviados.push(r);
      return new Promise<typeof ok>((resolve) => respostas.push(resolve));
    };
    const aoConferir = vi.fn();
    const g = new Gravador<string>(gravar, aoConferir, vi.fn(), 300);
    g.agendar('1');
    void g.descarregar();
    g.agendar('2');
    void g.descarregar();
    await vi.advanceTimersByTimeAsync(0);
    respostas[0]({ erros: ['velho'], avisos: [], materias_com_erro: [] } as never);
    await vi.advanceTimersByTimeAsync(0);
    respostas[1](ok);
    await vi.advanceTimersByTimeAsync(0);
    expect(aoConferir).toHaveBeenCalledTimes(1);
    expect(aoConferir).toHaveBeenCalledWith(ok);
    expect(enviados).toEqual(['1', '2']);
  });

  it('as gravações saem em fila, nunca duas ao mesmo tempo', async () => {
    let emAndamento = 0;
    let maximo = 0;
    const gravar = vi.fn(async () => {
      emAndamento += 1;
      maximo = Math.max(maximo, emAndamento);
      await new Promise((r) => setTimeout(r, 50));
      emAndamento -= 1;
      return ok;
    });
    const g = new Gravador<string>(gravar, vi.fn(), vi.fn(), 300);
    g.agendar('1');
    const a = g.descarregar();
    g.agendar('2');
    const b = g.descarregar();
    await vi.advanceTimersByTimeAsync(200);
    await Promise.all([a, b]);
    expect(maximo).toBe(1);
  });

  it('depois de encerrar, nada é gravado: nem o que estava esperando, nem o que vier', async () => {
    const gravar = vi.fn().mockResolvedValue(ok);
    const g = new Gravador<string>(gravar, vi.fn(), vi.fn(), 300);
    g.agendar('atrasada');
    g.encerrar();
    g.agendar('outra');
    await vi.advanceTimersByTimeAsync(1000);
    await g.descarregar();
    expect(gravar).not.toHaveBeenCalled();
  });

  it('falha de gravação vai para aoFalhar e a próxima gravação segue', async () => {
    const gravar = vi.fn().mockRejectedValueOnce('io').mockResolvedValue(ok);
    const aoFalhar = vi.fn();
    const g = new Gravador<string>(gravar, vi.fn(), aoFalhar, 300);
    g.agendar('1');
    await g.descarregar();
    expect(aoFalhar).toHaveBeenCalledWith('io');
    g.agendar('2');
    await g.descarregar();
    expect(gravar).toHaveBeenCalledTimes(2);
  });

  it('na falha o valor volta a esperar e a próxima tentativa grava o mesmo valor', async () => {
    const gravar = vi.fn().mockRejectedValueOnce('io').mockResolvedValue(ok);
    const g = new Gravador<string>(gravar, vi.fn(), vi.fn(), 300);
    g.agendar('resposta');
    await g.descarregar();
    expect(await g.descarregar()).toEqual(ok);
    expect(gravar.mock.calls.map((c) => c[0])).toEqual(['resposta', 'resposta']);
  });

  it('na falha, um valor mais novo não é trocado pelo velho', async () => {
    let falhar: (e: unknown) => void = () => undefined;
    const gravar = vi
      .fn()
      .mockImplementationOnce(() => new Promise((_, rejeitar) => (falhar = rejeitar)))
      .mockResolvedValue(ok);
    const g = new Gravador<string>(gravar, vi.fn(), vi.fn(), 300);
    g.agendar('velha');
    void g.descarregar();
    await vi.advanceTimersByTimeAsync(0);
    g.agendar('nova');
    falhar('io');
    await g.descarregar();
    expect(gravar.mock.calls.map((c) => c[0])).toEqual(['velha', 'nova']);
  });
});

describe('Gravador, falha de uma gravação velha', () => {
  it('a velha que falha depois da nova entrar na fila não volta por cima dela', async () => {
    let falhar: (e: unknown) => void = () => undefined;
    const gravadas: string[] = [];
    const gravar = vi.fn((r: string) => {
      if (r === 'velha') return new Promise<typeof ok>((_, rejeitar) => (falhar = rejeitar));
      gravadas.push(r);
      return Promise.resolve(ok);
    });
    const g = new Gravador<string>(gravar, vi.fn(), vi.fn(), 300);
    g.agendar('velha');
    void g.descarregar(); // nº 1, em andamento
    await vi.advanceTimersByTimeAsync(0);
    g.agendar('nova');
    const segunda = g.descarregar(); // nº 2, na fila
    falhar('io'); // a nº 1 falha depois da nº 2 ter entrado
    await segunda;
    await g.descarregar(); // fechar, X ou blur: não pode haver nada velho esperando
    expect(gravadas).toEqual(['nova']);
    expect(gravar.mock.calls.map((c) => c[0])).toEqual(['velha', 'nova']);
  });
});

describe('esperarAntesDeFechar', () => {
  it('espera a gravação terminar antes de liberar', async () => {
    let fim: () => void = () => undefined;
    const liberou = vi.fn();
    void esperarAntesDeFechar(() => new Promise<void>((r) => (fim = r)), 1500).then(liberou);
    await vi.advanceTimersByTimeAsync(500);
    expect(liberou).not.toHaveBeenCalled();
    fim();
    await vi.advanceTimersByTimeAsync(0);
    expect(liberou).toHaveBeenCalled();
  });

  it('não prende a janela: passado o tempo máximo, libera', async () => {
    const liberou = vi.fn();
    void esperarAntesDeFechar(() => new Promise<void>(() => undefined), 1500).then(liberou);
    await vi.advanceTimersByTimeAsync(1499);
    expect(liberou).not.toHaveBeenCalled();
    await vi.advanceTimersByTimeAsync(2);
    expect(liberou).toHaveBeenCalled();
  });
});
