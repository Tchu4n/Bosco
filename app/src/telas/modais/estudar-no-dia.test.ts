import { describe, expect, it, vi } from 'vitest';

import type { BlocoDoDiaLivre_Serialize, DiaLivre_Serialize, EfeitoNaFila_Serialize, Escolha_Deserialize, EstadoDoBloco, MateriaParaODia_Serialize, ParteDoAssunto_Serialize } from '../../bindings';
import { criarDiaLivre, filtrar, gruposDoBloco, opcoesDoBloco, podeAplicar, tituloDaJanela, toastDoDia } from './estudar-no-dia';

const parte = (assunto: number, nome: string, materia = 2, extra: Partial<ParteDoAssunto_Serialize> = {}): ParteDoAssunto_Serialize => ({ assunto, nome, materia, parte: 1, partes: 1, quando: '2027-01-13', ...extra });
const materia = (id: number, nome: string, assuntos: ParteDoAssunto_Serialize[], extra: Partial<MateriaParaODia_Serialize> = {}): MateriaParaODia_Serialize => ({ materia: id, nome, termina: '2027-08-20', atrasada: false, assuntos, ...extra });
const HORAS = [['Manhã', '06:00:00', '10:50:00'], ['Tarde', '14:00:00', '16:30:00'], ['Noite', '19:00:00', '21:00:00']];
const bloco = (i: number, estado: EstadoDoBloco = 'Aberto', tarefas: ParteDoAssunto_Serialize[] = []): BlocoDoDiaLivre_Serialize => ({ bloco: { nome: HORAS[i][0], inicio: HORAS[i][1], fim: HORAS[i][2] }, estado, tarefas });
const efeito: EfeitoNaFila_Serialize = { materia: 2, nome: 'Física', antes: '2027-11-18', termina: '2027-11-13', evento: 'RetaFinal', vermelho: false, vazia: false };

const LEIS = parte(2001, 'Leis de Newton');
const fisica = materia(2, 'Física', [LEIS, parte(2002, 'Termologia', 2, { parte: 2, partes: 2, quando: null })], { atrasada: true, termina: '2027-11-18' });
const mat = materia(1, 'Matemática', [parte(1001, 'Razão e proporção', 1)]);
const lido = (extra: Partial<DiaLivre_Serialize> = {}): DiaLivre_Serialize => ({ dia: '2027-01-17', evento: 'RetaFinal', blocos: [bloco(0, 'JaAcabou'), bloco(1), bloco(2)], materias: [fisica, mat], efeitos: [], muda: false, cairam: [], ontem_sem_resposta: false, ...extra });
const NOMES = [{ id: 1, nome: 'Matemática' }, { id: 2, nome: 'Física' }];
const HOJE = '2027-01-11';

describe('os textos', () => {
  it('o título leva "no" no fim de semana e "na ...-feira" nos outros dias', () => {
    expect(tituloDaJanela('2026-12-26')).toBe('Estudar no sábado, 26 de dezembro');
    expect(tituloDaJanela('2026-12-27')).toBe('Estudar no domingo, 27 de dezembro');
    expect(tituloDaJanela('2026-12-28')).toBe('Estudar na segunda-feira, 28 de dezembro');
  });
  it('o toast conta as tarefas do dia', () => {
    expect(toastDoDia('2026-12-26', 3)).toBe('3 tarefas no sábado 26');
    expect(toastDoDia('2026-12-26', 1)).toBe('1 tarefa no sábado 26');
    expect(toastDoDia('2026-12-26', 0)).toBe('Nenhuma tarefa no sábado 26');
    expect(toastDoDia('2026-12-28', 2)).toBe('2 tarefas na segunda 28');
  });
});

