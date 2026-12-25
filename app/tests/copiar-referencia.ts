import { copyFileSync, mkdirSync } from 'node:fs';

export default function copiarReferencia() {
  const destino = new URL('./.referencia/', import.meta.url);
  mkdirSync(destino, { recursive: true });
  // o Playwright troca espaços e travessões do nome do snapshot por hífens: a cópia leva um nome simples.
  for (const [origem, nome] of [
    ['Hoje.png', 'Hoje.png'],
    ['Hoje — 14_05, manhã não terminou.png', 'hoje-1405.png'],
    ['Hoje — ficou de ontem.png', 'hoje-ficou-de-ontem.png'],
    ['Hoje — menu recolhido.png', 'hoje-recolhido.png'],
    ['Hoje — vazio.png', 'vazio.png'],
    ['Hoje — vazio, configuração pela metade.png', 'vazio-rascunho.png'],
    ['Assistente — 3 Matérias.png', 'assistente-materias.png'],
    ['Semana.png', 'semana.png'],
    ['Semana — dois dias trocados.png', 'semana-trocados.png'],
    ['Semana — vazio.png', 'semana-vazio.png'],
    ['Semana — editar, aplicar mudança.png', 'semana-editar.png'],
    ['Configuração — filas e histórico.png', 'configuracao.png'],
  ]) {
    copyFileSync(new URL(`../../docs/design/telas/${origem}`, import.meta.url), new URL(nome, destino));
  }
}
