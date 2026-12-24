/** O tipo do arrasto que sai da alça de um dia da Semana; o valor é o dia (AAAA-MM-DD). */
export const TIPO_DO_DIA = 'application/x-bosco-dia';

/** Recusa todo arrasto que não sai de uma alça de dia (D5): com `dragDropEnabled: false`, um arquivo
 *  solto na janela faria o WebView sair do app e abrir o arquivo. */
export function recusarArrastos(documento: Pick<EventTarget, 'addEventListener'>) {
  const recusar = (e: Event) => {
    const { dataTransfer } = e as DragEvent;
    if (dataTransfer?.types.includes(TIPO_DO_DIA)) return;
    e.preventDefault();
    if (dataTransfer) dataTransfer.dropEffect = 'none';
  };
  documento.addEventListener('dragover', recusar);
  documento.addEventListener('drop', recusar);
}
