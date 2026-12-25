import { Text, TextInput } from '@mantine/core';
import { StarIcon } from '@phosphor-icons/react';
import { useCallback, useEffect, useRef, useState, type Ref } from 'react';

import type { Perfil_Serialize } from '../bindings';
import { CampoDiaMes } from '../telas/assistente/Campos';
import { textoDiaMes } from '../telas/assistente/formato-data';
import { gravarAoFechar } from '../telas/assistente/gravador';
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

/** O cartão Perfil: nome e aniversário, gravados ao sair do campo, com Enter ou ao fechar a janela. */
export function CartaoPerfil({ perfil, aoSalvar, aoAvisar, ref }: Props) {
  const [nome, setNome] = useState(perfil.nome);
  const [aniversario, setAniversario] = useState(perfil.aniversario);
  const [pendente, setPendente] = useState<string>(); // o texto do último pedido que ainda não terminou
  const gravado = useRef(perfil); // o último que se sabe gravado: o lido ou o de um pedido aceito
  const lido = useRef(perfil);
  const visto = useRef(perfil); // a última leitura já passada aos campos
  // chegou uma leitura nova e não há pedido por terminar: segue só o campo que ainda tem o texto gravado
  useEffect(() => {
    lido.current = perfil;
    if (pendente !== undefined || perfil === visto.current) return;
    const antes = gravado.current;
    visto.current = gravado.current = perfil;
    setNome((n) => (n === antes.nome ? perfil.nome : n));
    setAniversario((a) => (textoDiaMes(a) === textoDiaMes(antes.aniversario) ? perfil.aniversario : a));
  }, [perfil, pendente]);
  // o campo de data ainda não forma um dia: vale o gravado
  const [incompleto, setIncompleto] = useState(false);
  // estável: o campo refaz os efeitos dele quando `marcar` muda, e apagaria o que se digita
  const marcar = useCallback((_: string, ruim: boolean) => {
    setIncompleto(ruim);
  }, []);
  const [recusa, setRecusa] = useState<string>();

  const problema = recusa !== undefined ? `Perfil: ${frase(recusa)}` : incompleto ? SEM_DATA : undefined;
  useEffect(() => aoAvisar?.(problema), [problema, aoAvisar]);
  const fila = useRef(Promise.resolve()); // os pedidos, um por vez; também diz qual cartão é este
  useEffect(() => {
    montado = fila;
  }, []);

  function salvar() {
    const pedido = JSON.stringify([nome, incompleto || aniversario]);
    // o Enter seguido de sair do campo não grava duas vezes
    if (pedido === pendente) return;
    setPendente(pedido);
    // um por vez, com a releitura: a recusa de um não chega antes da resposta do anterior
    const meu: Promise<void> = (fila.current = fila.current.then(async () => {
      const novo = { nome, aniversario: incompleto ? gravado.current.aniversario : aniversario };
      const mudou = chave(novo) !== chave(gravado.current);
      const antes = lido.current;
      const codigo = mudou ? await aoSalvar(novo) : undefined;
      if (mudou && codigo === undefined) {
        gravado.current = novo;
        visto.current = antes; // mais velha que o gravado: se a releitura falhar, não volta aos campos
      }
      if (fila.current !== meu) return; // há outro na espera: vale a resposta dele
      setPendente(undefined);
      setRecusa(codigo); // recusado, o digitado fica no campo
      // o cartão pode já ter saído da tela
      if (montado === fila) aoAvisar?.(codigo !== undefined ? `Perfil: ${frase(codigo)}` : incompleto ? SEM_DATA : undefined);
    }));
  }
  // o sistema fecha a janela (Alt+F4) sem tirar o foco do campo
  const salvarAtual = useRef(salvar);
  useEffect(() => {
    salvarAtual.current = salvar;
  });
  useEffect(
    () =>
      gravarAoFechar(() => {
        salvarAtual.current();
        return fila.current;
      }),
    [],
  );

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
        onBlur={salvar}
        onKeyDown={(e) => e.key === 'Enter' && salvar()}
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
