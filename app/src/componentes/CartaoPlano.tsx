import { Alert, TextInput } from '@mantine/core';
import { CheckIcon, FlagBannerIcon, InfoIcon, WarningIcon, XIcon } from '@phosphor-icons/react';
import { useCallback, useEffect, useRef, useState, type Ref } from 'react';

import { commands, type DadosDoPlano_Serialize, type EfeitoNoPlano_Serialize, type MudancaNoPlano, type Rotina_Serialize } from '../bindings';
import { CampoData } from '../telas/assistente/Campos';
import { textoDaData } from '../telas/assistente/formato-data';
import { gravarAoFechar } from '../telas/assistente/gravador';
import c from '../telas/Configuracao.module.css';
import { fraseDaRecusaDoPlano, frasesDasDatas, type LinhaDoEfeito } from '../telas/frases-do-plano';
import { recusaDaFila } from '../telas/frases-do-efeito';
import { agoraLocal } from '../telas/hoje-do-banco';
import { data } from '../telas/modais/aplicar-a-troca';
import { Recusa } from '../telas/modais/NaFila';
import m from '../telas/modais/Modais.module.css';
import blocoCss from './Bloco.module.css';
import { BotaoAdesivo } from './BotaoAdesivo';
import { Chave } from './Chave';
import { Selo } from './Selo';

type Props = {
  plano: DadosDoPlano_Serialize;
  /** Hoje (AAAA-MM-DD): as datas levam o ano quando não é o deste. */
  hoje: string;
  /** A versão e o minuto da leitura: o efeito é pedido de novo. */
  versao: string | undefined;
  /** A da Grade: gravada daqui mesmo, a versão não muda e o efeito é outro. */
  rotina: Rotina_Serialize;
  /** Grava o nome ou as datas, com o aviso do Desfazer; devolve o código da recusa. */
  aoGravar: (m: MudancaNoPlano) => Promise<string | undefined>;
  /** O que ficou por gravar, numa frase, para quem está fora do cartão; `undefined` quando nada. */
  aoAvisar?: (frase: string | undefined) => void;
  aoIrParaOHoje: () => void;
  ref?: Ref<HTMLElement>;
};

/** O que a pessoa escolheu e ainda não gravou; na reta final, `null` é desligada. */
type Escolha = { inicio?: string; limite?: string; reta?: string | null };
/** Só o que muda: a data igual à gravada, ou de um campo que fechou, não fica guardada para depois. A reta final igual à
 *  gravada fica se outra data limite a levaria junto, menos a que já começou. */
function soOQueMuda({ inicio, limite, reta }: Escolha, plano: DadosDoPlano_Serialize, hoje: string): Escolha {
  const nova: Escolha = {};
  if (inicio !== undefined && plano.inicio_abre && inicio !== plano.inicio) nova.inicio = inicio;
  if (limite !== undefined && plano.limite_abre && limite !== plano.limite) nova.limite = limite;
  const parada = nova.limite !== undefined && plano.reta_final !== null && plano.reta_final > hoje;
  if (reta !== undefined && plano.reta_abre && (reta !== plano.reta_final || parada)) nova.reta = reta;
  return nova;
}

type Lido = { chave: string; dados: string; efeito?: EfeitoNoPlano_Serialize; erro?: string };

// a frase da data pela metade, ao sair do campo, empurraria o botão antes do clique
const semBlur = (e: { preventDefault: () => void }) => e.preventDefault();

// o último cartão montado: a resposta que chega a um já substituído não avisa mais nada
let montado: object | undefined;

const aviso = (codigo: string | undefined) => (codigo === undefined ? undefined : `Plano: ${fraseDaRecusaDoPlano(codigo)}`);

