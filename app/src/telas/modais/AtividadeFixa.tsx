import { Modal, Text, TextInput } from '@mantine/core';
import { CheckIcon, MoonIcon, SunHorizonIcon, SunIcon, TimerIcon, XIcon } from '@phosphor-icons/react';
import { useEffect, useRef, useState } from 'react';

import { commands, type Conteudo, type EfeitoNaRotina_Serialize, type MudancaNaRotina_Deserialize, type Rotina_Serialize } from '../../bindings';
import { BotaoAdesivo } from '../../componentes/BotaoAdesivo';
import { EfeitoDaGrade } from '../../componentes/EfeitoDaGrade';
import { fraseDaFalha } from '../frases-da-fila';
import { recusaDaFila } from '../frases-do-efeito';
import { fraseDaAcao } from '../frases-do-historico';
import { nomeDoDia, valeDesde } from '../frases-da-rotina';
import { agoraLocal } from '../hoje-do-banco';
import j from './JanelaDaMateria.module.css';
import c from './Modais.module.css';
import { propsDaJanela, Recusa, usarGravando } from './NaFila';

const ICONES_DOS_BLOCOS = [SunIcon, SunHorizonIcon, MoonIcon];
// pedem outra ação, além das que `recusaDaFila` conhece; o resto (banco, trava) deixa tentar de novo
const PEDEM_OUTRA_ACAO = ['dia_nao_trocavel', 'lote_vazio', 'nome_de_atividade_invalido'];

/** O dia (1 = segunda) e o bloco já marcados, quando a janela vem de uma célula. */
export type OndeDaAtividade = { dia?: number; bloco?: number };

type Props = {
  aberto: boolean;
  onde: OndeDaAtividade;
  rotina: Rotina_Serialize;
  /** Hoje (AAAA-MM-DD): as datas levam o ano quando não é o deste. */
  hoje: string;
  /** A versão e o minuto da leitura: virando um deles, o efeito é pedido de novo. */
  versao?: string;
  /** Grava, com o aviso do Desfazer; devolve o código da recusa (ou `lote_vazio`). */
  gravar: (m: MudancaNaRotina_Deserialize, aviso: string) => Promise<string | undefined>;
  aoFechar: () => void;
  aoIrParaOHoje: () => void;
};

/** "Nova atividade fixa" (docs/design/telas/Configuração — nova atividade fixa.png). Só desenha; os dias
 *  que abrem, o efeito e as recusas vêm do núcleo. */
export function AtividadeFixa({ aberto, ...props }: Props) {
  const [gravando, setGravando] = usarGravando(aberto);
  return (
    <Modal
      {...propsDaJanela(true, gravando, props.aoFechar)}
      opened={aberto}
      // o segundo clique de um duplo no botão que abre cairia fora e a fecharia
      closeOnClickOutside={false}
      title={
        <span className={c.ontemTitulo}>
          <TimerIcon size={28} aria-hidden />
          Nova atividade fixa
        </span>
      }
      size={638}
    >
      {/* O conteúdo só existe com o modal aberto: o formulário recomeça a cada abertura. */}
      <Formulario key={`${props.onde.dia}:${props.onde.bloco}`} {...props} gravando={gravando} setGravando={setGravando} />
    </Modal>
  );
}

type PropsDoFormulario = Omit<Props, 'aberto'> & { gravando: boolean; setGravando: (g: boolean) => void };
type Pedido = { chave: string; dados: string };

