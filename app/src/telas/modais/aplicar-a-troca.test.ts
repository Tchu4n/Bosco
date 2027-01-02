import { describe, expect, it, vi } from 'vitest';

import type { Efeito_Serialize, OpcaoDeAlcance_Serialize, Troca } from '../../bindings';
import { fraseDaRecusa } from '../semana-do-banco';
import { aplicar, avisoDaOpcao, cartaoDaTroca, cartaoDoTipo, criarAlcances, cabecalho, fraseDoEfeito, linhaDaOpcao, marcarOutra, quemMaisPerde, respostaDoErro, rotuloDaOpcao, tempo, toastDaTroca, umaVez, vermelho } from './aplicar-a-troca';

const efeito = (nome: string, e: Partial<Efeito_Serialize> = {}): Efeito_Serialize => {
  const dias = e.dias ?? 0;
  const blocos = e.blocos ?? 0;
  const termina = e.termina === undefined ? '2027-08-01' : e.termina;
  return { materia: 1, nome, dias, blocos, termina, passa_do_limite: false, passa_do_evento: termina === null, apertada: false, perde: dias > 0 || blocos < 0 || termina === null, ...e };
};
const opcao = (alcance: OpcaoDeAlcance_Serialize['alcance'], efeitos: Efeito_Serialize[], o: Partial<OpcaoDeAlcance_Serialize> = {}): OpcaoDeAlcance_Serialize => ({ alcance, ate: '2027-01-12', fase: null, evento: 'RetaFinal', efeitos, ...o });

const celula: Troca = { Celula: { dia: '2027-01-12', bloco: 1, conteudo: { Materia: 2 } } };
const dias: Troca = { Dias: { a: '2027-01-12', b: '2027-01-14' } };
const rotulos = { bloco: 'Tarde', para: 'Física' };

const quimica = efeito('Química', { dias: 7, blocos: 0, termina: '2027-09-01', apertada: true });
const fisica = efeito('Física', { dias: -2, blocos: 1 });

describe('o tempo e o efeito de cada matéria (só apresentação dos números do núcleo)', () => {
  it('semanas quando os dias são múltiplo de 7, senão dias', () => {
    expect(tempo(7)).toBe('1 semana');
    expect(tempo(14)).toBe('2 semanas');
    expect(tempo(2)).toBe('2 dias');
    expect(tempo(1)).toBe('1 dia');
  });

  it('quem perde mostra o tempo; quem ganha blocos mostra os blocos; só dias < 0, termina antes', () => {
    expect(fraseDoEfeito(quimica, 'RetaFinal')).toBe('Química é adiada 1 semana');
    expect(fraseDoEfeito(efeito('Química', { dias: 2 }), 'RetaFinal')).toBe('Química é adiada 2 dias');
    expect(fraseDoEfeito(fisica, 'RetaFinal')).toBe('Física adianta 1 bloco');
    expect(fraseDoEfeito(efeito('Física', { blocos: 3 }), 'RetaFinal')).toBe('Física adianta 3 blocos');
    expect(fraseDoEfeito(efeito('Física', { dias: -2 }), 'RetaFinal')).toBe('Física termina 2 dias antes');
    expect(fraseDoEfeito(efeito('Química', { blocos: -1 }), 'RetaFinal')).toBe('Química perde 1 bloco');
  });

  it('sem término: "não termina antes da reta final", ou "da data limite" sem reta final', () => {
    expect(fraseDoEfeito(efeito('Química', { termina: null }), 'RetaFinal')).toBe('Química não termina antes da reta final');
    expect(fraseDoEfeito(efeito('Química', { termina: null }), 'DataLimite')).toBe('Química não termina antes da data limite');
  });

  it('quem perde e passa do evento: termina <data>, depois do evento, em vermelho; quem ganha nunca fica vermelho', () => {
    const passa = efeito('Química', { dias: 63, termina: '2027-11-03', passa_do_evento: true });
    expect(fraseDoEfeito(passa, 'RetaFinal')).toBe('Química termina 3 nov, depois da reta final');
    expect(fraseDoEfeito(passa, 'DataLimite')).toBe('Química termina 3 nov, depois da data limite');
    expect(vermelho(passa)).toBe(true);
    const ganhaEPassa = efeito('Física', { blocos: 1, passa_do_evento: true, perde: false });
    expect(fraseDoEfeito(ganhaEPassa, 'RetaFinal')).toBe('Física adianta 1 bloco');
    expect(vermelho(ganhaEPassa)).toBe(false);
  });

  it('quem mais perde: primeiro quem não termina, depois o maior dias, no empate o menor blocos', () => {
    const semFim = efeito('Química', { termina: null });
    const biologia = efeito('Biologia', { dias: 14 });
    expect(quemMaisPerde([biologia, semFim])?.nome).toBe('Química');
    expect(quemMaisPerde([efeito('A', { dias: 7, blocos: -1 }), efeito('B', { dias: 7, blocos: -3 })])?.nome).toBe('B');
    expect(quemMaisPerde([fisica])).toBeUndefined();
  });
});

