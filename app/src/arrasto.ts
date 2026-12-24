/** O tipo do arrasto que sai da alça de um dia da Semana; o valor é o dia (AAAA-MM-DD). */
export const TIPO_DO_DIA = 'application/x-bosco-dia';
/** O tipo do arrasto que sai da alça de um assunto da fila; o valor é o número dele. */
export const TIPO_DO_ASSUNTO = 'application/x-bosco-assunto';

/** Recusa todo arrasto que uma coluna da Semana ou a fila não aceitou (D5): com `dragDropEnabled: false`, um arquivo
 *  solto na janela faria o WebView sair do app e abrir o arquivo. */
export function recusarArrastos(documento: Pick<EventTarget, 'addEventListener'>) {
  const recusar = (e: Event) => {
    if (e.defaultPrevented) return;
    const { dataTransfer } = e as DragEvent;
    e.preventDefault();
    if (dataTransfer) dataTransfer.dropEffect = 'none';
  };
  documento.addEventListener('dragover', recusar);
  documento.addEventListener('drop', recusar);
}
