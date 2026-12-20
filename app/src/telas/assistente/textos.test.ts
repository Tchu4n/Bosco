import { describe, expect, it } from 'vitest';

import { mensagemDoErro, passoDoErro } from './textos';

describe('mensagens de erro', () => {
  it('traduz cada código fixo para uma frase', () => {
    expect(mensagemDoErro('sem_materia')).toBe('Escolha pelo menos uma matéria.');
    expect(mensagemDoErro('limite_antes_do_inicio')).toBe('A data limite precisa ser depois do início.');
    expect(mensagemDoErro('nome_de_materia_invalido')).toBe('O nome da matéria precisa ter de 1 a 24 caracteres.');
  });

  it('código desconhecido vira uma frase genérica, sem mostrar o código', () => {
    // os códigos que os comandos do assistente devolvem (`Erro::tipo`), que antes caíam na frase padrão
    expect(mensagemDoErro('ja_tem_plano')).toBe('Já existe um plano criado.');
    expect(mensagemDoErro('io')).toBe('Não deu para guardar suas respostas neste computador.');
    expect(mensagemDoErro('algo_novo')).toBe('Não deu para conferir esta etapa.');
  });
});

describe('passo de cada erro', () => {
  it('leva o Ajustar do Resumo ao passo certo', () => {
    expect(passoDoErro('nome_longo')).toBe(1);
    expect(passoDoErro('aniversario_invalido')).toBe(1);
    expect(passoDoErro('sem_data_limite')).toBe(2);
    expect(passoDoErro('limite_antes_do_inicio')).toBe(2);
    expect(passoDoErro('sem_materia')).toBe(3);
    expect(passoDoErro('nome_de_materia_repetido')).toBe(3);
    expect(passoDoErro('blocos_sobrepostos')).toBe(4);
    expect(passoDoErro('sem_dia')).toBe(4);
    expect(passoDoErro('algo_novo')).toBeUndefined();
  });
});
