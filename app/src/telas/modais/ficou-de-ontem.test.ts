import { describe, expect, it, vi } from 'vitest';

import type { Aberta, Efeito_Serialize } from '../../bindings';
import { destinoDe, ehRecusa, escolhaDoPadrao, fraseDaRecusa, fraseDoEfeito, linhaDoLimite, linhaFilaAnda, linhaTempoLivre, linhaUsoDoTempoLivre, mudarEscolha, resolver, tituloDoEfeito, todasFilaAnda } from './ficou-de-ontem';

const aberta = (assunto: number, materia = 'Matemática', padrao: Aberta['padrao'] = 'TempoLivre'): Aberta => ({
  tarefa: { dia: '2027-01-11', bloco: 0, assunto, parte: 1 },
  nome: `Tarefa ${assunto}`,
  materia,
  materia_cor: 'materia/mat',
  minutos: 70,
  padrao,
});
const efeito = (nome: string, dias: number, termina: string | null = null, passa_do_limite = false): Efeito_Serialize => ({ materia: 1, nome, dias, blocos: 0, termina, passa_do_limite, passa_do_evento: termina === null, apertada: false, perde: dias > 0 });

describe('textos do efeito (só apresentação dos números do núcleo)', () => {
  it('dias = 0: não atrasa; senão, termina N dia(s) depois, com a data', () => {
    expect(fraseDoEfeito(efeito('Matemática', 0))).toBe('Matemática não atrasa');
    expect(fraseDoEfeito(efeito('Física', 1, '2027-08-12'))).toBe('Física termina 1 dia depois (12 ago)');
    expect(fraseDoEfeito(efeito('Física', 3, '2027-08-14'))).toBe('Física termina 3 dias depois (14 ago)');
    expect(fraseDoEfeito(efeito('Física', -2))).toBe('Física termina 2 dias antes');
  });

  it('o título soma as matérias afetadas; sem nenhuma, diz que não atrasa', () => {
    expect(tituloDoEfeito([efeito('Matemática', 0), efeito('Física', 1, '2027-08-12')], [aberta(1), aberta(2, 'Física')])).toBe('Física termina 1 dia depois (12 ago)');
    expect(tituloDoEfeito([], [aberta(1)])).toBe('Matemática não atrasa');
    expect(tituloDoEfeito([], [aberta(1), aberta(2, 'Física')])).toBe('Nenhuma matéria atrasa');
  });

  it('uma data de outro ano leva o ano, em todas as frases', () => {
    const hoje = '2026-12-24';
    const e = efeito('Biologia', 7, '2028-01-26', true);
    expect(tituloDoEfeito([e], [aberta(1)], hoje)).toBe('Biologia termina 7 dias depois (26 jan 2028)');
    expect(linhaFilaAnda(e, 'Biologia', hoje)).toBe('Volta para o início da fila de Biologia, que termina 7 dias depois (26 jan 2028).');
    expect(linhaDoLimite(e, '2027-10-17', hoje)).toBe('Biologia passa da data limite: termina 26 jan 2028, a data limite é 17 out 2027.');
  });

  it('a linha do tempo livre e a da fila anda', () => {
    expect(linhaTempoLivre(['2027-01-16', 1], 'Matemática', ['Manhã', 'Tarde'])).toBe('Sábado 16, tarde: o tempo livre da semana. A fila de Matemática não muda.');
    expect(linhaTempoLivre(null, 'Matemática', [])).toBe('Não há tempo livre até a data limite: a tarefa volta para a fila.');
    expect(linhaFilaAnda(efeito('Matemática', 1, '2027-08-12'), 'Matemática')).toBe('Volta para o início da fila de Matemática, que termina 1 dia depois (12 ago).');
    expect(linhaFilaAnda(efeito('Matemática', 0), 'Matemática')).toBe('Volta para o início da fila de Matemática, que não atrasa.');
  });
});

describe('escolhas', () => {
  it('a escolha vem do padrão e vira o destino do comando', () => {
    expect(destinoDe(escolhaDoPadrao('FilaAnda'))).toBe('FilaAnda');
    expect(destinoDe(escolhaDoPadrao({ Dia: { dia: '2027-01-14', bloco: 1 } }))).toEqual({ Dia: { dia: '2027-01-14', bloco: 1 } });
    expect(destinoDe({ tipo: 'Dia', bloco: 0 })).toBeUndefined(); // dia ainda sem data
  });
});

