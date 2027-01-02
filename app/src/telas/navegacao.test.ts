import { describe, expect, it, vi } from 'vitest';

import { criarNavegacao } from './navegacao';

// O falso da loja da Semana e das ações do Hoje: só registra a ordem das chamadas.
function montar() {
  const ordem: string[] = [];
  const passo = (nome: string) => vi.fn(async (...a: unknown[]) => void ordem.push([nome, ...a].join(' ')));
  const loja = { estaSemana: passo('estaSemana'), irPara: passo('irPara'), voltar: passo('voltar'), reorganizada: passo('reorganizada'), tirarCartao: vi.fn(() => void ordem.push('tirarCartao')) };
  const deps = {
    loja,
    reler: passo('reler'),
    desfazer: passo('desfazer'),
    refazer: passo('refazer'),
    setAberta: vi.fn((item: string) => void ordem.push(`aberta ${item}`)),
    focarHoje: vi.fn(() => void ordem.push('focarHoje')),
    abrirConfiguracao: vi.fn(() => void ordem.push('abrirConfiguracao')),
    fecharAviso: vi.fn(),
    pedirRegistro: vi.fn((registrar: boolean) => void ordem.push(`registrar ${registrar}`)),
    perguntarDeNovo: vi.fn(() => void ordem.push('perguntarDeNovo')),
  };
  return { nav: criarNavegacao(deps), ordem, ...deps };
}

describe('criarNavegacao', () => {
  it('o item Calendário mostra a Semana de hoje, com o foco no título "Semana N"', () => {
    const { nav, ordem } = montar();
    nav.navegar('Calendário');
    expect(ordem).toEqual(['aberta Calendário', 'estaSemana true']);
  });

  it('o item Hoje volta ao Hoje, pede o foco no título e relê o dia, consultando de novo o "Ficou de ontem"', () => {
    const { nav, ordem } = montar();
    nav.navegar('Hoje');
    expect(ordem).toEqual(['aberta Hoje', 'focarHoje', 'perguntarDeNovo', 'reler']);
  });

  it('o item Configuração abre a tela do zero, foca o título e fecha o aviso do Hoje', () => {
    const { nav, ordem, fecharAviso } = montar();
    nav.navegar('Configuração');
    expect(ordem).toEqual(['aberta Configuração', 'abrirConfiguracao', 'focarHoje']);
    expect(fecharAviso).toHaveBeenCalledTimes(1);
  });

  it('o item Simulados abre a página, com o foco no título e sem a janela; com o pedido de registrar, leva o pedido', () => {
    const { nav, ordem, fecharAviso } = montar();
    nav.navegar('Simulados');
    expect(ordem).toEqual(['registrar false', 'aberta Simulados', 'focarHoje']);
    expect(fecharAviso).not.toHaveBeenCalled();
    ordem.length = 0;
    nav.navegar('Simulados', { registrar: true });
    expect(ordem).toEqual(['registrar true', 'aberta Simulados', 'focarHoje']);
    // quem fecha o aviso é a janela, ao abrir: sem categoria ela não abre, e o Desfazer fica
    expect(fecharAviso).not.toHaveBeenCalled();
  });

  it('o item Pendências abre a página, com o foco no título', () => {
    const { nav, ordem, fecharAviso } = montar();
    nav.navegar('Pendências');
    expect(ordem).toEqual(['aberta Pendências', 'focarHoje']);
    // o aviso segue: só se grava lembrete ali, e a gravação o troca
    expect(fecharAviso).not.toHaveBeenCalled();
  });

  it('as portas do Calendário: a Configuração abre com o que a pessoa pediu', () => {
    const { nav, abrirConfiguracao } = montar();
    nav.navegar('Configuração', { nova: 'atividade', dia: 2, bloco: 1 });
    expect(abrirConfiguracao).toHaveBeenLastCalledWith({ nova: 'atividade', dia: 2, bloco: 1 });
    // pelo menu, nada pedido
    nav.navegar('Configuração');
    expect(abrirConfiguracao).toHaveBeenLastCalledWith(undefined);
  });

  it('um dia escolhido no Mês (do Hoje ou da Semana) abre a Semana desse dia', () => {
    const { nav, ordem } = montar();
    nav.abrirSemana('2027-01-27');
    expect(ordem).toEqual(['aberta Calendário', 'irPara 2027-01-27']);
  });

  it('sair do Hoje para a Semana (menu ou Mês) fecha o aviso do Hoje: na volta, o Desfazer dele seria de outra mudança', () => {
    for (const sair of [(nav: ReturnType<typeof montar>['nav']) => nav.navegar('Calendário'), (nav: ReturnType<typeof montar>['nav']) => nav.abrirSemana('2027-01-27')]) {
      const { nav, fecharAviso } = montar();
      sair(nav);
      expect(fecharAviso).toHaveBeenCalledTimes(1);
    }
  });

  it('"Montar grade" volta ao Hoje vazio, com o foco no título', () => {
    const { nav, ordem } = montar();
    nav.montarGrade();
    expect(ordem).toEqual(['aberta Hoje', 'focarHoje']);
  });

  it('o desfazer e o refazer do Hoje tiram o cartão da Semana antes de gravar', async () => {
    const { nav, ordem } = montar();
    await nav.desfazerTudo();
    await nav.refazerTudo();
    expect(ordem).toEqual(['tirarCartao', 'desfazer', 'tirarCartao', 'refazer']);
  });

  it('o desfazer e o refazer da Semana relêem também o Hoje, com o "Ficou de ontem" consultado de novo depois de gravar', async () => {
    const { nav, ordem } = montar();
    await nav.voltarNaSemana('desfazer');
    await nav.voltarNaSemana('refazer');
    expect(ordem).toEqual(['voltar desfazer', 'perguntarDeNovo', 'reler', 'voltar refazer', 'perguntarDeNovo', 'reler']);
  });

  it('depois de aplicar na Semana: o cartão, a semana relida e também o Hoje (a gravação desta conexão não muda versao_dados)', async () => {
    const { nav, ordem } = montar();
    await nav.reorganizada('Terça à tarde virou Física só nesta semana: Nenhuma matéria mudou de data.');
    expect(ordem).toEqual(['reorganizada Terça à tarde virou Física só nesta semana: Nenhuma matéria mudou de data.', 'perguntarDeNovo', 'reler']);
  });

  it('gravar ou desfazer na Semana fecha o aviso do lembrete: o Desfazer dele já não seria do lembrete', async () => {
    const { nav, fecharAviso } = montar();
    await nav.reorganizada('Sábado virou folga na semana 2: Nenhuma matéria mudou de data.');
    expect(fecharAviso).toHaveBeenCalledTimes(1);
    await nav.voltarNaSemana('desfazer');
    expect(fecharAviso).toHaveBeenCalledTimes(2);
  });

  it('o texto do toast vai junto com o do cartão', async () => {
    const { nav, loja } = montar();
    await nav.reorganizada('Sábado virou folga na semana 2: Nenhuma matéria mudou de data.', 'Sábado virou folga');
    expect(loja.reorganizada).toHaveBeenCalledWith('Sábado virou folga na semana 2: Nenhuma matéria mudou de data.', 'Sábado virou folga');
  });
});