describe('opcoesDoBloco', () => {
  const rotulos = (g: ReturnType<typeof opcoesDoBloco>) => g.map((x) => x.group);
  const opcoes = (l: DiaLivre_Serialize, b = 1, busca = '') => opcoesDoBloco(l, b, busca, NOMES, HOJE);

  it('o grupo atrasado diz a data e o evento, ou que faltam blocos; o que termina a tempo só leva o nome', () => {
    expect(rotulos(opcoes(lido()))).toEqual(['Física · termina 18 nov, depois da reta final', 'Matemática']);
    expect(opcoes(lido()).map((g) => g.items.map((i) => i.atrasada))).toEqual([[true, true], [false]]);
    expect(rotulos(opcoes(lido({ materias: [{ ...fisica, termina: null }] })))).toEqual(['Física · não termina: faltam blocos na grade']);
    expect(rotulos(opcoes(lido({ evento: 'DataLimite', materias: [{ ...fisica, termina: '2028-01-05' }] })))).toEqual(['Física · termina 5 jan 2028, depois da data limite']);
  });

  it('a opção leva a data se houver, e "parte 2 de 2" só com mais de uma parte; fechada, a matéria e o nome', () => {
    const [f] = opcoes(lido());
    expect(f.items.map((i) => [i.value, i.label, i.nome, i.detalhe])).toEqual([
      ['2001', 'Física: Leis de Newton', 'Leis de Newton', '13 jan'],
      ['2002', 'Física: Termologia · parte 2 de 2', 'Termologia', 'parte 2 de 2'],
    ]);
  });

  const muitos = lido({ materias: [materia(2, 'Física', Array.from({ length: 12 }, (_, i) => parte(2001 + i, `Óptica ${i + 1}`)))] });
  it('sem busca, os 10 primeiros de cada matéria; a busca procura em todos, sem ligar para acento e caixa', () => {
    expect(opcoes(muitos)[0].items).toHaveLength(10);
    expect(opcoes(muitos, 1, 'optica 1').flatMap((g) => g.items.map((i) => i.nome))).toEqual(['Óptica 1', 'Óptica 10', 'Óptica 11', 'Óptica 12']);
    expect(opcoes(muitos, 1, 'não há')).toEqual([]);
    // o `data` do Select leva todos (o rótulo do escolhido sai dele); o corte é do filtro
    expect(gruposDoBloco(muitos, 1, NOMES, HOJE)[0].items).toHaveLength(12);
    expect(filtrar(gruposDoBloco(muitos, 1, NOMES, HOJE), '')[0].items).toHaveLength(10);
  });

  it('a busca olha a matéria e o nome, e não o "parte N de M"', () => {
    const achados = (busca: string) => opcoes(lido(), 1, busca).flatMap((g) => g.items.map((i) => i.nome));
    expect(achados('arte')).toEqual([]);
    expect(achados('par')).toEqual([]);
    expect(achados('física')).toEqual(['Leis de Newton', 'Termologia']);
  });

  it('o assunto do próprio bloco entra uma vez só, em primeiro, com o rótulo da parte dele, e não gasta os 10', () => {
    const dele = parte(2002, 'Termologia', 2, { parte: 1, partes: 2, quando: null });
    const l = lido({ blocos: [bloco(0, 'JaAcabou'), bloco(1, 'Aberto', [dele]), bloco(2)] });
    expect(opcoes(l)[0].items.map((i) => i.label)).toEqual(['Física: Termologia · parte 1 de 2', 'Física: Leis de Newton']);
    // no outro bloco vale a próxima parte que o núcleo oferece
    expect(opcoes(l, 2)[0].items.map((i) => i.label)).toEqual(['Física: Leis de Newton', 'Física: Termologia · parte 2 de 2']);
    const com = { ...muitos, blocos: [bloco(0), bloco(1, 'Aberto', [parte(9, 'Ondas')]), bloco(2)] };
    expect(opcoes(com)[0].items).toHaveLength(11);
  });

  it('a matéria sem mais nada a oferecer continua com o assunto do bloco', () => {
    const l = lido({ materias: [mat], blocos: [bloco(0), bloco(1, 'Aberto', [LEIS]), bloco(2)] });
    expect(opcoes(l).map((g) => [g.group, g.items.map((i) => i.label)])).toEqual([
      ['Física', ['Física: Leis de Newton']],
      ['Matemática', ['Matemática: Razão e proporção']],
    ]);
  });
});

/** O falso do núcleo: cada `dia_livre` responde com o que `proxima` mandar para as escolhas dele. */
function falso(resposta: (escolhas: Escolha_Deserialize[]) => DiaLivre_Serialize = () => lido()) {
  let versao = '1';
  const c = {
    versaoDados: vi.fn(async () => versao),
    diaLivre: vi.fn(async (...[, escolhas]: [string, Escolha_Deserialize[], string]) => resposta(escolhas)),
    planejarDia: vi.fn<(dia: string, escolhas: Escolha_Deserialize[], agora: string) => Promise<EfeitoNaFila_Serialize[]>>(async () => [efeito]),
  };
  return { c, gravarFora: () => (versao = String(Number(versao) + 1)) };
}
const agora = () => '2027-01-17T15:00:00';
/** Põe o assunto no bloco, como o núcleo faria com um dia vazio. */
const comoONucleo = (escolhas: Escolha_Deserialize[], extra: Partial<DiaLivre_Serialize> = {}) => {
  const todas = [LEIS, parte(2002, 'Termologia'), parte(1001, 'Razão e proporção', 1)];
  const blocos = [0, 1, 2].map((i) => {
    const e = escolhas.find((x) => x.bloco === i);
    return bloco(i, 'Aberto', todas.filter((p) => p.assunto === e?.assunto));
  });
  const muda = blocos.some((b) => b.tarefas.length > 0);
  return lido({ blocos, muda, efeitos: muda ? [efeito] : [], ...extra });
};
async function aberta(f = falso((e) => comoONucleo(e))) {
  const loja = criarDiaLivre(f.c, '2027-01-17', agora);
  await loja.ler();
  return { ...f, loja };
}

