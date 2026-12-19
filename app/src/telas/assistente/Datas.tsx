import { Alert, NumberInput, Text, TextInput } from '@mantine/core';
import { WarningIcon, XCircleIcon, TimerIcon, PencilSimpleIcon } from '@phosphor-icons/react';
import { useState } from 'react';

import { BotaoAdesivo } from '../../componentes/BotaoAdesivo';
import c from './Assistente.module.css';
import { CampoData } from './Campos';
import { dataDeSemanasAntes, rotuloCurto, semanasAntes, textoDaData } from './datas';
import { trocarReta } from './edicao';
import type { PropsPasso } from './passo';
import { mensagemDoErro } from './textos';

const RETAS = [
  { tipo: 'Sem', rotulo: 'Sem', Icone: XCircleIcon },
  { tipo: 'Padrao', rotulo: 'Padrão', Icone: TimerIcon },
  { tipo: 'Personalizada', rotulo: 'Personalizada', Icone: PencilSimpleIcon },
] as const;

const tipoDaReta = (r: PropsPasso['r']) => (typeof r.reta_final === 'string' ? r.reta_final : 'Personalizada');
const primeiro = (iso: string) => rotuloCurto(iso).replace(/^1 /, '1º ');

/** Passo 2: para quando é o plano? Nome, início, data limite e reta final. */
export function Datas({ r, mudar, erros, avisos, marcar }: PropsPasso) {
  const tipo = tipoDaReta(r);
  // a data da reta personalizada é remontada só quando vem do campo de semanas (senão perde o foco ao digitar)
  const [versaoReta, setVersaoReta] = useState(0);
  const comeca = typeof r.reta_final === 'object' ? r.reta_final.Personalizada : undefined;
  const aviso = avisos.find((a) => 'PlanoCurto' in a);
  const erroLimite = erros.includes('sem_data_limite') ? 'sem_data_limite' : erros.includes('limite_antes_do_inicio') ? 'limite_antes_do_inicio' : undefined;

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
      <Text className={c.dica}>
        {r.modelo === 'Enem' ? 'Modelo ENEM: a data limite é o 1º dia da prova. Os dois semestres vêm prontos e acompanham a data.' : 'A data limite é o último dia do plano.'}
      </Text>

      <div>
        <div className={c.rotuloDeCampo} id="rotulo-reta">
          Reta final
        </div>
        <div className={c.opcoes} role="radiogroup" aria-labelledby="rotulo-reta">
          {RETAS.map(({ tipo: t, rotulo, Icone }) => (
            <BotaoAdesivo key={t} type="button" role="radio" aria-checked={tipo === t} tipo={tipo === t ? 'ligado' : 'normal'} Icone={Icone} onClick={() => mudar((x) => trocarReta(x, t))}>
              {rotulo}
            </BotaoAdesivo>
          ))}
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
            value={r.limite ? (semanasAntes(r.limite, comeca) ?? '') : ''}
            onChange={(n) => {
              if (typeof n !== 'number' || !r.limite) return;
              setVersaoReta((v) => v + 1);
              mudar((x) => (x.limite ? { ...x, reta_final: { Personalizada: dataDeSemanasAntes(x.limite, n) } } : x));
            }}
          />
        </div>
      )}
      <Text className={c.dica}>
        {tipo === 'Sem' && 'Sem reta final: o plano todo é de conteúdo, até a data limite. Dá para criar depois, em Planejamento → Fases.'}
        {tipo === 'Padrao' && `Só simulados, sem assunto novo. Padrão: começa 9 semanas antes da data limite${r.limite ? ` (${primeiro(dataDeSemanasAntes(r.limite, 9))})` : ''} e acompanha a data se ela mudar.`}
        {tipo === 'Personalizada' && `Escolha a data de início ou quantas semanas antes da data limite. ${r.modelo === 'Enem' ? 'O 2º semestre encolhe para caber.' : 'O conteúdo encolhe para caber.'}`}
      </Text>

      {aviso && 'PlanoCurto' in aviso && r.limite && (
        <Alert className={c.aviso} role="status" icon={<WarningIcon size={18} />} title="Plano com menos de 4 semanas">
          De {rotuloCurto(r.inicio)} a {rotuloCurto(r.limite)} são {aviso.PlanoCurto.semanas} {aviso.PlanoCurto.semanas === 1 ? 'semana' : 'semanas'}. Dá para seguir; o Bosco avisa quando uma matéria não couber.
        </Alert>
      )}
    </div>
  );
}
