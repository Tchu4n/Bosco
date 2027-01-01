import { Alert, NumberInput, Text, TextInput } from '@mantine/core';
import { WarningIcon, TimerIcon, PencilSimpleIcon } from '@phosphor-icons/react';
import { useEffect, useRef, useState } from 'react';

import { BotaoAdesivo } from '../../componentes/BotaoAdesivo';
import { Chave } from '../../componentes/Chave';
import c from './Assistente.module.css';
import { CampoData } from './Campos';
import { commands } from '../../bindings';
import { rotuloCurto, textoDaData } from './formato-data';
import type { PropsPasso } from './passo';
import { mensagemDoErro } from './textos';

const RETAS = [
  { tipo: 'Padrao', rotulo: 'Padrão', Icone: TimerIcon },
  { tipo: 'Personalizada', rotulo: 'Personalizada', Icone: PencilSimpleIcon },
] as const;

const tipoDaReta = (r: PropsPasso['r']) => (typeof r.reta_final === 'string' ? r.reta_final : 'Personalizada');
const primeiro = (iso: string) => rotuloCurto(iso).replace(/^1 /, '1º ');

/** Passo 2: para quando é o plano? Nome, início, data limite e reta final. */
export function Datas({ r, mudar, erros, avisos, marcar, previa, avisar }: PropsPasso) {
  const tipo = tipoDaReta(r);
  const deAntes = useRef<PropsPasso['r']['reta_final']>('Padrao'); // o que volta ao ligar
  // a data da reta personalizada é remontada só quando vem do campo de semanas (senão perde o foco ao digitar)
  const [versaoReta, setVersaoReta] = useState(0);
  const comeca = typeof r.reta_final === 'object' ? r.reta_final.Personalizada : undefined;
  // o início da reta final que vale (o núcleo troca Padrão por Sem num plano curto) vem da prévia
  const reta = previa?.fases.find((f) => f.tipo === 'SoSimulados');
  const semanasDaReta = previa?.semanas_da_reta_final;
  // o campo de semanas guarda o que a pessoa digita; a prévia chega atrasada e só o atualiza fora da digitação
  const [semanas, setSemanas] = useState<number | string>(semanasDaReta ?? '');
  const digitando = useRef(false);
  useEffect(() => {
    if (!digitando.current) setSemanas(semanasDaReta ?? '');
  }, [semanasDaReta]);
  const aviso = avisos.find((a) => 'PlanoCurto' in a);
  const erroLimite = erros.find((e) => ['sem_data_limite', 'limite_antes_do_inicio', 'limite_longe_demais'].includes(e));

  function alternarReta() {
    if (tipo !== 'Sem') deAntes.current = r.reta_final;
    const reta_final = tipo === 'Sem' ? deAntes.current : 'Sem';
    mudar((x) => ({ ...x, reta_final }));
  }

  function escolherReta(t: 'Padrao' | 'Personalizada') {
    if (t !== 'Personalizada') return mudar((x) => ({ ...x, reta_final: t }));
    // abre onde a reta final está agora; sem reta, no último dia do plano (a pessoa escolhe a data)
    const dia = reta?.inicio ?? r.limite ?? r.inicio;
    mudar((x) => ({ ...x, reta_final: { Personalizada: dia } }));
    setVersaoReta((v) => v + 1);
  }

  return (
    <div className={c.campos}>
      <TextInput label="Nome do plano" value={r.nome_plano} onChange={(e) => mudar((x) => ({ ...x, nome_plano: e.currentTarget.value }))} />
      <div className={c.linhaDeCampos}>
        <CampoData className={c.campoMeio} id="inicio" rotulo="Início" placeholder="dia / mês / ano" valor={textoDaData(r.inicio)} marcar={marcar} aoLer={(inicio) => inicio && mudar((x) => ({ ...x, inicio }))} />
        <CampoData
          className={c.campoMeio}
          id="limite"
          opcional
          rotulo="Data limite"
          placeholder="dia / mês / ano"
          valor={textoDaData(r.limite)}
          erro={erroLimite && mensagemDoErro(erroLimite)}
          marcar={marcar}
          aoLer={(limite) => mudar((x) => ({ ...x, limite }))}
        />
      </div>

      <div>
        <div className={c.rotuloDeCampo} id="rotulo-reta">
          Reta final
        </div>
        <div className={c.opcoes}>
          <Chave rotulo="Reta final" ligada={tipo !== 'Sem'} onClick={alternarReta} />
          <div className={c.opcoes} role="radiogroup" aria-labelledby="rotulo-reta">
            {RETAS.map(({ tipo: t, rotulo, Icone }) => (
              <BotaoAdesivo key={t} type="button" role="radio" aria-checked={tipo === t} tipo={tipo === t ? 'ligado' : 'normal'} Icone={Icone} disabled={tipo === 'Sem'} onClick={() => escolherReta(t)}>
                {rotulo}
              </BotaoAdesivo>
            ))}
          </div>
        </div>
      </div>
      {tipo === 'Personalizada' && comeca && (
        <div className={c.linhaDeCampos}>
          <CampoData
            key={versaoReta}
            className={c.campoMeio}
            id="reta"
            rotulo="Começa em"
            placeholder="dia / mês / ano"
            valor={textoDaData(comeca)}
            marcar={marcar}
            aoLer={(d) => d && mudar((x) => ({ ...x, reta_final: { Personalizada: d } }))}
          />
          <NumberInput
            className={c.campoMeio}
            label="Ou semanas antes da data limite"
            min={1}
            allowDecimal={false}
            allowNegative={false}
            value={semanas}
            onFocus={() => (digitando.current = true)}
            onBlur={() => {
              digitando.current = false;
              setSemanas(semanasDaReta ?? '');
            }}
            onChange={(n) => {
              setSemanas(n);
              const limite = r.limite;
              if (typeof n !== 'number' || !limite) return;
              commands.dataDaRetaFinal(limite, n).then(
                (dia) => {
                  avisar(undefined);
                  setVersaoReta((v) => v + 1);
                  mudar((x) => ({ ...x, reta_final: { Personalizada: dia } }));
                },
                () => avisar('Não deu para calcular o início da reta final. Escolha a data em "Começa em".'),
              );
            }}
          />
        </div>
      )}
      {tipo === 'Padrao' && reta && <Text className={c.dica}>{`Começa em ${primeiro(reta.inicio)}, 9 semanas antes da data limite.`}</Text>}

      {aviso && 'PlanoCurto' in aviso && r.limite && (
        <Alert className={c.aviso} role="status" icon={<WarningIcon size={18} />} title="Plano com menos de 4 semanas">
          De {rotuloCurto(r.inicio)} a {rotuloCurto(r.limite)} são {aviso.PlanoCurto.semanas} {aviso.PlanoCurto.semanas === 1 ? 'semana' : 'semanas'}. Dá para seguir; o Bosco avisa quando uma matéria não couber.
        </Alert>
      )}
    </div>
  );
}