describe('o topo e as opções', () => {
  it('o topo: "terça 12 · tarde" na célula, "terça 12 ⇄ quinta 14" nos dias', () => {
    expect(cabecalho(celula, 'Tarde')).toBe('terça 12 · tarde');
    expect(cabecalho(dias)).toBe('terça 12 ⇄ quinta 14');
  });

  it('os rótulos, com o nome da fase', () => {
    expect(rotuloDaOpcao(opcao('SoEstaSemana', []))).toBe('Só esta semana');
    expect(rotuloDaOpcao(opcao('DaquiPraFrente', []))).toBe('Daqui pra frente');
    expect(rotuloDaOpcao(opcao('AteOFimDaFase', [], { fase: 'Base' }))).toBe('Até o fim da fase "Base"');
  });

  it('célula: só esta semana mostra o efeito; daqui pra frente começa com "Toda terça à tarde vira Física."; até o fim da fase, com "Vale até <ate>."', () => {
    expect(linhaDaOpcao(opcao('SoEstaSemana', [quimica, fisica]), celula, rotulos)).toEqual({ texto: 'Química é adiada 1 semana', vermelha: false });
    const passa = efeito('Química', { dias: 63, termina: '2027-11-03', passa_do_evento: true });
    expect(linhaDaOpcao(opcao('DaquiPraFrente', [passa, fisica], { ate: '2027-11-07' }), celula, rotulos)).toEqual({ texto: 'Toda terça à tarde vira Física. Química termina 3 nov, depois da reta final.', vermelha: true });
    expect(linhaDaOpcao(opcao('AteOFimDaFase', [], { ate: '2027-06-27', fase: 'Base' }), celula, rotulos).texto).toBe('Vale até 27 jun. Nenhuma matéria muda de data.');
  });

  it('célula de tempo livre, sem efeito: "Esse bloco é tempo livre: continua sem assunto novo."', () => {
    expect(linhaDaOpcao(opcao('SoEstaSemana', []), celula, { ...rotulos, deTempoLivre: true }).texto).toBe('Esse bloco é tempo livre: continua sem assunto novo.');
  });

  it('o sábado e o domingo pedem "Todo" e "o"', () => {
    const sabado: Troca = { Celula: { dia: '2027-01-16', bloco: 0, conteudo: 'Revisao' } };
    expect(linhaDaOpcao(opcao('DaquiPraFrente', []), sabado, { bloco: 'Manhã', para: 'Revisão' }).texto).toBe('Todo sábado de manhã vira Revisão. Nenhuma matéria muda de data.');
    expect(linhaDaOpcao(opcao('DaquiPraFrente', [], { ate: '2027-11-07' }), { Dias: { a: '2027-01-12', b: '2027-01-16' } }, {}).texto).toBe('Toda terça troca com o sábado, até 7 nov. Nenhuma matéria muda de data.');
  });

  it('dias: os textos do D4, cada um com o seu efeito', () => {
    expect(linhaDaOpcao(opcao('SoEstaSemana', [quimica], { ate: '2027-01-14' }), dias, {}).texto).toBe('Terça 12 e quinta 14 trocam de lugar. Química é adiada 1 semana.');
    expect(linhaDaOpcao(opcao('AteOFimDaFase', [], { ate: '2027-06-27', fase: 'Base' }), dias, {}).texto).toBe('Toda terça troca com a quinta, até 27 jun. Nenhuma matéria muda de data.');
    expect(linhaDaOpcao(opcao('DaquiPraFrente', [], { ate: '2027-11-07' }), dias, {}).texto).toBe('Toda terça troca com a quinta, até 7 nov. Nenhuma matéria muda de data.');
  });
});

