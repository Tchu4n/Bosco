# Regras para dividir trabalho

Valem para quem manda, seja o Claude Code com os agentes dele, seja o Antigravity com os dele.

1. **Dê uma nota de 1 a 10** a cada parte: risco (o que quebra se errar), complexidade e dúvida (o que não está decidido). Vale a maior das três.
2. **O modelo sai da tabela**: a primeira linha da tarefa com `ate` igual ou maior que a nota. `-` ou `root` quer dizer que quem manda faz a parte, sem agente. Diga sempre o modelo; nunca deixe herdar.
3. **Só divida o que é independente e grande.** Parte pequena custa mais para explicar do que para fazer. No máximo 4 agentes ao mesmo tempo.
4. **Um agente por parte**, com enunciado completo: o que fazer, os arquivos, o que está pronto e como responder. O agente não viu a conversa. Dois agentes nunca mexem no mesmo arquivo.
5. **Quem revisa não escreveu**, começa do zero e, se houver, é de outra família de modelo.
6. **Relatório é alegação.** Quem mandou abre o arquivo e confere antes de repetir. O que não conferiu, diz que não conferiu.
7. **Falhou uma vez, sobe para a próxima linha da tabela. Falhou duas, para e relata.** Nunca troque de modelo em silêncio.
8. **Avise antes de cada agente**, em uma linha: `parte · risco r · complexidade c · dúvida d → modelo`.
9. **Agente não cria agente.** Só quem manda divide.
