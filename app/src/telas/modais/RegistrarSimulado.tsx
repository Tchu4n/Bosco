import { Autocomplete, Modal, Select, TextInput } from '@mantine/core';
import { CheckIcon, ExamIcon, XIcon } from '@phosphor-icons/react';
import { useEffect, useState } from 'react';

import { commands, type Area, type CategoriaLida_Serialize as Categoria, type DadosDoSimulado_Deserialize as Dados, type RegistroLido_Serialize as Registro } from '../../bindings';
import { BotaoAdesivo } from '../../componentes/BotaoAdesivo';
import { coresDaMateria } from '../../componentes/materia';
import { Selo } from '../../componentes/Selo';
import { CampoData } from '../assistente/Campos';
import { textoDaData } from '../assistente/formato-data';
import { diaDaSemana, fraseDaFalha } from '../frases-da-fila';
import { agoraLocal } from '../hoje-do-banco';
import s from '../Simulados.module.css';
import { semDiferenca, textoDoTempo } from '../simulados-do-banco';
import { umaVez } from './aplicar-a-troca';
import j from './JanelaDaMateria.module.css';
import c from './Modais.module.css';
import { propsDaJanela, usarGravando } from './NaFila';
import { lerTempo } from './tempo';

/** Grava pela fila dos lembretes: com `aoRecusar`, a recusa fica para quem a mostra no próprio lugar. */
export type Gravar = (comando: () => Promise<unknown>, texto: string, aoRecusar?: (codigo: string) => void) => Promise<boolean>;

type Props = {
  aberto: boolean;
  /** Muda a cada abertura: o formulário recomeça. */
  vez: number;
  /** Em edição, o registro como foi lido. */
  inicial?: Registro;
  /** A categoria aberta na página. */
  categoria?: number;
  categorias: Categoria[];
  /** Hoje, AAAA-MM-DD. */
  hoje: string;
  aoFechar: () => void;
  /** Depois de a janela sair da tela. */
  aoSair: () => void;
  gravar: Gravar;
  /** Registrou nesta categoria: a página a abre, para o registro ficar à vista. */
  aoRegistrar: (categoria: number) => void;
};

/** "Registrar simulado" (docs/specs/2027-01-01-simulados-design.md). Só desenha; o núcleo confere e diz a vez. */
export function RegistrarSimulado({ aberto, vez, ...props }: Props) {
  const [gravando, setGravando] = usarGravando(aberto);
  return (
    <Modal
      {...propsDaJanela(true, gravando, props.aoFechar)}
      opened={aberto}
      onExitTransitionEnd={props.aoSair}
      // o segundo clique de um duplo no botão que abre cairia fora e a fecharia
      closeOnClickOutside={false}
      size={558}
      title={
        <span className={c.ontemTitulo}>
          <Selo Icone={ExamIcon} cor="var(--fundo-superficie)" tamanho={28} />
          {props.inicial ? 'Editar simulado' : 'Registrar simulado'}
        </span>
      }
    >
      <Formulario key={vez} {...props} gravando={gravando} setGravando={setGravando} />
    </Modal>
  );
}

const inteiro = (texto: string) => (/^\s*\d+\s*$/.test(texto) ? Number(texto) : undefined);
const NAO_INTEIRO = 'Use só números inteiros.';

type PropsDoFormulario = Omit<Props, 'aberto' | 'vez'> & { gravando: boolean; setGravando: (g: boolean) => void };
type Campos = { categoria?: number; prova?: string; data?: string; tempo?: string; certas: Record<string, string>; questoes: Record<string, string> };

