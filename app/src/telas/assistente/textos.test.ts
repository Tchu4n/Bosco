import { describe, expect, it } from 'vitest';

import type { MateriaDoRascunho } from '../../bindings';
import { erroDaMateria, mensagemDoErro } from './textos';

const m = (nome: string, marcada = true): MateriaDoRascunho => ({ nome, icone: 'atom', cor: 'materia/fis', marcada, assuntos: [] });

describe('mensagens de erro', () => {
  it('traduz cada código fixo para uma frase', () => {
    expect(mensagemDoErro('sem_materia')).toBe('Escolha pelo menos uma matéria.');
    expect(mensagemDoErro('limite_antes_do_inicio')).toBe('A data limite precisa ser depois do início.');
    expect(mensagemDoErro('nome_de_materia_invalido')).toBe('O nome da matéria precisa ter de 1 a 24 caracteres.');
  });

  it('código desconhecido vira uma frase genérica, sem mostrar o código', () => {
    expect(mensagemDoErro('algo_novo')).toBe('Não deu para conferir esta etapa.');
  });
});

describe('erro de cada matéria', () => {
  it('acha a matéria repetida (a segunda) e a de nome inválido', () => {
    const lista = [m('Física'), m('Química'), m(' Física '), m(''), m('x'.repeat(25)), m('Física', false)];
    expect(lista.map((x, i) => erroDaMateria(lista, i))).toEqual([undefined, undefined, 'repetido', 'invalido', 'invalido', undefined]);
  });
});