function Formulario({ onde, rotina, hoje, versao, gravar, aoFechar, aoIrParaOHoje, gravando, setGravando }: PropsDoFormulario) {
  const [nome, setNome] = useState('');
  const [bloco, setBloco] = useState(onde.bloco ?? 0);
  const [escolhidos, setEscolhidos] = useState(onde.dia === undefined ? [] : [onde.dia]);
  const oferecidos = rotina.celulas.filter((x) => x.bloco === bloco && x.de_estudo && x.abre).map((x) => x.dia);
  const dias = oferecidos.filter((d) => escolhidos.includes(d));
  // o dia que deixou de abrir sai da escolha, e não volta marcado se voltar a abrir
  if (!gravando && escolhidos.some((d) => !oferecidos.includes(d))) setEscolhidos(dias);

  const conteudo: Conteudo = { AtividadeFixa: nome.trim() };
  const mudanca: MudancaNaRotina_Deserialize = { Grade: { celulas: dias.map((dia) => ({ dia, bloco })), conteudo } };
  const completa = nome.trim() !== '' && dias.length > 0;
  const chave = completa ? JSON.stringify(mudanca) : '';
  // o efeito e a recusa valem para o que está escrito e para os dados lidos
  const dados = JSON.stringify([versao, hoje, rotina]);
  const [lido, setLido] = useState<Pedido & { efeito?: EfeitoNaRotina_Serialize; erro?: string }>();
  const [recusado, setRecusado] = useState<{ codigo: string; para?: Pedido }>();
  useEffect(() => {
    // gravando, a releitura já traz a grade nova: o efeito dela não interessa; o já lido não se pede de novo
    if (!chave || gravando || (lido?.chave === chave && lido.dados === dados)) return;
    let atual = true;
    commands.efeitoNaRotina(JSON.parse(chave) as MudancaNaRotina_Deserialize, agoraLocal()).then(
      (efeito) => atual && setLido({ chave, dados, efeito }),
      (e: unknown) => {
        if (!atual) return;
        setRecusado(undefined); // o erro de agora não fica atrás da recusa antiga
        setLido({ chave, dados, erro: String(e) });
      },
    );
    return () => void (atual = false);
  }, [chave, dados, gravando, lido]);

  const vale = (p?: Pedido) => p?.chave === chave && p.dados === dados;
  // só o nome mudando, o efeito de antes fica esmaecido; com outros dados, some
  const visto = gravando ? lido : chave && lido?.dados === dados ? lido : undefined;
  const velho = !gravando && visto !== undefined && visto.chave !== chave;
  const atual = vale(lido) ? lido : undefined;
  // a recusa vale para o que está à vista quando a resposta chega, não para o que foi enviado
  if (recusado && !recusado.para) setRecusado({ ...recusado, para: { chave, dados } });
  const recusa = recusado && (!recusado.para || vale(recusado.para)) ? recusado.codigo : undefined;
  const codigo = recusa ?? atual?.erro;
  const pode = atual?.efeito !== undefined && !gravando && (recusa === undefined || (recusaDaFila(recusa, '') === '' && !PEDEM_OUTRA_ACAO.includes(recusa)));
  const erroDoNome = codigo === 'nome_de_atividade_invalido' ? fraseDaFalha(codigo) : undefined;
  const falha =
    codigo === 'lote_vazio'
      ? dias.length > 0 && dias.every((d) => JSON.stringify(rotina.celulas.find((x) => x.dia === d && x.bloco === bloco)?.conteudo) === JSON.stringify(conteudo))
        ? `A grade já tem ${nome.trim()} aí: nada muda.`
        : 'Não há mais um dia em que essa mudança valeria.'
      : codigo === 'dia_nao_trocavel'
        ? 'Um dos dias deixou de ser de estudo: escolha de novo.'
        : recusa === undefined
          ? 'Não deu para calcular o efeito.'
          : codigo && fraseDaFalha(codigo);

  const campo = useRef<HTMLInputElement>(null);
  useEffect(() => {
    if (erroDoNome) campo.current?.focus();
  }, [erroDoNome]);
  // o dia com o foco sumiu (a IA, a virada do dia): o foco não fica no vazio
  const quais = oferecidos.join();
  const antes = useRef(quais);
  useEffect(() => {
    if (antes.current !== quais && document.activeElement === document.body) campo.current?.focus();
    antes.current = quais;
  }, [quais]);

  const travado = useRef(false); // vale já no segundo Enter, antes de o botão redesenhar
  async function criar() {
    if (!pode || travado.current) return;
    travado.current = true;
    setGravando(true);
    setRecusado(undefined);
    const mudam = dias.filter((d) => JSON.stringify(rotina.celulas.find((x) => x.dia === d && x.bloco === bloco)?.conteudo) !== JSON.stringify(conteudo));
    // a mesma frase da linha que o Histórico vai mostrar
    const aviso = fraseDaAcao(
      mudam.length === 1 ? { MudouRotina: { dia: mudam[0], bloco: rotina.blocos[bloco] ?? null, conteudo, materia: null } } : { PosNaGrade: { conteudo, materia: null, dias: mudam.length } },
      hoje,
    );
    const falhou = await gravar(mudanca, aviso);
    travado.current = false;
    if (falhou === undefined) return aoFechar();
    setGravando(false);
    setRecusado({ codigo: falhou });
  }

  const parado = { 'aria-disabled': gravando || undefined, 'data-disabled': gravando || undefined };
  return (
    <form
      className={c.campos}
      onSubmit={(e) => {
        e.preventDefault();
        void criar();
      }}
    >
      <TextInput label="Nome" data-autofocus ref={campo} error={erroDoNome && <span role="alert">{erroDoNome}</span>} value={nome} maxLength={24} readOnly={gravando} onChange={(e) => setNome(e.currentTarget.value)} />
      <div>
        <div className={c.rotulo} id="rotulo-dias">
          Dias
        </div>
        <div className={c.tipos} role="group" aria-labelledby="rotulo-dias">
          {oferecidos.map((d) => {
            const marcado = dias.includes(d);
            return (
              <BotaoAdesivo key={d} type="button" Icone={marcado ? CheckIcon : XIcon} tamanhoSelo={22} tipo={marcado ? 'ligado' : 'normal'} aria-pressed={marcado} aria-label={nomeDoDia(d)} {...parado} onClick={() => !gravando && setEscolhidos(marcado ? dias.filter((x) => x !== d) : [...dias, d])}>
                {nomeDoDia(d).slice(0, 3)}
              </BotaoAdesivo>
            );
          })}
        </div>
        {oferecidos.length === 0 && <Text className={c.dica}>{rotina.nada_abre ? 'Não há mais dias de conteúdo: a grade não muda mais.' : 'Nenhum dia deste bloco pode mudar.'}</Text>}
      </div>
      <div>
        <div className={c.rotulo} id="rotulo-bloco">
          Bloco
        </div>
        <div className={c.tipos} role="group" aria-labelledby="rotulo-bloco">
          {rotina.blocos.map((nomeDoBloco, i) => (
            <BotaoAdesivo key={i} type="button" Icone={ICONES_DOS_BLOCOS[Math.min(i, 2)]} tamanhoSelo={22} tipo={bloco === i ? 'ligado' : 'normal'} aria-pressed={bloco === i} {...parado} onClick={() => !gravando && setBloco(i)}>
              {nomeDoBloco}
            </BotaoAdesivo>
          ))}
        </div>
      </div>
      {visto?.efeito?.desde && (
        <Text className={c.dica} data-velho={velho || undefined}>
          {valeDesde(visto.efeito.desde, hoje)}
        </Text>
      )}
      <EfeitoDaGrade efeito={visto?.efeito} hoje={hoje} naoTerminam={rotina.fim.nao_terminam.length > 0} velho={velho} />
      <div className={`${c.rodape} ${c.rodapeFixo} ${j.rodape}`}>
        <div className={j.avisos}>
          {codigo !== undefined && !erroDoNome && <Recusa codigo={codigo} falha={falha} aoIrParaOHoje={() => (aoFechar(), aoIrParaOHoje())} />}
        </div>
        <BotaoAdesivo type="button" tipo="cancelar" Icone={XIcon} {...parado} onClick={() => !gravando && aoFechar()}>
          Cancelar
        </BotaoAdesivo>
        {/* desligado sem `disabled`: o foco não cai no vazio enquanto grava */}
        <BotaoAdesivo type="submit" tipo="aceitar" Icone={CheckIcon} aria-disabled={!pode || undefined} data-disabled={!pode || undefined}>
          Criar atividade
        </BotaoAdesivo>
      </div>
    </form>
  );
}
