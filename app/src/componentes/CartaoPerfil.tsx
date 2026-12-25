import { Text, TextInput } from '@mantine/core';
import { StarIcon } from '@phosphor-icons/react';
import { useCallback, useEffect, useRef, useState, type Ref } from 'react';

import type { Perfil_Serialize } from '../bindings';
import { CampoDiaMes } from '../telas/assistente/Campos';
import { textoDiaMes } from '../telas/assistente/formato-data';
import { mensagemDoErro } from '../telas/assistente/textos';
import c from '../telas/Configuracao.module.css';
import { fraseDaFalha } from '../telas/frases-da-fila';
import blocoCss from './Bloco.module.css';
import { Selo } from './Selo';

type Props = {
  perfil: Perfil_Serialize;
  /** Grava e devolve o código da recusa. */
  aoSalvar: (p: Perfil_Serialize) => Promise<string | undefined>;
  /** O que ficou por gravar, numa frase, para quem está fora do cartão; `undefined` quando nada. */
  aoAvisar?: (frase: string | undefined) => void;
  ref?: Ref<HTMLElement>;
};

const chave = (p: Perfil_Serialize) => JSON.stringify([p.nome, p.aniversario?.dia, p.aniversario?.mes]);

const doCampo = (codigo: string) => codigo === 'nome_longo' || codigo === 'aniversario_invalido';
const frase = (codigo: string) => (doCampo(codigo) ? mensagemDoErro(codigo) : fraseDaFalha(codigo));
const SEM_DATA = 'Perfil: o aniversário não foi gravado. Confira o dia e o mês.';

// o último cartão montado: a resposta que chega a um já substituído não avisa mais nada
let montado: object | undefined;

/** O cartão Perfil: nome e aniversário, gravados ao sair do campo ou com Enter. */
export function CartaoPerfil({ perfil, aoSalvar, aoAvisar, ref }: Props) {
  const [nome, setNome] = useState(perfil.nome);
  const [aniversario, setAniversario] = useState(perfil.aniversario);
  // o que os campos têm quando ninguém mexeu: o último lido ou o que acabou de ser enviado
  const [base, setBase] = useState(perfil);
  const [visto, setVisto] = useState(perfil);
  const [pendente, setPendente] = useState<Perfil_Serialize>();
  // o último que se sabe gravado: o lido ou o de um pedido aceito
  const confirmado = useRef(perfil);
  // chegou uma leitura nova, sem pedido em curso: segue só o campo que ainda tem o texto de `base`
  if (!pendente && perfil !== visto) {
    setVisto(perfil);
    setBase(perfil);
    confirmado.current = perfil;
    if (nome === base.nome) setNome(perfil.nome);
    if (textoDiaMes(aniversario) === textoDiaMes(base.aniversario)) setAniversario(perfil.aniversario);
  }
  // o campo de data ainda não forma um dia: vale o gravado
  const [incompleto, setIncompleto] = useState(false);
  // estável: o campo refaz os efeitos dele quando `marcar` muda, e apagaria o que se digita
  const marcar = useCallback((_: string, ruim: boolean) => {
    setIncompleto(ruim);
  }, []);
  const [recusa, setRecusa] = useState<string>();

  const problema = recusa !== undefined ? `Perfil: ${frase(recusa)}` : incompleto ? SEM_DATA : undefined;
  const semData = useRef(false);
  useEffect(() => {
    semData.current = incompleto;
    aoAvisar?.(problema);
  }, [problema, incompleto, aoAvisar]);
  const eu = useRef({});
  useEffect(() => {
    montado = eu.current;
  }, []);

  const ultimo = useRef<Perfil_Serialize>(undefined);
  async function salvar() {
    const novo = { nome, aniversario: incompleto ? base.aniversario : aniversario };
    // o Enter seguido de sair do campo não grava duas vezes
    if (chave(novo) === chave(base)) return;
    ultimo.current = novo;
    setBase(novo);
    setPendente(novo);
    const codigo = await aoSalvar(novo);
    if (codigo === undefined) confirmado.current = novo; // vale mesmo que outro pedido já tenha saído
    if (ultimo.current !== novo) return; // outro pedido foi depois: vale a resposta dele
    setPendente(undefined);
    setRecusa(codigo);
    if (codigo !== undefined) setBase(confirmado.current); // nada gravado: o digitado fica no campo
    // o cartão pode já ter saído da tela
    if (montado === eu.current) aoAvisar?.(codigo !== undefined ? `Perfil: ${frase(codigo)}` : semData.current ? SEM_DATA : undefined);
  }

  const doNome = recusa === 'nome_longo' ? frase(recusa) : undefined;
  const doDia = recusa === 'aniversario_invalido' ? frase(recusa) : undefined;
  return (
    <section className={`${blocoCss.bloco} ${c.cartao} foco`} aria-labelledby="titulo-perfil" ref={ref} tabIndex={-1}>
      <h2 className={blocoCss.etiqueta} id="titulo-perfil">
        <Selo Icone={StarIcon} cor="var(--ligado)" />
        Perfil
      </h2>
      {/* o `blur`, a tecla e a mudança sobem dos dois campos */}
      <div
        className={c.perfil}
        onBlur={() => void salvar()}
        onKeyDown={(e) => e.key === 'Enter' && void salvar()}
        // editar um campo apaga a recusa dele e a do banco, não a do outro
        onChange={(e) => {
          const doOutro = e.target instanceof HTMLInputElement && e.target.name === 'nome' ? 'aniversario_invalido' : 'nome_longo';
          setRecusa((r) => (r === doOutro ? r : undefined));
        }}
      >
        <TextInput
          className={c.nomeDoPerfil}
          label="Nome"
          name="nome"
          value={nome}
          error={doNome}
          onChange={(e) => setNome(e.currentTarget.value)}
        />
        <CampoDiaMes
          className={c.aniversario}
          id="aniversario"
          rotulo="Aniversário"
          placeholder="dia / mês"
          valor={textoDiaMes(aniversario)}
          erro={doDia}
          marcar={marcar}
          aoLer={setAniversario}
        />
      </div>
      <Text className={c.apoio}>O nome aparece nas saudações.</Text>
      {recusa !== undefined && !doNome && !doDia && (
        <Text className={c.erro} role="alert">
          {fraseDaFalha(recusa)}
        </Text>
      )}
    </section>
  );
}