describe('o aviso Info da opção marcada', () => {
  it('título de quem mais perde; corpo "Ainda cabe…" com "no limite" quando apertada, e quem ganha', () => {
    expect(avisoDaOpcao(opcao('SoEstaSemana', [quimica, fisica]), {})).toEqual({ titulo: 'Química é adiada 1 semana', corpo: 'Ainda cabe: termina em 1º set, no limite da reta final. Física adianta 1 bloco.' });
    expect(avisoDaOpcao(opcao('SoEstaSemana', [efeito('Química', { dias: 7, termina: '2027-08-20' })]), {}).corpo).toBe('Ainda cabe: termina em 20 ago.');
    expect(avisoDaOpcao(opcao('SoEstaSemana', [{ ...quimica, apertada: true }], { evento: 'DataLimite' }), {}).corpo).toBe('Ainda cabe: termina em 1º set, em cima da data limite.');
  });

  it('quem passa do evento não tem "Ainda cabe"; sem término, o título é de quem não termina', () => {
    expect(avisoDaOpcao(opcao('SoEstaSemana', [efeito('Biologia', { dias: 14 }), efeito('Química', { termina: null })]), {})).toEqual({ titulo: 'Química não termina antes da reta final', corpo: '' });
  });

  it('sem quem perde: o título é de quem ganha; sem efeito, nenhuma matéria muda (ou o tempo livre)', () => {
    expect(avisoDaOpcao(opcao('SoEstaSemana', [fisica, efeito('Biologia', { blocos: 2 })]), {})).toEqual({ titulo: 'Física adianta 1 bloco', corpo: 'Biologia adianta 2 blocos.' });
    expect(avisoDaOpcao(opcao('SoEstaSemana', []), {})).toEqual({ titulo: 'Nenhuma matéria muda de data.', corpo: '' });
    expect(avisoDaOpcao(opcao('SoEstaSemana', []), { deTempoLivre: true }).titulo).toBe('Esse bloco é tempo livre: continua sem assunto novo.');
  });
});

describe('gravar', () => {
  it('Aplicar chama mudar_semana uma vez, com a troca e o alcance marcado', async () => {
    const efeitos = [quimica];
    const c = { mudarSemana: vi.fn(async () => efeitos) };
    expect(await aplicar(c, celula, 'DaquiPraFrente', '2027-01-11T10:00:00')).toEqual({ tipo: 'ok', efeitos });
    expect(c.mudarSemana).toHaveBeenCalledTimes(1);
    expect(c.mudarSemana).toHaveBeenCalledWith({ Troca: { troca: celula, alcance: 'DaquiPraFrente' } }, '2027-01-11T10:00:00');
  });

  it('a recusa vira frase: lote_vazio é "nada a fazer"; outro código, a frase dele; texto, o fallback', async () => {
    const falha = (m: string) => ({ mudarSemana: vi.fn(async () => Promise.reject(m)) });
    expect(await aplicar(falha('lote_vazio'), celula, 'SoEstaSemana', '')).toEqual({ tipo: 'nada', frase: 'Nada a fazer: a semana já está assim.' });
    // a mesma frase da Semana (`fraseDaRecusa`): o bloco começou entre abrir a janela e aplicar
    expect(await aplicar(falha('bloco_ja_comecou'), celula, 'SoEstaSemana', '')).toEqual({ tipo: 'recusa', frase: fraseDaRecusa('bloco_ja_comecou') });
    expect(await aplicar(falha('database is locked'), celula, 'SoEstaSemana', '')).toEqual({ tipo: 'falha', frase: 'Não deu para gravar. Tente de novo.' });
    // `mudar_semana` devolve todo erro como código: falha do banco também chega como código
    expect(respostaDoErro('sqlite')).toEqual({ tipo: 'falha', frase: 'Não deu para gravar. Tente de novo.' });
    expect(respostaDoErro('io').tipo).toBe('falha');
    expect(respostaDoErro('codigo_novo').tipo).toBe('falha');
    expect(respostaDoErro('dia_passado').frase).toBe(fraseDaRecusa('dia_passado'));
    expect(respostaDoErro('materia_inexistente').frase).toBe('Essa matéria não existe mais: feche a janela e escolha de novo.');
    expect(respostaDoErro(new Error('dia_nao_trocavel')).tipo).toBe('recusa');
  });

  it('umaVez: o clique duplo enquanto grava não chama de novo', async () => {
    let soltar: () => void = () => undefined;
    const fn = vi.fn(() => new Promise<void>((r) => (soltar = r)));
    const uma = umaVez(fn);
    const p = uma();
    void uma();
    expect(fn).toHaveBeenCalledTimes(1);
    soltar();
    await p;
    void uma();
    expect(fn).toHaveBeenCalledTimes(2);
  });
});