function Formulario({ inicial, categoria, categorias, hoje, aoFechar, gravar, aoRegistrar, gravando, setGravando }: PropsDoFormulario) {
  // o que a janela leu do registro: é o que ela devolve ao gravar
  const [mostrado, setMostrado] = useState(inicial);
  const [aberta] = useState(categoria);
  // o campo em que a pessoa não mexeu segue o que foi lido
  const [tocado, setTocado] = useState<Campos>({ certas: {}, questoes: {} });
  const [recusa, setRecusa] = useState<string>();
  const tocar = (campo: Partial<Campos>) => {
    setRecusa(undefined); // a recusa era do que estava nos campos
    setTocado((antes) => ({ ...antes, ...campo }));
  };

  const id = tocado.categoria ?? mostrado?.simulado.categoria ?? aberta;
  const viva = categorias.find((x) => x.id === id);
  // `vista` dá os campos: eles não mudam nem somem debaixo de quem digita, só numa recusa
  const [vista, setVista] = useState(viva);
  if (viva && viva.id !== vista?.id) setVista(viva);
  // `lida` dá as sugestões; gravando, fica parada, para a janela que sai não mudar
  const [lida, setLida] = useState(viva);
  if (!gravando && viva !== lida) setLida(viva);

  useEffect(() => {
    if ((recusa === 'categoria_de_simulado_mudou' || recusa === 'acertos_invalidos') && viva && viva !== vista) setVista(viva);
    if (recusa !== 'simulado_mudou') return;
    const novo = categorias.flatMap((x) => x.linhas.flatMap((l) => l.registros)).find((r) => r.id === mostrado?.id);
    if (novo && JSON.stringify(novo) !== JSON.stringify(mostrado)) setMostrado(novo);
  }, [recusa, categorias, viva, vista, mostrado]);

  const formato = vista?.categoria.formato;
  // a prova inteira é a área 0, sem nome nem cor
  const areas: Area[] = formato?.Areas ?? (formato?.Inteira ? [{ id: 0, nome: '', cor: '', questoes: formato.Inteira.questoes }] : []);
  const linhas = areas.map((area) => {
    const k = `${vista?.id} ${area.id}`;
    const gravado = mostrado?.simulado.categoria === vista?.id ? mostrado?.simulado.acertos.find((x) => x.area === area.id) : undefined;
    const certas = tocado.certas[k] ?? (gravado ? String(gravado.certas) : '');
    const questoes = tocado.questoes[k] ?? String(gravado?.questoes ?? area.questoes);
    const feita = certas.trim() !== '';
    const n = inteiro(certas);
    const total = inteiro(questoes);
    const vale = total !== undefined && total >= 1 && total <= 1000;
    const erroDasQuestoes = questoes.trim() === '' ? (feita ? 'De 1 a 1.000.' : undefined) : total === undefined ? NAO_INTEIRO : vale ? undefined : 'De 1 a 1.000.';
    const erroDasCertas = !feita ? undefined : n === undefined ? NAO_INTEIRO : vale && n > total ? `No máximo ${total}.` : undefined;
    return { area, k, certas, questoes, feita, n, total, erroDasCertas, erroDasQuestoes };
  });
  const feitas = linhas.filter((l) => l.feita);
  const comErro = linhas.some((l) => l.erroDasCertas || l.erroDasQuestoes);
  const acertos = feitas.map((l) => ({ area: l.area.id, certas: l.n ?? 0, questoes: l.total ?? 0 }));
  const soma = (campo: 'certas' | 'questoes') => acertos.reduce((x, a) => x + a[campo], 0);

  const prova = tocado.prova ?? mostrado?.simulado.prova ?? lida?.proximo_nome ?? '';
  const data = tocado.data ?? mostrado?.simulado.data ?? hoje;
  const tempo = tocado.tempo ?? (mostrado?.simulado.minutos ? textoDoTempo(mostrado.simulado.minutos) : '');
  const minutos = lerTempo(tempo);

  const [dataRuim, setDataRuim] = useState(false);
  const [marcar] = useState(() => (_: string, ruim: boolean) => setDataRuim(ruim));

  const conhecida = mostrado ? undefined : lida?.provas.find((p) => semDiferenca(p.nome) === semDiferenca(prova));
  const nomes = lida?.provas.map((p) => p.nome) ?? [];
  // sem nada a sugerir a lista nem abre: aberta e vazia, ela ficaria com o primeiro Esc
  const haSugestao = nomes.some((n) => n.toLowerCase().includes(prova.trim().toLowerCase()));
  const [sugerindo, setSugerindo] = useState(false);

  // a vez em que ele cairia. Só o nome, a data e quais áreas há pesam: os números não vão, e não se pergunta a cada um
  const pedido =
    vista && prova.trim() !== '' && !dataRuim && (!formato?.Areas || feitas.length > 0)
      ? JSON.stringify([mostrado?.id ?? null, { categoria: vista.id, prova, data, minutos: null, acertos: feitas.map((l) => ({ area: l.area.id, certas: 0, questoes: 1 })) }])
      : null;
  const [lugar, setLugar] = useState<{ pedido: string; vez: number }>();
  useEffect(() => {
    if (!pedido || gravando) return;
    let atual = true;
    const [registro, dados] = JSON.parse(pedido) as [number | null, Dados];
    commands.lugarDoSimulado(registro, dados).then(
      (vez) => atual && setLugar({ pedido, vez }),
      () => undefined, // sem a resposta, só não há aviso
    );
    return () => void (atual = false);
  }, [pedido, gravando, lida]);

  const pode = vista !== undefined && prova.trim() !== '' && !dataRuim && minutos !== undefined && !comErro;
  const [uma] = useState(() => umaVez((f: () => Promise<void>) => f()));
  function enviar() {
    if (!vista || !pode || minutos === undefined || gravando) return;
    const dados: Dados = { categoria: vista.id, prova, data, minutos, acertos };
    void uma(async () => {
      setGravando(true);
      setRecusa(undefined);
      let codigo: string | undefined;
      const gravou = await gravar(
        () => commands.salvarSimulado(mostrado ?? null, dados, agoraLocal()),
        mostrado ? 'Simulado salvo' : 'Simulado registrado',
        (r) => (codigo = r),
      );
      if (gravou && !mostrado) aoRegistrar(dados.categoria);
      if (gravou || codigo === 'lote_vazio') return aoFechar();
      setGravando(false);
      setRecusa(codigo);
    });
  }

  if (!vista) return null;
  const alerta = (codigo: string) => recusa === codigo && <span role="alert">{fraseDaFalha(codigo)}</span>;
  const noCampo = recusa === 'prova_invalida' || recusa === 'data_do_simulado_invalida' || recusa === 'tempo_invalido';

  return (
    <form
      className={c.campos}
      onSubmit={(e) => {
        e.preventDefault();
        enviar();
      }}
    >
      <div className={c.duas}>
        <Select
          label="Categoria"
          allowDeselect={false}
          // quem errou a categoria apaga e registra de novo
          disabled={mostrado !== undefined}
          readOnly={gravando}
          // a apagada com a janela aberta continua escrita
          data={[...categorias, ...(viva ? [] : [vista])].map((x) => ({ value: String(x.id), label: x.categoria.nome }))}
          value={String(vista.id)}
          onChange={(x) => x !== null && tocar({ categoria: Number(x) })}
        />
        <Autocomplete
          label="Prova"
          data-autofocus
          openOnFocus={false}
          dropdownOpened={sugerindo && haSugestao}
          onDropdownOpen={() => setSugerindo(true)}
          onDropdownClose={() => setSugerindo(false)}
          data={nomes}
          value={prova}
          maxLength={60}
          readOnly={gravando}
          error={alerta('prova_invalida')}
          description={conhecida && conhecida.ja_tem.length > 0 && `Já tem ${new Intl.ListFormat('pt-BR').format(conhecida.ja_tem)}.`}
          inputWrapperOrder={['label', 'input', 'description', 'error']}
          onChange={(x) => tocar({ prova: x })}
        />
      </div>
      <div className={c.duas}>
        <CampoData id="simulado-data" rotulo="Data" placeholder="dia / mês / ano" antes={dataRuim ? ' ' : `${diaDaSemana(data)},`} erro={alerta('data_do_simulado_invalida')} desligado={gravando} valor={textoDaData(data)} marcar={marcar} aoLer={(x) => x && tocar({ data: x })} />
        <TextInput label="Tempo (opcional)" value={tempo} readOnly={gravando} error={minutos === undefined ? 'Use 5h12, 5:12 ou 45 min.' : alerta('tempo_invalido')} onChange={(e) => tocar({ tempo: e.currentTarget.value })} />
      </div>
      <div>
        <div className={c.topoDosAcertos}>
          <span className={c.rotulo}>Acertos</span>
          <span className={c.dica} role="status" data-total>
            {feitas.length > 0 && !comErro && `${soma('certas')} de ${soma('questoes')}`}
          </span>
        </div>
        {linhas.map(({ area, k, certas, questoes, erroDasCertas, erroDasQuestoes }) => {
          const cores = coresDaMateria(area.cor);
          const dela = area.nome ? ` de ${area.nome}` : '';
          return (
            <div key={k} className={c.parte}>
              <div>
                {area.nome && (
                  <span className={`${s.area} ${c.nomeDaArea}`} style={{ background: cores.fundo, color: cores.texto }}>
                    {area.nome}
                  </span>
                )}
              </div>
              <TextInput aria-label={`Acertos${dela}`} inputMode="numeric" value={certas} readOnly={gravando} error={erroDasCertas} onChange={(e) => tocar({ certas: { ...tocado.certas, [k]: e.currentTarget.value } })} />
              <span className={c.de}>de</span>
              <TextInput aria-label={`Questões${dela}`} inputMode="numeric" value={questoes} readOnly={gravando} error={erroDasQuestoes} onChange={(e) => tocar({ questoes: { ...tocado.questoes, [k]: e.currentTarget.value } })} />
            </div>
          );
        })}
      </div>
      <div className={`${c.rodape} ${c.rodapeFixo} ${j.rodape}`}>
        <div className={j.avisos}>
          <div className={c.dica} role="status">
            {lugar && lugar.pedido === pedido && lugar.vez > 1 && `Este registro vai para a ${lugar.vez}ª vez. Para somar ao que já anotou, edite aquele registro.`}
          </div>
          {recusa && !noCampo && (
            <div className={c.erro} role="alert">
              {fraseDaFalha(recusa)}
            </div>
          )}
        </div>
        <BotaoAdesivo type="button" tipo="cancelar" Icone={XIcon} disabled={gravando} onClick={aoFechar}>
          Cancelar
        </BotaoAdesivo>
        {/* desligado sem `disabled`: o foco não cai no vazio enquanto grava */}
        <BotaoAdesivo type="submit" tipo="aceitar" Icone={CheckIcon} aria-disabled={!pode || gravando || undefined} data-disabled={!pode || gravando || undefined}>
          {mostrado ? 'Salvar' : 'Registrar'}
        </BotaoAdesivo>
      </div>
    </form>
  );
}