describe('mudarEscolha: os blocos são os do dia', () => {
  const blocos = [
    { desde: '2027-01-12', nomes: ['Manhã', 'Tarde', 'Noite'] },
    { desde: '2027-01-13', nomes: ['Manhã', 'Noite'] },
  ];
  const na = (dia: string | undefined, bloco: number) => ({ tipo: 'Dia' as const, dia, bloco });

  it('trocar de dia mantém o bloco pelo nome, também se ele mudou de posição', () => {
    expect(mudarEscolha(blocos, na('2027-01-12', 2), { dia: '2027-01-14' })).toEqual(na('2027-01-14', 1));
    expect(mudarEscolha(blocos, na(undefined, 2), { dia: '2027-01-14' })).toEqual(na('2027-01-14', 1));
    expect(mudarEscolha(blocos, na('2027-01-14', 1), { dia: '2027-01-12' })).toEqual(na('2027-01-12', 2));
  });

  it('o bloco que não existe no dia novo é limpo, e a escolha fica incompleta', () => {
    const e = mudarEscolha(blocos, na('2027-01-12', 1), { dia: '2027-01-13' });
    expect(e.bloco).toBeUndefined();
    expect(destinoDe(e)).toBeUndefined();
    // e continua limpo na próxima troca de dia, até a pessoa escolher
    expect(mudarEscolha(blocos, e, { dia: '2027-01-12' }).bloco).toBeUndefined();
    expect(mudarEscolha(blocos, e, { bloco: 0 }).bloco).toBe(0);
  });

  it('com dois blocos de mesmo nome não dá para saber qual é, e a marca sai', () => {
    const iguais = [
      { desde: '2027-01-12', nomes: ['Estudo', 'Estudo'] },
      { desde: '2027-01-13', nomes: ['Estudo', 'Noite'] },
    ];
    expect(mudarEscolha(iguais, na('2027-01-12', 1), { dia: '2027-01-13' }).bloco).toBeUndefined();
    expect(mudarEscolha(iguais, na('2027-01-13', 0), { dia: '2027-01-12' }).bloco).toBeUndefined();
  });

  it('entre dias da mesma rotina, e ao escolher outra coisa, o bloco fica', () => {
    expect(mudarEscolha(blocos, na('2027-01-13', 1), { dia: '2027-01-20' })).toEqual(na('2027-01-20', 1));
    expect(mudarEscolha(blocos, na('2027-01-12', 1), { tipo: 'FilaAnda' })).toEqual({ tipo: 'FilaAnda', dia: '2027-01-12', bloco: 1 });
  });
});

describe('resolver', () => {
  it('manda a tarefa e o destino de cada escolha, com agora, uma vez só', async () => {
    const c = { resolverFicouDeOntem: vi.fn().mockResolvedValue(null) };
    const tarefas = [aberta(1), aberta(2)];
    await resolver(c, tarefas, [{ tipo: 'TempoLivre', bloco: 0 }, { tipo: 'Dia', dia: '2027-01-14', bloco: 2 }], '2027-01-12T06:12:00');
    expect(c.resolverFicouDeOntem).toHaveBeenCalledOnce();
    expect(c.resolverFicouDeOntem).toHaveBeenCalledWith(
      [
        [tarefas[0].tarefa, 'TempoLivre'],
        [tarefas[1].tarefa, { Dia: { dia: '2027-01-14', bloco: 2 } }],
      ],
      '2027-01-12T06:12:00',
    );
  });

  it('o X e o Esc: tudo FilaAnda', async () => {
    const c = { resolverFicouDeOntem: vi.fn().mockResolvedValue(null) };
    const tarefas = [aberta(1), aberta(2)];
    await resolver(c, tarefas, todasFilaAnda(tarefas), '2027-01-12T06:12:00');
    expect(c.resolverFicouDeOntem).toHaveBeenCalledWith(tarefas.map((t) => [t.tarefa, 'FilaAnda']), '2027-01-12T06:12:00');
  });
});

describe('fraseDaRecusa', () => {
  it('traduz o código que o núcleo devolve; código desconhecido vira frase genérica', () => {
    expect(fraseDaRecusa('bloco_ja_acabou')).toBe('Esse bloco de hoje já acabou: escolha outro bloco ou outro dia.');
    expect(fraseDaRecusa('dia_fora_do_plano')).toBe('Esse dia está fora do plano: escolha de hoje até a data limite.');
    expect(fraseDaRecusa('agendada_ja_existe')).toBe('Não dá para gravar essa escolha: tente outro dia ou bloco.');
  });

  it('recusa é o código do núcleo; a falha de leitura do banco (uma frase) não é recusa', () => {
    expect(ehRecusa('bloco_ja_acabou')).toBe(true);
    expect(ehRecusa('banco: database is locked')).toBe(false);
  });
});

describe('linhaUsoDoTempoLivre (só formata os minutos do núcleo)', () => {
  it('cabe: diz quanto sobra', () => {
    expect(linhaUsoDoTempoLivre({ escolhidos: 70, ja_ocupados: 0, total: 240, passa: false })).toBe('Usa 1h10 das 4h00 livres da semana. Sobram 2h50.');
  });
  it('a soma cabe mas o núcleo diz que não cabe nos blocos: não diz "Sobram"', () => {
    expect(linhaUsoDoTempoLivre({ escolhidos: 150, ja_ocupados: 0, total: 360, passa: true })).toBe('Usa 2h30 das 6h00 livres da semana, mas não cabe tudo nos blocos livres.');
  });
  it('a soma passa mas o núcleo diz que tudo cabe: sem aviso de passar', () => {
    expect(linhaUsoDoTempoLivre({ escolhidos: 240, ja_ocupados: 290, total: 360, passa: false })).toBe('Usa 8h50 das 6h00 livres da semana (4h50 já estavam marcadas).');
  });
  it('não cabe: diz quanto passa, sem bloquear', () => {
    expect(linhaUsoDoTempoLivre({ escolhidos: 300, ja_ocupados: 0, total: 240, passa: true })).toBe('Usa 5h00 das 4h00 livres da semana. Passa 1h00.');
    expect(linhaUsoDoTempoLivre({ escolhidos: 410, ja_ocupados: 290, total: 360, passa: true })).toBe('Usa 11h40 das 6h00 livres da semana (4h50 já estavam marcadas). Passa 5h40.');
  });
});