describe('as opções, relidas quando a versão dos dados muda', () => {
  const opcoes = [opcao('SoEstaSemana', [quimica])];

  it('lê alcances com a troca; a mesma versão não lê de novo; versão nova lê de novo', async () => {
    const c = { alcances: vi.fn(async () => opcoes) };
    const carregar = criarAlcances(c, celula, () => '2027-01-11T10:00:00');
    expect(await carregar(1)).toEqual({ opcoes });
    expect(c.alcances).toHaveBeenCalledWith(celula, '2027-01-11T10:00:00');
    expect(await carregar(1)).toEqual({ opcoes }); // o efeito repetido (StrictMode) recebe a mesma leitura
    expect(c.alcances).toHaveBeenCalledTimes(1);
    await carregar(2);
    expect(c.alcances).toHaveBeenCalledTimes(2);
  });

  it('a recusa e a falha viram aviso', async () => {
    expect(await criarAlcances({ alcances: vi.fn(async () => Promise.reject('lote_vazio')) }, celula)(1)).toEqual({ aviso: { tipo: 'nada', frase: 'Nada a fazer: a semana já está assim.' } });
    // ler as opções não grava nada: a falha diz que não deu para ler
    expect(await criarAlcances({ alcances: vi.fn(async () => Promise.reject('sqlite')) }, celula)(1)).toEqual({ aviso: { tipo: 'falha', frase: 'Não deu para ler as opções. Tente de novo.' } });
  });
});

describe('o cartão "Semana reorganizada" (D8)', () => {
  it('célula: o alcance e o efeito, no passado para quem foi adiada', () => {
    expect(cartaoDaTroca(celula, opcao('SoEstaSemana', [quimica, fisica]), rotulos)).toBe('Terça à tarde virou Física só nesta semana: Química foi adiada 1 semana; Física adianta 1 bloco.');
    expect(cartaoDaTroca(celula, opcao('DaquiPraFrente', [quimica]), rotulos)).toBe('Toda terça à tarde virou Física: Química foi adiada 1 semana.');
    expect(cartaoDaTroca(celula, opcao('AteOFimDaFase', [fisica, quimica], { fase: 'Base' }), rotulos)).toBe('Terça à tarde virou Física até o fim da fase "Base": Química foi adiada 1 semana; Física adianta 1 bloco.');
  });

  it('sem matéria afetada: "Nenhuma matéria mudou de data."', () => {
    expect(cartaoDaTroca(celula, opcao('SoEstaSemana', []), rotulos)).toBe('Terça à tarde virou Física só nesta semana: Nenhuma matéria mudou de data.');
  });

  it('dias: "Terça e quinta trocaram de lugar"', () => {
    expect(cartaoDaTroca(dias, opcao('SoEstaSemana', []), {})).toBe('Terça e quinta trocaram de lugar só nesta semana: Nenhuma matéria mudou de data.');
    expect(cartaoDaTroca(dias, opcao('DaquiPraFrente', [quimica]), {})).toBe('Toda terça troca com a quinta: Química foi adiada 1 semana.');
    expect(cartaoDaTroca(dias, opcao('AteOFimDaFase', [], { fase: 'Base' }), {})).toBe('Terça e quinta trocaram de lugar até o fim da fase "Base": Nenhuma matéria mudou de data.');
  });
});

