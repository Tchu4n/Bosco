// Os dados do FigCraft ("Configuração — filas e histórico"), para a página de exemplo e os testes.
import type { Configuracao_Serialize, LinhaDaFila, SituacaoNaFila } from '../bindings';

const linha = (assunto: number, nome: string, blocos: number, situacao: SituacaoNaFila): LinhaDaFila => {
  const solto = !(typeof situacao === 'object' && 'Concluido' in situacao);
  return { assunto, nome, tipo: 'Aula', blocos, situacao, minimo_de_blocos: solto ? 1 : blocos, solto };
};

export const configuracaoExemplo: Configuracao_Serialize = {
  nome: 'ENEM 2027',
  inicio: '2027-01-04',
  reta_final: '2027-09-01',
  limite: '2027-11-07',
  materias: [
    { id: 1, nome: 'Matemática', icone: 'sigma', cor: 'materia/mat' },
    { id: 2, nome: 'Física', icone: 'atom', cor: 'materia/fis' },
    { id: 3, nome: 'Química', icone: 'flask', cor: 'materia/qui' },
  ],
  materia: 3,
  linhas: [
    linha(1, 'Matéria, corpo e objeto', 1, { Concluido: { dia: '2027-01-05' } }),
    linha(2, 'Mudanças de fase de agregação', 1, { Concluido: { dia: '2027-01-07' } }),
    linha(3, 'Substâncias e misturas', 1, { Proximo: { faltam: 1 } }),
    linha(4, 'Gráficos de mudança de fase', 1, 'Espera'),
    linha(5, 'Separação de misturas 1, 2 e 3', 2, 'Espera'),
    linha(6, 'Estequiometria', 4, 'Espera'),
  ],
  intervalos: [7, 30],
};