describe('criarDiaLivre', () => {
  it('lê o dia sem escolhas, e cada escolha relê com todas elas', async () => {
    const { loja, c } = await aberta();
    expect(c.diaLivre).toHaveBeenLastCalledWith('2027-01-17', [], '2027-01-17T15:00:00');
    await loja.escolher(1, 2001);
    await loja.escolher(2, 1001);
    expect(c.diaLivre).toHaveBeenLastCalledWith('2027-01-17', [{ bloco: 1, assunto: 2001 }, { bloco: 2, assunto: 1001 }], '2027-01-17T15:00:00');
    await loja.escolher(1, null); // esvaziar manda o bloco sem assunto
    expect(c.diaLivre).toHaveBeenLastCalledWith('2027-01-17', [{ bloco: 2, assunto: 1001 }, { bloco: 1, assunto: null }], '2027-01-17T15:00:00');
  });

  it('a resposta atrasada não troca a mais nova, e o Aplicar espera a resposta da última escolha', async () => {
    const { loja, c } = await aberta();
    let soltar: (d: DiaLivre_Serialize) => void = () => undefined;
    c.diaLivre.mockImplementationOnce(() => new Promise((r) => (soltar = r)));
    const velha = loja.escolher(1, 2001);
    expect(podeAplicar(loja.estado())).toBe(false);
    await loja.escolher(1, 2002);
    soltar(comoONucleo([{ bloco: 1, assunto: 2001 }]));
    await velha;
    expect(loja.estado().lido?.blocos[1].tarefas[0].assunto).toBe(2002);
    expect(podeAplicar(loja.estado())).toBe(true);
  });

  it('Aplicar fica apagado sem mudança e com o "Ficou de ontem", e as escolhas continuam', async () => {
    const { loja } = await aberta(falso((e) => comoONucleo(e, e.length ? { ontem_sem_resposta: true, muda: true, efeitos: [] } : {})));
    expect(podeAplicar(loja.estado())).toBe(false);
    await loja.escolher(1, 2001);
    expect(podeAplicar(loja.estado())).toBe(false);
    expect(loja.estado().escolhas).toEqual([{ bloco: 1, assunto: 2001 }]);
  });

  it('aplicar grava uma vez no clique duplo e devolve o cartão e o toast; depois não grava de novo', async () => {
    const { loja, c } = await aberta();
    expect(await loja.aplicar()).toBeUndefined(); // nada mudou
    await loja.escolher(1, 2001);
    await loja.escolher(2, 1001);
    const um = loja.aplicar();
    const dois = loja.aplicar();
    expect(loja.estado().gravando).toBe(true);
    await loja.escolher(2, null); // gravando, a escolha não muda
    expect(await dois).toBeUndefined();
    expect(await um).toEqual({ cartao: 'Física termina 5 dias antes (13 nov).', toast: '2 tarefas no domingo 17' });
    expect(c.planejarDia).toHaveBeenCalledTimes(1);
    expect(c.planejarDia).toHaveBeenCalledWith('2027-01-17', [{ bloco: 1, assunto: 2001 }, { bloco: 2, assunto: 1001 }], '2027-01-17T15:00:00');
    expect(await loja.aplicar()).toBeUndefined();
    expect(c.planejarDia).toHaveBeenCalledTimes(1);
  });

  it('sem data que mude, o cartão diz que nenhuma matéria muda', async () => {
    const { loja, c } = await aberta();
    c.planejarDia.mockResolvedValueOnce([]);
    await loja.escolher(1, 2001);
    expect((await loja.aplicar())?.cartao).toBe('Nenhuma matéria muda de data.');
  });

  describe('D5: a escolha que deixou de valer cai sozinha', () => {
    const caiu = (b: number, extra: Partial<DiaLivre_Serialize> = {}) => (e: Escolha_Deserialize[]) => ({ ...comoONucleo(e.filter((x) => x.bloco !== b)), cairam: [b], ...extra });

    it('o bloco acabou: "A tarde já acabou.", e as outras escolhas continuam', async () => {
      const f = falso((e) => comoONucleo(e));
      const { loja, c } = await aberta(f);
      await loja.escolher(1, 2001);
      await loja.escolher(2, 1001);
      const depois = comoONucleo([{ bloco: 2, assunto: 1001 }]);
      c.diaLivre.mockResolvedValueOnce({ ...depois, blocos: [depois.blocos[0], bloco(1, 'JaAcabou'), depois.blocos[2]], cairam: [1] });
      await loja.ler(); // o minuto virou
      expect(loja.estado().aviso).toBe('A tarde já acabou.');
      expect(loja.estado().escolhas).toEqual([{ bloco: 2, assunto: 1001 }]);
      // o aviso fica na releitura seguinte e sai na próxima escolha
      await loja.ler();
      expect(loja.estado().aviso).toBe('A tarde já acabou.');
      await loja.escolher(0, 2002);
      expect(loja.estado().aviso).toBeUndefined();
    });

    it('bloco com outro nome é "O bloco Plantão"', async () => {
      const { loja, c } = await aberta();
      await loja.escolher(1, 2001);
      const plantao = bloco(1, 'JaAcabou');
      c.diaLivre.mockResolvedValueOnce(lido({ blocos: [bloco(0), { ...plantao, bloco: { ...plantao.bloco, nome: 'Plantão' } }, bloco(2)], cairam: [1] }));
      await loja.ler();
      expect(loja.estado().aviso).toBe('O bloco Plantão já acabou.');
    });

    it('a própria escolha devolveu uma tarefa: diz qual assunto saiu', async () => {
      const { loja, c } = await aberta();
      await loja.escolher(1, 2001);
      c.diaLivre.mockImplementationOnce(async (...[, e]) => caiu(1)(e));
      await loja.escolher(2, 1001);
      expect(loja.estado().aviso).toBe('Leis de Newton saiu: agora está planejado para antes deste dia.');
      expect(loja.estado().escolhas).toEqual([{ bloco: 2, assunto: 1001 }]);
    });

    it('o plano mudou: na releitura, ou numa escolha depois de outra conexão gravar', async () => {
      const { loja, c, gravarFora } = await aberta();
      await loja.escolher(1, 2001);
      c.diaLivre.mockImplementationOnce(async (...[, e]) => caiu(1)(e));
      await loja.ler();
      expect(loja.estado().aviso).toBe('O plano mudou. Confira de novo.');
      await loja.escolher(1, 2001);
      gravarFora();
      c.diaLivre.mockImplementationOnce(async (...[, e]) => caiu(1)(e));
      await loja.escolher(2, 1001);
      expect(loja.estado().aviso).toBe('O plano mudou. Confira de novo.');
    });

    it('o mesmo assunto em dois blocos antes da resposta: ele continua no dia, então não diz que saiu', async () => {
      const { loja, c } = await aberta();
      await loja.escolher(1, 2001);
      c.diaLivre.mockImplementationOnce(async (...[, e]) => ({ ...comoONucleo(e.filter((x) => x.bloco !== 2)), cairam: [2] }));
      await loja.escolher(2, 2001);
      expect(loja.estado().aviso).toBe('O plano mudou. Confira de novo.');
    });

    it('o bloco que travou não diz que o assunto saiu', async () => {
      const { loja, c } = await aberta();
      await loja.escolher(1, 2001);
      const depois = comoONucleo([{ bloco: 2, assunto: 1001 }]);
      c.diaLivre.mockResolvedValueOnce({ ...depois, blocos: [depois.blocos[0], bloco(1, 'Travado'), depois.blocos[2]], cairam: [1] });
      await loja.escolher(2, 1001);
      expect(loja.estado().aviso).toBe('O plano mudou. Confira de novo.');
    });

    it('outra conexão grava enquanto o dia é lido: não é culpa da escolha, e a releitura não se perde', async () => {
      const { loja, c, gravarFora } = await aberta();
      await loja.escolher(1, 2001);
      c.diaLivre.mockImplementationOnce(async (...[, e]) => {
        gravarFora();
        return caiu(1)(e);
      });
      await loja.escolher(2, 1001);
      expect(loja.estado().aviso).toBe('O plano mudou. Confira de novo.');
      // o mesmo com a gravação numa leitura em que nada caiu: a seguinte ainda vê que o plano mudou
      await loja.escolher(1, 2001);
      c.diaLivre.mockImplementationOnce(async (...[, e]) => {
        gravarFora();
        return comoONucleo(e);
      });
      await loja.ler();
      c.diaLivre.mockImplementationOnce(async (...[, e]) => caiu(1)(e));
      await loja.escolher(2, 1001);
      expect(loja.estado().aviso).toBe('O plano mudou. Confira de novo.');
    });

    it('dois motivos na mesma leitura saem os dois', async () => {
      const { loja, c } = await aberta();
      await loja.escolher(1, 2001);
      const depois = comoONucleo([{ bloco: 2, assunto: 1001 }]);
      c.diaLivre.mockResolvedValueOnce({ ...depois, blocos: [depois.blocos[0], bloco(1, 'JaAcabou'), depois.blocos[2]], cairam: [1, 0] });
      await loja.ler();
      expect(loja.estado().aviso).toBe('A tarde já acabou. O plano mudou. Confira de novo.');
    });

    it('a releitura que passa na frente de uma escolha ainda conta como a resposta dela', async () => {
      const { loja, c } = await aberta();
      await loja.escolher(1, 2001);
      c.diaLivre.mockImplementationOnce(() => new Promise(() => undefined));
      void loja.escolher(2, 1001);
      c.diaLivre.mockImplementationOnce(async (...[, e]) => caiu(1)(e));
      await loja.ler();
      expect(loja.estado().aviso).toBe('Leis de Newton saiu: agora está planejado para antes deste dia.');
    });
  });

  it('tirar a tarefa do bloco e devolvê-la: ela está na lista, e o Aplicar volta a apagar', async () => {
    const com = (e: Escolha_Deserialize[]) => {
      const saiu = e.some((x) => x.bloco === 1 && x.assunto === null);
      return lido({ blocos: [bloco(0), bloco(1, 'Aberto', saiu ? [] : [LEIS]), bloco(2)], materias: saiu ? [fisica, mat] : [mat], muda: saiu });
    };
    const { loja } = await aberta(falso(com));
    await loja.escolher(1, null);
    const lista = () => opcoesDoBloco(loja.estado().lido as DiaLivre_Serialize, 1, '', NOMES, HOJE).flatMap((g) => g.items.map((i) => i.value));
    expect(lista()).toContain('2001');
    expect(podeAplicar(loja.estado())).toBe(true);
    await loja.escolher(1, 2001);
    expect(podeAplicar(loja.estado())).toBe(false);
  });

  it.each(['dia_passado', 'dia_nao_trocavel'])('a leitura com %s fecha o dia', async (codigo) => {
    const f = falso();
    f.c.diaLivre.mockRejectedValueOnce(codigo);
    const { loja } = await aberta(f);
    expect(loja.estado().fechado).toBe('Este dia não pode mais receber tarefas.');
    expect(podeAplicar(loja.estado())).toBe(false);
  });

  it('a falha ao ler aparece, apaga o Aplicar e sai quando a leitura volta', async () => {
    const { loja, c } = await aberta();
    await loja.escolher(1, 2001);
    c.diaLivre.mockRejectedValueOnce('sqlite');
    await loja.ler();
    expect(loja.estado().semLeitura).toBe('Não deu para ler o dia. Tente de novo.');
    expect(podeAplicar(loja.estado())).toBe(false);
    await loja.ler();
    expect(loja.estado().semLeitura).toBeUndefined();
    expect(podeAplicar(loja.estado())).toBe(true);
  });

  it.each([
    ['escolha_nao_vale', 'O plano mudou. Confira de novo.'],
    ['bloco_ja_acabou', 'A tarde já acabou.'],
    ['sqlite', 'Não deu para gravar. Tente de novo.'],
  ])('a gravação recusada com %s avisa, e dá para tentar de novo', async (codigo, frase) => {
    const { loja, c } = await aberta();
    await loja.escolher(1, 2001);
    await loja.escolher(2, 1001);
    c.planejarDia.mockRejectedValueOnce(codigo);
    if (codigo === 'bloco_ja_acabou') {
      // como o núcleo: a releitura traz o bloco acabado e a escolha dele em `cairam`
      const depois = comoONucleo([{ bloco: 2, assunto: 1001 }]);
      c.diaLivre.mockResolvedValueOnce({ ...depois, blocos: [depois.blocos[0], bloco(1, 'JaAcabou'), depois.blocos[2]], cairam: [1] });
    }
    expect(await loja.aplicar()).toBeUndefined();
    expect(loja.estado().aviso).toBe(frase);
    expect(podeAplicar(loja.estado())).toBe(true);
  });
});