describe('o cartão do tipo do dia e o toast da troca (D4, D8)', () => {
  const semana = { numero: 2, evento: 'RetaFinal' as const, dias: [{ dia: '2027-01-12', de_estudo: true }, { dia: '2027-01-17', de_estudo: false }] };
  it('tirar a folga ou o simulado de um dia livre diz que ele voltou a ser dia livre', () => {
    expect(cartaoDoTipo('2027-01-17', 'Normal', semana, [])).toEqual({ cartao: 'Domingo voltou a ser dia livre na semana 2: Nenhuma matéria mudou de data.', toast: 'Domingo voltou a ser dia livre' });
    expect(cartaoDoTipo('2027-01-17', 'Folga', semana, []).toast).toBe('Domingo virou folga');
  });

  it('"Sábado virou simulado na semana 2", com o efeito que o núcleo devolveu', () => {
    expect(cartaoDoTipo('2027-01-16', 'Simulado', semana, [quimica])).toEqual({ cartao: 'Sábado virou simulado na semana 2: Química foi adiada 1 semana.', toast: 'Sábado virou simulado' });
    expect(cartaoDoTipo('2027-01-16', 'Folga', semana, [])).toEqual({ cartao: 'Sábado virou folga na semana 2: Nenhuma matéria mudou de data.', toast: 'Sábado virou folga' });
    expect(cartaoDoTipo('2027-01-12', 'Normal', semana, []).toast).toBe('Terça voltou a ser dia normal');
  });

  it('o dia de revisão diz a data no aviso, e "virou" no cartão', () => {
    expect(cartaoDoTipo('2027-01-16', 'Revisao', semana, [])).toEqual({ cartao: 'Sábado virou dia de revisão na semana 2: Nenhuma matéria mudou de data.', toast: 'Sábado 16 é dia de revisão' });
    expect(cartaoDoTipo('2027-05-01', 'Revisao', semana, []).toast).toBe('Sábado 1º é dia de revisão');
  });

  it('na semana em que a reta final começa, o evento do efeito (o de hoje) ainda é a reta final', () => {
    // passa do evento mas não da data limite: o evento só pode ser a reta final
    const passa = efeito('Química', { dias: 7, termina: '2027-11-03', passa_do_evento: true });
    expect(cartaoDoTipo('2027-08-31', 'Folga', { numero: 35, evento: 'DataLimite', dias: [] }, [passa]).cartao).toBe('Terça virou folga na semana 35: Química termina 3 nov, depois da reta final.');
  });

  it('uma data de outro ano leva o ano, em todas as frases: "14 jan" pareceria daqui a três semanas', () => {
    const hoje = '2026-12-24';
    const passa = efeito('História', { dias: 7, termina: '2028-01-14', passa_do_evento: true });
    const frase = 'História termina 14 jan 2028, depois da reta final';
    const r = { ...rotulos, hoje };
    expect(linhaDaOpcao(opcao('SoEstaSemana', [passa]), celula, r).texto).toBe(frase);
    expect(avisoDaOpcao(opcao('SoEstaSemana', [passa]), r).titulo).toBe(frase);
    expect(avisoDaOpcao(opcao('SoEstaSemana', [quimica]), r).corpo).toBe('Ainda cabe: termina em 1º set 2027, no limite da reta final.');
    expect(linhaDaOpcao(opcao('AteOFimDaFase', [], { ate: '2027-08-15' }), celula, r).texto).toContain('Vale até 15 ago 2027.');
    expect(linhaDaOpcao(opcao('DaquiPraFrente', [], { ate: '2027-10-17' }), dias, r).texto).toContain('até 17 out 2027.');
    expect(cartaoDaTroca(celula, opcao('SoEstaSemana', [passa]), r)).toContain(frase);
    expect(cartaoDoTipo('2026-12-26', 'Folga', semana, [passa], hoje).cartao).toContain(frase);
  });

  it('o toast da troca de dias; a troca de uma célula não tem toast', () => {
    expect(toastDaTroca(dias)).toBe('Terça e quinta trocaram de lugar');
    expect(toastDaTroca(celula)).toBeUndefined();
  });
});

describe('marcarOutra', () => {
  it('marca a opção e limpa o aviso da anterior ("Nada a fazer", recusa ou falha)', () => {
    const marcar = vi.fn();
    const avisar = vi.fn();
    marcarOutra(marcar, avisar)('DaquiPraFrente');
    expect(marcar).toHaveBeenCalledExactlyOnceWith('DaquiPraFrente');
    expect(avisar).toHaveBeenCalledExactlyOnceWith(undefined);
  });
});
