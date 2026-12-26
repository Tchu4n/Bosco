import { beforeEach, describe, expect, it, vi } from 'vitest';

import type { Configuracao_Serialize, DadosDoPlano_Serialize, EfeitoNaFila_Serialize, Historico_Serialize, Horarios_Serialize, MateriaId, Rotina_Serialize } from '../bindings';
import { criarConfiguracao } from './configuracao-do-banco';
import { configuracaoExemplo } from './configuracao-exemplo';
import { ONTEM } from './frases-da-fila';

/** O falso do núcleo: sem matéria pedida, a da tarefa atual (Química, 3). */
function falso() {
  let versao = '1';
  const c = {
    configuracao: vi.fn(async (materia: MateriaId | null): Promise<Configuracao_Serialize | null> => ({ ...configuracaoExemplo, materia: materia ?? 3 })),
    historico: vi.fn(async (): Promise<Historico_Serialize> => ({ linhas: [], tem_mais: false })),
    versaoDados: vi.fn(async () => versao),
    rotina: vi.fn(async (): Promise<Rotina_Serialize | null> => null),
    horarios: vi.fn(async (): Promise<Horarios_Serialize | null> => null),
    dadosDoPlano: vi.fn(async (): Promise<DadosDoPlano_Serialize | null> => null),
    mudarFila: vi.fn(async (): Promise<EfeitoNaFila_Serialize[]> => []),
    desfazerLote: vi.fn(async () => null),
    desfazer: vi.fn(async () => true),
    refazer: vi.fn(async () => true),
  };
  return { c, gravarFora: () => (versao = String(Number(versao) + 1)) };
}
let minuto = 30;
const relogio = () => new Date(2027, 0, 11, 9, minuto);
beforeEach(() => (minuto = 30));
const mover = { Mover: { assunto: 4, lugar: 'Comeco' as const } };

async function aberta() {
  const f = falso();
  const aoGravar = vi.fn(async () => undefined);
  const loja = criarConfiguracao(f.c, aoGravar, relogio);
  await loja.abrir();
  return { ...f, aoGravar, loja };
}

