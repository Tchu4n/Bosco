import { Modal, NumberInput, Text, Textarea } from '@mantine/core';
import { CheckIcon, XIcon } from '@phosphor-icons/react';
import { useEffect, useState } from 'react';

import { commands } from '../../bindings';
import { BotaoAdesivo } from '../../componentes/BotaoAdesivo';
import { blocosValidos, maxBlocos, type OpcaoMateria, rotuloAssuntos } from './formulario';
import { agoraLocal } from '../hoje-do-banco';
import c from './Modais.module.css';

type Props = {
  aberto: boolean;
  materia: OpcaoMateria;
  aoFechar: () => void;
  /** Modo rascunho (assistente, antes do Começar): devolve as linhas já limpas e os blocos e
   *  não grava nada. Sem ele, grava pelo comando `colar_assuntos` (Hoje). */
  /** Depois de gravar pelo núcleo (sem `aoSalvar`): o Hoje relê o dia na hora. */
  aoGravado?: () => void | Promise<void>;
  aoSalvar?: (linhas: string[], blocos: number) => void;
};

const naPrevia = 6;

/** Colar lista (docs/design/telas/Configuração — importar cronograma.png, só a lista colada).
 *  Quem limpa a lista é o núcleo (`linhas_da_lista`, a mesma regra do `colar_assuntos`). */
export function ColarLista({ aberto, materia, aoFechar, aoSalvar, aoGravado }: Props) {
  return (
    <Modal opened={aberto} onClose={aoFechar} title="Colar lista" centered closeButtonProps={{ 'aria-label': 'Fechar' }}>
      <Formulario materia={materia} aoFechar={aoFechar} aoSalvar={aoSalvar} aoGravado={aoGravado} />
    </Modal>
  );
}

function Formulario({ materia, aoFechar, aoSalvar, aoGravado }: Omit<Props, 'aberto'>) {
  const [texto, setTexto] = useState('');
  const [blocos, setBlocos] = useState(1);
  const [linhas, setLinhas] = useState<string[]>([]);
  const [erro, setErro] = useState<string | null>(null);
  const [erroLista, setErroLista] = useState(false);
  const [gravando, setGravando] = useState(false);

  useEffect(() => {
    let atual = true; // resposta de uma digitação antiga não vale
    commands.linhasDaLista(texto).then(
      (r) => {
        if (!atual) return;
        setLinhas(r);
        setErroLista(false);
      },
      () => {
        if (!atual) return;
        setLinhas([]);
        setErroLista(true);
      },
    );
    return () => {
      atual = false;
    };
  }, [texto]);

  const pode = linhas.length > 0 && blocosValidos(blocos) && !gravando && !erroLista;

  async function salvar() {
    if (!pode) return;
    setGravando(true);
    try {
      if (aoSalvar) {
        // `linhas` pode estar um ciclo atrás do texto: pede as do texto de agora.
        const agora = await commands.linhasDaLista(texto);
        if (agora.length === 0) return setGravando(false);
        aoSalvar(agora, blocos);
        aoFechar();
        return;
      }
      await commands.colarAssuntos(materia.id, texto, 'Aula', blocos, agoraLocal());
      await aoGravado?.();
      aoFechar();
    } catch (e) {
      setErro(typeof e === 'string' ? e : 'Não deu para colar os assuntos.');
      setGravando(false);
    }
  }

  return (
    <div className={c.campos}>
      <Text className={c.rotulo}>{materia.nome}</Text>
      <Textarea
        aria-label="Lista de assuntos"
        data-autofocus
        autosize
        minRows={4}
        maxRows={8}
        placeholder={'Um assunto por linha\nFundamentos da termologia\nEscalas termométricas'}
        value={texto}
        onChange={(e) => setTexto(e.currentTarget.value)}
      />
      <Text className={c.dica}>Cada linha vira um assunto. Linhas vazias e espaços nas pontas são ignorados.</Text>
      <div className={c.contagem}>
        <span className={c.rotulo}>Prévia</span>
        <span>{rotuloAssuntos(linhas.length)}</span>
      </div>
      {linhas.length > 0 && (
        <ol className={c.previa} aria-label="Prévia">
          {linhas.slice(0, naPrevia).map((nome, i) => (
            <li key={i} className={c.previaLinha}>
              <span className={c.previaNumero}>{String(i + 1).padStart(2, '0')}</span>
              {nome}
            </li>
          ))}
        </ol>
      )}
      {linhas.length > naPrevia && <Text className={c.dica}>… e mais {linhas.length - naPrevia}</Text>}
      {!aoSalvar && <NumberInput label="Blocos por assunto" min={1} max={maxBlocos} allowDecimal={false} allowNegative={false} clampBehavior="strict" value={blocos} onChange={(n) => setBlocos(typeof n === 'number' ? n : Number.NaN)} />}
      {(erro !== null || erroLista) && (
        <Text className={c.erro} role="alert">
          {erro ?? 'Não deu para ler a lista. Tente de novo.'}
        </Text>
      )}
      <div className={c.rodape}>
        <BotaoAdesivo type="button" tipo="cancelar" Icone={XIcon} onClick={aoFechar}>
          Cancelar
        </BotaoAdesivo>
        <BotaoAdesivo type="button" tipo="aceitar" Icone={CheckIcon} disabled={!pode} onClick={() => void salvar()}>
          {linhas.length > 0 ? `Importar ${rotuloAssuntos(linhas.length)}` : 'Importar'}
        </BotaoAdesivo>
      </div>
    </div>
  );
}