/** O cartão Plano: o nome grava como no Perfil; as datas, só depois de a pessoa ver o efeito. */
export function CartaoPlano({ plano, hoje, versao, rotina, aoGravar, aoAvisar, aoIrParaOHoje, ref }: Props) {
  // o nome, como no Perfil
  const [nome, setNome] = useState(plano.nome);
  const [pendente, setPendente] = useState<string>(); // o nome do último pedido que ainda não terminou
  const gravado = useRef(plano.nome); // o último que se sabe gravado
  const lido = useRef(plano.nome);
  const visto = useRef(plano.nome); // a última leitura já passada ao campo
  useEffect(() => {
    lido.current = plano.nome;
    if (pendente !== undefined || plano.nome === visto.current) return;
    const antes = gravado.current;
    visto.current = gravado.current = plano.nome;
    setNome((n) => (n === antes ? plano.nome : n));
  }, [plano.nome, pendente]);
  const [recusaDoNome, setRecusaDoNome] = useState<string>();
  const fila = useRef(Promise.resolve()); // os pedidos, um por vez; também diz qual cartão é este
  useEffect(() => {
    montado = fila;
  }, []);

  function salvarNome() {
    // o Enter seguido de sair do campo não grava duas vezes
    if (nome === pendente) return;
    setPendente(nome);
    const meu: Promise<void> = (fila.current = fila.current.then(async () => {
      const mudou = nome !== gravado.current;
      const antes = lido.current;
      const codigo = mudou ? await aoGravar({ Nome: nome }) : undefined;
      if (mudou && codigo === undefined) {
        gravado.current = nome;
        visto.current = antes; // mais velha que o gravado: se a releitura falhar, não volta ao campo
      }
      if (fila.current !== meu) return;
      setPendente(undefined);
      setRecusaDoNome(codigo); // recusado, o digitado fica no campo
      // o cartão pode já ter saído da tela
      if (montado === fila) aoAvisar?.(aviso(codigo));
    }));
  }
  // o sistema fecha a janela (Alt+F4) sem tirar o foco do campo
  const salvarAtual = useRef(salvarNome);
  useEffect(() => {
    salvarAtual.current = salvarNome;
  });
  useEffect(
    () =>
      gravarAoFechar(() => {
        salvarAtual.current();
        return fila.current;
      }),
    [],
  );
  useEffect(() => aoAvisar?.(aviso(recusaDoNome)), [recusaDoNome, aoAvisar]);

  // as datas
  const [guardada, setEscolha] = useState<Escolha>({});
  const escolha = soOQueMuda(guardada, plano, hoje);
  // a que deixou de mudar não volta quando as gravadas mudarem
  if (Object.keys(escolha).length !== Object.keys(guardada).length) setEscolha(escolha);
  const [vez, setVez] = useState({ campos: 0, reta: 0 }); // remonta os campos: o texto pela metade sai
  const [ruins, setRuins] = useState<ReadonlySet<string>>(new Set()); // os campos com texto que não vale
  // estável: o campo refaz os efeitos dele quando `marcar` muda
  const marcar = useCallback((id: string, ruim: boolean) => {
    setRuins((antes) => {
      if (antes.has(id) === ruim) return antes;
      const agora = new Set(antes);
      if (ruim) agora.add(id);
      else agora.delete(id);
      return agora;
    });
  }, []);
  const [efeitoLido, setLido] = useState<Lido>();
  const [recusa, setRecusa] = useState<string>();
  const [gravando, setGravando] = useState(false);
  const travado = useRef(false); // vale já no segundo Enter, antes de o botão redesenhar

  const inicio = escolha.inicio ?? plano.inicio;
  const limite = escolha.limite ?? plano.limite;
  const retaNoCampo = escolha.reta === undefined ? plano.reta_final : escolha.reta;
  // a reta final que a pessoa não mudou vai `Junto` com a data limite
  const junto = escolha.reta === undefined;
  const datas = { inicio, limite, reta_final: junto ? ('Junto' as const) : escolha.reta ? { Em: escolha.reta } : ('Sem' as const) };
  const mudou = inicio !== plano.inicio || limite !== plano.limite || !junto;
  const chave = mudou && ruins.size === 0 ? JSON.stringify({ Datas: datas }) : null;
  const dados = JSON.stringify([versao, hoje, plano, rotina]);

  useEffect(() => {
    // gravando, a releitura já traz as datas novas; o que já foi lido destes dados não se pede de novo
    if (chave === null || gravando || (efeitoLido?.chave === chave && efeitoLido.dados === dados)) return;
    let atual = true;
    commands.efeitoNoPlano(JSON.parse(chave) as MudancaNoPlano, agoraLocal()).then(
      (efeito) => {
        if (!atual) return;
        setRecusa(undefined);
        setLido({ chave, dados, efeito });
      },
      (e: unknown) => {
        if (!atual) return;
        setRecusa(undefined);
        setLido({ chave, dados, erro: String(e) });
      },
    );
    return () => void (atual = false);
  }, [chave, dados, gravando, efeitoLido]);

  const lida = efeitoLido?.chave === chave && (efeitoLido.dados === dados || gravando) ? efeitoLido : undefined;
  // até a resposta nova chegar, o efeito de antes fica, esmaecido
  const naTela = mudou || ruins.size > 0 ? efeitoLido : undefined;
  const velho = naTela !== undefined && lida === undefined;
  // a recusa que o app conhece pede outra escolha; a falha do banco deixa tentar de novo
  const pode = lida?.efeito !== undefined && !gravando && (recusa === undefined || recusaDaFila(recusa, '') === '');
  const linhas: LinhaDoEfeito[] = naTela?.efeito
    ? frasesDasDatas(plano, (JSON.parse(naTela.chave) as { Datas: typeof datas }).Datas, naTela.efeito, hoje, rotina.fim.nao_terminam.length > 0)
    : lida?.erro === 'lote_vazio'
      ? [{ texto: 'Nada muda no plano com essa data.' }]
      : [];
  const vermelho = linhas.some((l) => l.vermelha);
  const codigo = recusa ?? (lida?.erro === 'lote_vazio' ? undefined : lida?.erro);

  const escolher = (nova: Escolha) => {
    setRecusa(undefined);
    setEscolha((e) => ({ ...e, ...nova }));
  };
  // a reta final ligada que ainda não tem data, e a data de antes de desligar
  const [semData, setSemData] = useState(false);
  const retaDeAntes = useRef<string>(undefined);
  const grupoDaReta = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (semData) grupoDaReta.current?.querySelector('input')?.focus();
  }, [semData]);
  const retaLigada = retaNoCampo !== null || semData;
  function alternarReta() {
    if (retaLigada) {
      retaDeAntes.current = escolha.reta ?? undefined;
      setSemData(false);
      escolher({ reta: null });
      setVez((v) => ({ ...v, reta: v.reta + 1 }));
    } else if (retaDeAntes.current === undefined && plano.reta_final === null) {
      setSemData(true);
      marcar('plano-reta', true); // sem data não há o que mudar
    } else escolher({ reta: retaDeAntes.current }); // sem outra escolha, volta a gravada
  }
  const limpar = () => {
    setSemData(false);
    retaDeAntes.current = undefined;
    setEscolha({});
    setLido(undefined);
    setRecusa(undefined);
    setVez((v) => ({ ...v, campos: v.campos + 1 }));
  };

  async function mudarDatas(cartao: HTMLElement | null) {
    if (!pode || travado.current) return;
    travado.current = true;
    setGravando(true);
    setRecusa(undefined);
    const falha = await aoGravar({ Datas: datas });
    travado.current = false;
    setGravando(false);
    if (falha !== undefined) return setRecusa(falha);
    limpar();
    // o botão sumiu: o foco não fica no vazio
    if (document.activeElement === document.body) cartao?.focus();
  }

  // o efeito empurra os botões para baixo da borda em tela pequena
  const botoes = useRef<HTMLDivElement>(null);
  const chaveLida = efeitoLido?.chave; // só na escolha nova: a cada minuto o efeito é relido
  useEffect(() => {
    if (chaveLida || recusa) botoes.current?.scrollIntoView({ block: 'nearest' });
  }, [chaveLida, recusa]);

  const terminou = `O plano terminou em ${data(plano.limite, hoje)}`;
  /** O campo de uma data que não muda mais, com o motivo. */
  const fechado = (rotulo: string, valor: string, motivo: string) => (
    <TextInput className={c.fechado} label={rotulo} value={valor} description={motivo} inputWrapperOrder={['label', 'input', 'description', 'error']} readOnly aria-disabled />
  );

  return (
    <section className={`${blocoCss.bloco} ${c.cartao} foco`} aria-labelledby="titulo-plano" ref={ref} tabIndex={-1}>
      <h2 className={blocoCss.etiqueta} id="titulo-plano">
        <Selo Icone={FlagBannerIcon} cor="var(--selo-metas)" />
        Plano
      </h2>
      {/* gravando, o que se digitasse seria trocado pelo gravado */}
      <div className={`${c.perfil} ${c.plano}`} inert={gravando}>
        <TextInput
          label="Nome do plano"
          value={nome}
          error={recusaDoNome !== undefined ? fraseDaRecusaDoPlano(recusaDoNome) : undefined}
          onChange={(e) => {
            setRecusaDoNome(undefined);
            setNome(e.currentTarget.value);
          }}
          onBlur={salvarNome}
          onKeyDown={(e) => e.key === 'Enter' && salvarNome()}
        />
        {plano.inicio_abre ? (
          <CampoData key={`inicio-${vez.campos}`} id="plano-inicio" rotulo="Início" placeholder="dia / mês / ano" valor={textoDaData(inicio)} marcar={marcar} aoLer={(d) => d && escolher({ inicio: d })} />
        ) : (
          fechado('Início', textoDaData(plano.inicio), 'O plano já começou')
        )}
        {plano.limite_abre ? (
          <CampoData key={`limite-${vez.campos}`} id="plano-limite" rotulo="Data limite" placeholder="dia / mês / ano" valor={textoDaData(limite)} marcar={marcar} aoLer={(d) => d && escolher({ limite: d })} />
        ) : (
          fechado('Data limite', textoDaData(plano.limite), terminou)
        )}
      </div>
      <div className={`${c.perfil} ${c.reta}`} role="group" aria-label="Reta final" inert={gravando} ref={grupoDaReta}>
        {plano.reta_abre ? (
          <>
            <CampoData key={`${vez.campos}-${vez.reta}`} id="plano-reta" rotulo="Reta final" desligado={!retaLigada} placeholder={retaLigada ? 'dia / mês / ano' : 'Sem'} valor={textoDaData(retaNoCampo)} marcar={marcar} aoLer={(d) => d && escolher({ reta: d })} />
            <Chave
              rotulo="Reta final"
              ligada={retaLigada}
              onMouseDown={semBlur}
              onClick={(e) => {
                // o campo é remontado: com o cursor nele, o foco iria para o vazio
                e.currentTarget.focus();
                alternarReta();
              }}
            />
          </>
        ) : (
          fechado('Reta final', plano.reta_final ? textoDaData(plano.reta_final) : 'Sem', plano.limite_abre ? 'Só muda até a véspera da data limite' : terminou)
        )}
      </div>
      {/* sempre montado: o leitor de tela ouve o efeito mudar */}
      <div className={m.efeito} role="status">
        {linhas.length > 0 && (
          <Alert role="none" className={m.ontemInfo} data-tipo="info" data-excede={vermelho || undefined} data-velho={velho || undefined} icon={vermelho ? <WarningIcon size={18} /> : <InfoIcon size={18} />}>
            {linhas.map((l) => (
              <div key={l.texto} className={l.titulo ? c.troca : m.efeitoFrase} data-vermelha={l.vermelha || undefined}>
                {l.texto}
              </div>
            ))}
          </Alert>
        )}
      </div>
      {codigo !== undefined && <Recusa codigo={codigo} falha={fraseDaRecusaDoPlano(codigo, recusa === undefined ? 'Não deu para calcular o efeito.' : undefined)} aoIrParaOHoje={aoIrParaOHoje} />}
      {(mudou || ruins.size > 0) && (
        <div ref={botoes} className={c.botoes}>
          <BotaoAdesivo
            type="button"
            tipo="cancelar"
            Icone={XIcon}
            aria-disabled={gravando || undefined}
            data-disabled={gravando || undefined}
            onMouseDown={semBlur}
            onClick={(e) => {
              if (gravando) return;
              e.currentTarget.closest('section')?.focus();
              limpar();
            }}
          >
            Cancelar
          </BotaoAdesivo>
          {/* desligado sem `disabled`, para o foco não se perder */}
          <BotaoAdesivo type="button" tipo="aceitar" Icone={CheckIcon} aria-disabled={!pode || undefined} data-disabled={!pode || undefined} onClick={(e) => void mudarDatas(e.currentTarget.closest('section'))}>
            Mudar datas
          </BotaoAdesivo>
        </div>
      )}
    </section>
  );
}