describe('criarConfiguracao', () => {
  it('abre na matéria que o núcleo escolhe, com 50 linhas do Histórico, e fica nela', async () => {
    const { c, loja, gravarFora } = await aberta();
    expect(c.configuracao).toHaveBeenCalledWith(null, '2027-01-11T09:30:00');
    expect(c.historico).toHaveBeenCalledWith(50, '2027-01-11T09:30:00');
    expect(loja.estado().config?.materia).toBe(3);
    gravarFora();
    await loja.consultar();
    expect(c.configuracao).toHaveBeenLastCalledWith(3, expect.any(String));
  });

  it('lê a rotina junto; a falha dela aparece sem esconder a fila', async () => {
    const { c, loja, gravarFora } = await aberta();
    expect(c.rotina).toHaveBeenCalledWith('2027-01-11T09:30:00');
    expect(loja.estado().rotina).toBeNull();
    c.rotina.mockRejectedValueOnce('Não deu para ler a rotina.');
    gravarFora();
    await loja.consultar();
    expect(loja.estado().erro).toBe('Não deu para ler a rotina.');
    expect(loja.estado().config?.materia).toBe(3);
  });

  it('lê os blocos e o plano junto, também quando outra conexão grava', async () => {
    const { c, loja, gravarFora } = await aberta();
    expect(loja.estado()).toMatchObject({ horarios: null, plano: null });
    const plano = { nome: 'ENEM', inicio: '2027-01-04', limite: '2027-11-07', reta_final: null, inicio_abre: false, limite_abre: true, reta_abre: true };
    c.dadosDoPlano.mockResolvedValue(plano);
    gravarFora();
    await loja.consultar();
    expect(loja.estado().plano).toEqual(plano);
    expect(c.horarios).toHaveBeenCalledTimes(2);
  });

  it('só relê quando a versão ou o minuto muda', async () => {
    const { c, loja, gravarFora } = await aberta();
    await loja.consultar();
    expect(c.configuracao).toHaveBeenCalledTimes(1);
    gravarFora();
    await loja.consultar();
    expect(c.configuracao).toHaveBeenCalledTimes(2);
  });

  it('trocar de matéria relê; abrir de novo volta à matéria do núcleo', async () => {
    const { c, loja } = await aberta();
    await loja.escolherMateria(2);
    expect(loja.estado().config?.materia).toBe(2);
    await loja.abrir();
    expect(c.configuracao).toHaveBeenLastCalledWith(null, expect.any(String));
    expect(loja.estado().config?.materia).toBe(3);
  });

  it('a resposta velha não vence a nova', async () => {
    const { c, loja } = await aberta();
    let soltar: () => void = () => undefined;
    c.configuracao.mockImplementationOnce(() => new Promise((ok) => (soltar = () => ok({ ...configuracaoExemplo, materia: 1 }))));
    const velha = loja.escolherMateria(1);
    await vi.waitFor(() => expect(c.configuracao).toHaveBeenCalledTimes(2));
    await loja.escolherMateria(2);
    soltar();
    await velha;
    expect(loja.estado().config?.materia).toBe(2);
  });

  it('o erro da leitura aparece e a lista anterior fica', async () => {
    const { c, loja } = await aberta();
    c.configuracao.mockRejectedValueOnce('Não deu para ler o plano.');
    await loja.escolherMateria(2);
    expect(loja.estado().erro).toBe('Não deu para ler o plano.');
    expect(loja.estado().config?.materia).toBe(3);
    await loja.consultar();
    expect(loja.estado()).toMatchObject({ erro: undefined, config: { materia: 2 } });
  });

  it('mudar grava, devolve o efeito e relê a fila, o Histórico e o Hoje', async () => {
    const { c, loja, aoGravar } = await aberta();
    await expect(loja.mudar(mover)).resolves.toEqual([]);
    expect(c.mudarFila).toHaveBeenCalledWith(mover, '2027-01-11T09:30:00');
    expect(c.configuracao).toHaveBeenCalledTimes(2);
    expect(c.historico).toHaveBeenCalledTimes(2);
    expect(aoGravar).toHaveBeenCalledTimes(1);
  });

  it('lote_vazio é nada a fazer; a recusa vira frase e sobrevive à releitura', async () => {
    const { c, loja } = await aberta();
    c.mudarFila.mockRejectedValueOnce('lote_vazio');
    await expect(loja.mudar(mover)).resolves.toBeUndefined();
    expect(loja.estado().erro).toBeUndefined();
    c.mudarFila.mockRejectedValueOnce('ontem_sem_resposta');
    await expect(loja.mudar(mover)).resolves.toBeUndefined();
    expect(loja.estado().erro).toBe(ONTEM);
    expect(c.configuracao).toHaveBeenCalledTimes(3);
  });

  it('o clique duplo grava uma vez só', async () => {
    const { c, loja } = await aberta();
    await Promise.all([loja.desfazerLote(7), loja.desfazerLote(7)]);
    expect(c.desfazerLote).toHaveBeenCalledTimes(1);
    expect(c.desfazerLote).toHaveBeenCalledWith(7, '2027-01-11T09:30:00');
  });

  it('desfazerLote e voltar releem tudo; a falha do Desfazer aparece', async () => {
    const { c, loja, aoGravar } = await aberta();
    c.desfazerLote.mockRejectedValueOnce('nao_desfaz');
    await loja.desfazerLote(7);
    expect(loja.estado().erro).toBe('Essa mudança não pode mais ser desfeita sozinha: confira o Histórico.');
    c.desfazer.mockRejectedValueOnce('travado');
    await loja.voltar('desfazer');
    expect(loja.estado().erro).toBe('Não deu para desfazer ou refazer: travado');
    await loja.voltar('refazer');
    expect(c.refazer).toHaveBeenCalledTimes(1);
    expect(loja.estado().erro).toBeUndefined();
    expect(aoGravar).toHaveBeenCalledTimes(3);
  });

  it('mostrarMais pede mais 50; reler também relê o Hoje', async () => {
    const { c, loja, aoGravar } = await aberta();
    await loja.mostrarMais();
    expect(c.historico).toHaveBeenLastCalledWith(100, expect.any(String));
    await loja.reler();
    expect(aoGravar).toHaveBeenCalledTimes(1);
    expect(c.historico).toHaveBeenCalledTimes(3);
  });

  it('a recusa fica quando o minuto vira ou a IA grava; sai ao trocar de matéria, reabrir ou gravar de novo', async () => {
    const { c, loja, gravarFora } = await aberta();
    const recusar = async () => {
      c.mudarFila.mockRejectedValueOnce('ontem_sem_resposta');
      await loja.mudar(mover);
      expect(loja.estado().erro).toBe(ONTEM);
    };
    await recusar();
    minuto = 31;
    await loja.consultar();
    gravarFora();
    await loja.consultar();
    expect(c.configuracao).toHaveBeenCalledTimes(4);
    expect(loja.estado().erro).toBe(ONTEM);
    await loja.escolherMateria(2);
    expect(loja.estado().erro).toBeUndefined();
    await recusar();
    await loja.abrir();
    expect(loja.estado().erro).toBeUndefined();
    await recusar();
    await loja.mudar(mover);
    expect(loja.estado().erro).toBeUndefined();
    await recusar();
    await loja.reler(); // uma janela gravou
    expect(loja.estado().erro).toBeUndefined();
    await recusar();
    loja.atender(); // foi para outra seção
    expect(loja.estado().erro).toBeUndefined();
  });

  it('sem fila na tela, a consulta relê mesmo com a mesma versão e o mesmo minuto (refazer no Hoje vazio)', async () => {
    const { c, loja } = await aberta();
    c.configuracao.mockResolvedValueOnce(null);
    await loja.voltar('desfazer');
    expect(loja.estado().config).toBeNull();
    await loja.consultar();
    expect(loja.estado().config?.materia).toBe(3);
  });

  it('dois Desfazer seguidos valem os dois; durante uma mudança, o Desfazer é ignorado', async () => {
    const { c, loja } = await aberta();
    await Promise.all([loja.voltar('desfazer'), loja.voltar('desfazer')]);
    expect(c.desfazer).toHaveBeenCalledTimes(2);
    await Promise.all([loja.mudar(mover), loja.voltar('desfazer')]);
    expect(c.desfazer).toHaveBeenCalledTimes(2);
  });

  it('a matéria escolhida continua depois do Desfazer', async () => {
    const { c, loja } = await aberta();
    await loja.escolherMateria(2);
    await loja.voltar('desfazer');
    expect(c.configuracao).toHaveBeenLastCalledWith(2, expect.any(String));
    expect(loja.estado().config?.materia).toBe(2);
  });

  it('a falha só do Histórico não esconde a fila', async () => {
    const { c, loja } = await aberta();
    c.historico.mockRejectedValueOnce('Não deu para ler o histórico.');
    await loja.escolherMateria(2);
    expect(loja.estado()).toMatchObject({ config: { materia: 2 }, historico: { linhas: [] }, erro: 'Não deu para ler o histórico.' });
    await loja.consultar();
    expect(loja.estado().erro).toBeUndefined();
  });

  it('versaoDados falhou uma vez: a consulta seguinte relê e o erro sai', async () => {
    const { c, loja } = await aberta();
    c.versaoDados.mockRejectedValueOnce('travado');
    await loja.consultar();
    expect(loja.estado().erro).toBe('travado');
    await loja.consultar();
    expect(loja.estado().erro).toBeUndefined();
  });

  it('uma falha no resto do app não deixa a trava presa', async () => {
    const { c, loja, aoGravar } = await aberta();
    aoGravar.mockRejectedValueOnce(new Error('o Hoje quebrou'));
    await expect(loja.mudar(mover)).rejects.toThrow('o Hoje quebrou');
    await loja.mudar(mover);
    expect(c.mudarFila).toHaveBeenCalledTimes(2);
  });

  it('expõe a versão dos dados da última leitura, para o aviso com Desfazer sair', async () => {
    const { loja, gravarFora } = await aberta();
    await loja.mudar(mover);
    expect(loja.estado().versao).toBe('1');
    gravarFora();
    await loja.consultar();
    expect(loja.estado().versao).toBe('2');
  });

});
