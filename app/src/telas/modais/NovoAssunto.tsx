import { Modal, NumberInput, Select, Text, TextInput } from '@mantine/core';
import { CheckIcon, XIcon } from '@phosphor-icons/react';
import { useState } from 'react';

import { commands, type MateriaId } from '../../bindings';
import { BotaoAdesivo } from '../../componentes/BotaoAdesivo';
import { type AssuntoNovo, maxBlocos, type OpcaoMateria, podeSalvarNovo, tiposDeAssunto, valoresIniciais } from './formulario';
import { agoraLocal } from '../hoje-do-banco';
import c from './Modais.module.css';

type Props = {
  aberto: boolean;
  materias: OpcaoMateria[];
  /** A matéria da linha de onde a pessoa abriu. */
  materia: MateriaId;
  aoFechar: () => void;
  /** Modo rascunho (assistente, antes do Começar): devolve o assunto e não grava nada.
   *  Sem ele, grava pelo comando `criar_assunto` (Hoje). */
  /** Depois de gravar pelo núcleo (sem `aoSalvar`): o Hoje relê o dia na hora. */
  aoGravado?: () => void | Promise<void>;
  aoSalvar?: (assunto: AssuntoNovo) => void;
};

/** Novo assunto (docs/design/telas/Configuração — novo assunto.png). Só desenha; o núcleo grava. */
export function NovoAssunto({ aberto, materias, materia, aoFechar, aoSalvar, aoGravado }: Props) {
  return (
    <Modal opened={aberto} onClose={aoFechar} title="Novo assunto" centered closeButtonProps={{ 'aria-label': 'Fechar' }}>
      {/* O conteúdo só existe com o modal aberto: o formulário recomeça limpo a cada abertura. */}
      <Formulario materias={materias} materia={materia} aoFechar={aoFechar} aoSalvar={aoSalvar} aoGravado={aoGravado} />
    </Modal>
  );
}

function Formulario({ materias, materia, aoFechar, aoSalvar, aoGravado }: Omit<Props, 'aberto'>) {
  const [v, setV] = useState(() => valoresIniciais(materias, materia));
  const [erro, setErro] = useState<string | null>(null);
  const [gravando, setGravando] = useState(false);
  const pode = podeSalvarNovo(v.nome, v.blocos);

  async function salvar() {
    if (!pode || gravando) return;
    const assunto = { ...v, nome: v.nome.trim() };
    if (aoSalvar) {
      aoSalvar(assunto);
      aoFechar();
      return;
    }
    setGravando(true);
    try {
      await commands.criarAssunto(assunto.materia, assunto.nome, assunto.tipo, assunto.blocos, agoraLocal());
      await aoGravado?.();
      aoFechar();
    } catch (e) {
      setErro(typeof e === 'string' ? e : 'Não deu para criar o assunto.');
      setGravando(false);
    }
  }

  return (
    <form
      className={c.campos}
      onSubmit={(e) => {
        e.preventDefault();
        void salvar();
      }}
    >
      <TextInput label="Assunto" data-autofocus value={v.nome} onChange={(e) => setV({ ...v, nome: e.currentTarget.value })} />
      <div className={c.linha}>
        <Select
          label="Matéria"
          allowDeselect={false}
          data={materias.map((m) => ({ value: String(m.id), label: m.nome }))}
          value={String(v.materia)}
          onChange={(x) => x !== null && setV({ ...v, materia: Number(x) })}
        />
        <Text className={c.dica}>Vem da fila de onde você abriu. Troque se o assunto é de outra matéria.</Text>
      </div>
      {/* No modo rascunho o assistente só guarda o nome do assunto: tipo e blocos ficam escondidos. */}
      {!aoSalvar && (
      <>
      <div>
        <div className={c.rotulo} id="rotulo-tipo">
          Tipo
        </div>
        <div className={c.tipos} role="group" aria-labelledby="rotulo-tipo">
          {tiposDeAssunto.map((t) => (
            <BotaoAdesivo key={t.valor} type="button" tipo={v.tipo === t.valor ? 'ligado' : 'normal'} aria-pressed={v.tipo === t.valor} onClick={() => setV({ ...v, tipo: t.valor })}>
              {t.rotulo}
            </BotaoAdesivo>
          ))}
        </div>
      </div>
      <NumberInput label="Quantos blocos" min={1} max={maxBlocos} allowDecimal={false} allowNegative={false} clampBehavior="strict" value={v.blocos} onChange={(n) => setV({ ...v, blocos: typeof n === 'number' ? n : Number.NaN })} />
      </>
      )}
      {erro !== null && (
        <Text className={c.erro} role="alert">
          {erro}
        </Text>
      )}
      <div className={c.rodape}>
        <BotaoAdesivo type="button" tipo="cancelar" Icone={XIcon} onClick={aoFechar}>
          Cancelar
        </BotaoAdesivo>
        <BotaoAdesivo type="submit" tipo="aceitar" Icone={CheckIcon} disabled={!pode || gravando}>
          Adicionar assunto
        </BotaoAdesivo>
      </div>
    </form>
  );
}
