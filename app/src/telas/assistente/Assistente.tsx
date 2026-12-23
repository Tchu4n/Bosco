import { Alert, Text, Title } from '@mantine/core';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { CaretLeftIcon, CaretRightIcon, CheckIcon, XIcon } from '@phosphor-icons/react';
import { useCallback, useEffect, useRef, useState } from 'react';

import { commands, type Conferencia_Serialize, type Previa_Serialize, type Rascunho_Serialize } from '../../bindings';
import { BotaoAdesivo } from '../../componentes/BotaoAdesivo';
import { BotoesDaJanela } from '../../componentes/BotoesDaJanela';
import c from './Assistente.module.css';
import { Assuntos } from './Assuntos';
import { Datas } from './Datas';
import { Dia } from './Dia';
import { esperarAntesDeFechar, Gravador } from './gravador';
import { Materias } from './Materias';
import type { PropsPasso } from './passo';
import { Perfil } from './Perfil';
import { Previa } from './Previa';
import { Resumo } from './Resumo';
import { mensagemDoErro } from './textos';

const PASSOS = [
  { titulo: 'Como te chamamos?', para: 'O Bosco usa seu nome nas saudações e lembra do seu aniversário.', Corpo: Perfil },
  { titulo: 'Para quando é o plano?', para: 'Com o início e a data limite, o Bosco calcula quanto tempo você tem para cada matéria.', Corpo: Datas },
  { titulo: 'O que você vai estudar?', para: 'Cada matéria ganha uma fila de assuntos e um lugar na sua semana.', Corpo: Materias },
  { titulo: 'Como é o seu dia de estudo?', para: 'Seus blocos e dias dizem quanto tempo cabe por semana.', Corpo: Dia },
  { titulo: 'De onde vêm os assuntos?', para: 'Os assuntos de cada matéria formam a fila que o Bosco encaixa na sua semana.', Corpo: Assuntos },
] as const;
const RESUMO = 6;
/** Só estes passos podem ser pulados (spec: o Perfil, o Dia e os Assuntos). */
const PODE_PULAR = [1, 4, 5];

type Props = {
  rascunho: Rascunho_Serialize;
  /** "Sair" (o X): o rascunho já está gravado; o app volta ao Hoje vazio. */
  aoSair: (rascunho: Rascunho_Serialize) => void;
  /** O plano foi criado (`comecar` deu certo); o app decide a tela pelo `hoje`. */
  aoComecar: () => void | Promise<void>;
  /** A hora do dia (0 a 23) da saudação; sem ela, a de agora. */
  hora?: number;
};

const textoDoErro = (e: unknown, padrao: string) => (typeof e === 'string' ? mensagemDoErro(e) : padrao);

/** O assistente inicial (docs/sistema/assistente-inicial.md): perguntas à esquerda, prévia à
 *  direita. Só desenha e chama os comandos: gravar, prévia e Começar são do núcleo. */
export function Assistente({ rascunho, aoSair, aoComecar, hora }: Props) {
  const [r, setR] = useState(rascunho);
  const rAtual = useRef(rascunho);
  const [conferencia, setConferencia] = useState<Conferencia_Serialize>();
  const conferenciaAtual = useRef<Conferencia_Serialize | undefined>(undefined);
  const [falha, setFalha] = useState<string>();
  const falhaAtual = useRef<string | undefined>(undefined);
  const [invalidos, setInvalidos] = useState<ReadonlySet<string>>(new Set());
  const [previa, setPrevia] = useState<Previa_Serialize>();
  const [falhaPrevia, setFalhaPrevia] = useState(false);
  const [avisoDeComando, setAvisoDeComando] = useState<string>();
  const [ocupado, setOcupado] = useState(false);
  const [erroDoComecar, setErroDoComecar] = useState<string>();
  const titulo = useRef<HTMLHeadingElement>(null);
  const primeiraVez = useRef(true);
  const primeiraPrevia = useRef(true);

  const [gravador] = useState(
    () =>
      new Gravador<Rascunho_Serialize>(
        (x) => commands.salvarRascunho(x),
        (conf) => {
          conferenciaAtual.current = conf;
          falhaAtual.current = undefined;
          setConferencia(conf);
          setFalha(undefined);
        },
        (e) => {
          conferenciaAtual.current = undefined;
          falhaAtual.current = textoDoErro(e, 'Não deu para guardar suas respostas neste computador.');
          setConferencia(undefined);
          setFalha(falhaAtual.current);
        },
      ),
  );

  // grava na hora ao abrir (a conferência do passo vem da resposta) e ao fechar a janela
  useEffect(() => {
    gravador.agendar(rAtual.current);
    void gravador.descarregar();
    const fechar = () => void gravador.descarregar();
    window.addEventListener('pagehide', fechar);
    // fechar a janela espera a gravação terminar (no máximo 1,5 s); fora do Tauri não há janela para vigiar
    let soltar: (() => void) | undefined;
    let vivo = true;
    try {
      const janela = getCurrentWindow();
      void janela
        .onCloseRequested(async (e) => {
          e.preventDefault();
          await esperarAntesDeFechar(() => gravador.descarregar(), 1500);
          await janela.destroy();
        })
        .then((f) => (vivo ? (soltar = f) : f()))
        .catch(() => undefined);
    } catch {
      /* sem janela do Tauri */
    }
    return () => {
      vivo = false;
      soltar?.();
      window.removeEventListener('pagehide', fechar);
    };
  }, [gravador]);

  const mudar = useCallback(
    (f: (x: Rascunho_Serialize) => Rascunho_Serialize) => {
      rAtual.current = f(rAtual.current);
      setR(rAtual.current);
      gravador.agendar(rAtual.current);
    },
    [gravador],
  );

  // a prévia vem do núcleo; resposta de uma mudança antiga não vale
  useEffect(() => {
    let atual = true;
    const atraso = primeiraPrevia.current ? 0 : 150;
    primeiraPrevia.current = false;
    const espera = setTimeout(() => {
      commands.previa(r).then(
        (p) => {
          if (!atual) return;
          setPrevia(p);
          setFalhaPrevia(false);
        },
        () => atual && setFalhaPrevia(true), // fica a prévia anterior
      );
    }, atraso);
    return () => {
      atual = false;
      clearTimeout(espera);
    };
  }, [r]);

  useEffect(() => {
    if (primeiraVez.current) primeiraVez.current = false;
    else titulo.current?.focus();
  }, [r.passo]);

  const marcar = useCallback((id: string, ruim: boolean) => {
    setInvalidos((antes) => {
      if (antes.has(id) === ruim) return antes;
      const depois = new Set(antes);
      if (ruim) depois.add(id);
      else depois.delete(id);
      return depois;
    });
  }, []);

  function irPara(passo: number) {
    setInvalidos(new Set());
    setAvisoDeComando(undefined);
    setErroDoComecar(undefined);
    conferenciaAtual.current = undefined; // a conferência é do passo de antes
    setConferencia(undefined);
    mudar((x) => ({ ...x, passo }));
    void gravador.descarregar();
  }

  async function continuar() {
    await gravador.descarregar();
    if (conferenciaAtual.current === undefined || conferenciaAtual.current.erros.length > 0) return;
    irPara(rAtual.current.passo + 1);
  }

  async function sair() {
    await gravador.descarregar();
    if (falhaAtual.current !== undefined) return; // a gravação falhou: a tela já avisa, e nada se perde
    aoSair(rAtual.current);
  }

  async function comecar() {
    setOcupado(true);
    setErroDoComecar(undefined);
    await gravador.descarregar();
    try {
      await commands.comecar(rAtual.current);
      gravador.encerrar(); // nenhuma gravação atrasada pode recriar o rascunho que o Começar apagou
      await aoComecar();
    } catch (e) {
      setErroDoComecar(textoDoErro(e, 'Não deu para criar o plano. Suas respostas continuam guardadas.'));
      setOcupado(false);
    }
  }

  const passo = Math.min(Math.max(r.passo, 1), RESUMO);
  const resumo = passo === RESUMO;
  const erros = conferencia?.erros ?? [];
  // com falha de gravação o botão fica ligado: é a nova tentativa (a resposta continua esperando para ser gravada)
  const podeContinuar = invalidos.size === 0 && (falha !== undefined || (conferencia !== undefined && erros.length === 0));
  const propsDoPasso: PropsPasso = { r, mudar, erros, avisos: conferencia?.avisos ?? [], marcar, previa, materiasComErro: conferencia?.materias_com_erro ?? [], avisar: setAvisoDeComando };
  const Corpo = resumo ? undefined : PASSOS[passo - 1].Corpo;

  return (
    <div className={c.tela}>
      <div className={c.janela} data-tauri-drag-region>
        <BotoesDaJanela />
      </div>
      <div className={c.perguntas} onBlurCapture={() => void gravador.descarregar()}>
        <header className={c.topo} data-tauri-drag-region>
          {resumo ? (
            <span className={c.indicador}>Tudo pronto</span>
          ) : (
            <div className={c.indicador}>
              <span className={c.barras} aria-hidden>
                {PASSOS.map((_, i) => (
                  <span key={i} className={c.barra} data-feito={i < passo || undefined} />
                ))}
              </span>
              {passo} de 5
            </div>
          )}
          <button type="button" className={`${c.sair} foco`} aria-label="Sair do assistente" onClick={() => void sair()}>
            <XIcon size={16} weight="bold" />
          </button>
        </header>

        <Title order={1} className={c.titulo} ref={titulo} tabIndex={-1}>
          {resumo ? 'Seu plano está pronto' : PASSOS[passo - 1].titulo}
        </Title>
        <Text className={c.para}>{resumo ? 'Confira o que veio pronto antes de começar.' : PASSOS[passo - 1].para}</Text>

        {falha && (
          <Alert className={c.aviso} title="Algo deu errado">
            {falha}
          </Alert>
        )}

        {avisoDeComando && (
          <Alert className={c.aviso} title="Algo deu errado">
            {avisoDeComando}
          </Alert>
        )}
        {falhaPrevia && (
          <Alert className={c.aviso} title="Algo deu errado">
            Não deu para montar a prévia do plano agora. Suas respostas continuam guardadas.
          </Alert>
        )}

        <div className={c.corpo}>
          {Corpo && <Corpo key={passo} {...propsDoPasso} />}
          {resumo && <Resumo r={r} previa={previa} erros={erros} aoAjustar={irPara} />}
          {erroDoComecar && (
            <Alert className={c.aviso} title="Não deu para começar">
              {erroDoComecar}
            </Alert>
          )}
        </div>

        <footer className={c.rodape}>
          {passo > 1 && (
            <BotaoAdesivo type="button" tamanhoSelo={22} Icone={CaretLeftIcon} onClick={() => irPara(passo - 1)} disabled={ocupado}>
              Voltar
            </BotaoAdesivo>
          )}
          <span className={c.espaco} />
          {PODE_PULAR.includes(passo) && (
            <BotaoAdesivo type="button" tamanhoSelo={22} Icone={CaretRightIcon} onClick={() => irPara(passo + 1)}>
              Pular por enquanto
            </BotaoAdesivo>
          )}
          {resumo ? (
            <BotaoAdesivo type="button" tipo="aceitar" tamanhoSelo={22} Icone={CheckIcon} disabled={ocupado || (conferencia?.erros.length ?? 1) > 0 || falha !== undefined} onClick={() => void comecar()}>
              Começar
            </BotaoAdesivo>
          ) : (
            <BotaoAdesivo type="button" tipo="aceitar" tamanhoSelo={22} Icone={CaretRightIcon} disabled={!podeContinuar} onClick={() => void continuar()}>
              Continuar
            </BotaoAdesivo>
          )}
        </footer>
      </div>
      <Previa previa={previa} r={r} passo={passo} hora={hora ?? new Date().getHours()} />
    </div>
  );
}
