#!/usr/bin/env bash
# Testa a agy-ponte.sh com um agy de mentira: não gasta cota nem usa a rede.
set -uo pipefail
PONTE=$(cd "$(dirname "$0")" && pwd)/agy-ponte.sh
T=$(mktemp -d); trap 'rm -rf "$T"' EXIT
export HOME=$T/casa CLAUDECODE=1 AGY_BIN=$T/agy
VISTO=$HOME/.gemini/antigravity-cli/visto
mkdir "$T/tmp"; export TMPDIR=$T/tmp
mkdir -p "$HOME/.gemini/antigravity-cli" "$HOME/.gemini/antigravity" "$T/repo"
echo segredo > "$HOME/.gemini/antigravity/conversa"; echo segredo > "$HOME/pessoal.txt"
cd "$T/repo" && git init -q . && git config user.email t@t && git config user.name t
echo '*.db' > .gitignore; echo '.claude/state/' >> .gitignore; echo um > a.txt; echo REGRAS > CLAUDE.md; git add . && git commit -qm x
echo dois > a.txt; echo dados > cliente.db

# fingir GEMINI% CLAUDE% [resposta|vazio|tempo|lixo]
fingir() {
  cat > "$AGY_BIN" <<F
#!/usr/bin/env bash
if [[ \$1 == usage ]]; then
  echo '{"command":{"data":{"groups":[{"name":"Gemini Models","buckets":[{"remaining_fraction":1},{"remaining_fraction":$1}]},{"name":"Claude and GPT models","buckets":[{"remaining_fraction":$2},{"remaining_fraction":1}]}]}}}'; exit 0
fi
V=\$HOME/.gemini/antigravity-cli/visto
{ printf '%s\n' "\$@"; echo "FORA=\$(cat \$HOME/pessoal.txt \$HOME/.gemini/antigravity/conversa 2>/dev/null)"
  echo "DB=\$(ls /bosco/*.db 2>/dev/null)"; echo "A=\$(cat /bosco/a.txt) \$(cat /bosco/AGENTS.md)"
  touch /bosco/novo 2>/dev/null && echo GRAVOU; echo "DIFF=\$(grep -c '^+dois' /bosco/.ponte-diff.patch 2>/dev/null)"; } >> "\$V"
case ${3:-resposta} in
  resposta) echo '{"conversation_id":"conv-1","status":"SUCCESS","response":"veja [a.txt:1](file:///bosco/a.txt#L1) e file:///bosco/a.txt","structured_output":{"veredito":"APROVADO"},"usage":{"input_tokens":5,"output_tokens":1}}' ;;
  vazio) echo '{"conversation_id":"c","status":"SUCCESS","response":"","denied_actions":["ls"]}' ;;
  tempo) echo '{"conversation_id":"c","status":"ERROR","response":"","error":"print timeout","finished_reason":"print_timeout"}'; exit 3 ;;
  lixo) echo quebrou; exit 1 ;;
esac
F
  chmod +x "$AGY_BIN"; : > "$VISTO"
}
FALHAS=0
quero() { if [[ $2 == "$3" ]]; then echo "ok    $1"; else echo "FALHA $1: queria '$3', veio '$2'"; FALHAS=$((FALHAS + 1)); fi; }
tem() { if grep -qF -- "$2" "$VISTO"; then echo "ok    $1"; else echo "FALHA $1: faltou '$2'"; FALHAS=$((FALHAS + 1)); fi; }
nao_tem() { if grep -qF -- "$2" "$VISTO"; then echo "FALHA $1: apareceu '$2'"; FALHAS=$((FALHAS + 1)); else echo "ok    $1"; fi; }
ponte() { SAIDA=$("$PONTE" "$@" 2> "$T/erro" <<< "pergunta"); CODIGO=$?; }

fingir 0.71 1
ponte consultar explorar 9; quero "consulta responde" "$CODIGO" 0
quero "tira os links e o caminho da caixa" "$SAIDA" "veja a.txt:1 e a.txt"
tem "usa o modelo da tabela" gemini-4-carbon-medium
tem "vê o arquivo como está agora" "A=dois REGRAS"
nao_tem "não grava na cópia" GRAVOU
tem "não vê a pasta pessoal nem as conversas do app" "FORA="
nao_tem "nada de fora entrou" segredo
nao_tem "não vê banco ignorado pelo git" cliente.db
tem "sem --equipe trabalha sozinho" "sem criar agentes"
quero "projeto intacto" "$(ls "$T/repo/novo" 2>/dev/null)" ""
quero "aviso com a nota e o modelo" "$(grep -c 'explorar · nota 9 → gemini-4-carbon-medium' "$T/erro")" 1
quero "registra o uso sem o texto" "$(grep -c pergunta .claude/state/agy-uso.jsonl)/$(jq -r .codigo .claude/state/agy-uso.jsonl)" "0/0"

fingir 0.71 1; ponte consultar explorar 3; quero "nota baixa fica com o Claude Code" "$CODIGO/$(wc -c < "$VISTO")" "15/0"
fingir 0.71 1; ponte consultar explorar 10 --equipe; tem "equipe recebe as regras" "Regras para dividir trabalho"; tem "e a tabela" "gemini-4-hydrogen-medium"; tem "a nota da ordem é o teto das partes" "não passa de 10"; tem "equipe tem prazo maior" 900s
fingir 0.20 0.88; ponte consultar explorar 10; tem "Gemini baixo: prefere a cota mais cheia" claude-sonnet-5-5-medium
fingir 0.20 0.10; ponte consultar explorar 10; tem "as duas baixas: fica com a mais cheia" gemini-4-carbon-medium
fingir 0.45 0.61; AGY_COTA_TROCA=50 ponte consultar explorar 10; tem "troca pedida antes dos 30%" claude-sonnet-5-5-medium
fingir 0.20 0.88; ponte revisar 7; tem "revisão continua no Gemini" gemini-4-neon-high
fingir 0.20 1; ponte consultar explorar 10 --equipe; quero "pouca cota: sem equipe" "$CODIGO/$(wc -c < "$VISTO")" "11/0"
fingir 0.20 1; ponte consultar explorar 10; quero "pouca cota: sozinho ainda vai" "$CODIGO/$(tail -1 .claude/state/agy-uso.jsonl | jq -c .cota_antes)" '0/{"gemini":20,"claude":100}'
fingir 0.02 1; ponte consultar explorar 9; tem "Gemini acabou: usa o Claude 5.5" claude-sonnet-5-5
fingir 0.02 1; ponte consultar explorar 9 --equipe; quero "equipe só com chefe Gemini" "$CODIGO" 11
fingir 0.02 1; ponte revisar 7; quero "revisão não cai para a família de quem escreveu" "$CODIGO" 11
fingir 0.02 0.01; ponte consultar explorar 9; quero "tudo esgotado" "$CODIGO/$(wc -c < "$VISTO")" "11/0"
fingir 0.71 1; ponte revisar 7; quero "revisão devolve o formato com o modelo" "$(jq -c . <<< "$SAIDA")" '{"veredito":"APROVADO","modelo_usado":"gemini-4-neon-high"}'; tem "revisão recebe o diff" "DIFF=1"
fingir 0.71 1; ponte conselho; tem "conselho chama o Gemini" gemini-4-neon-high; tem "conselho chama o Claude 5.5" claude-opus-5-5-high; quero "conselho ok" "$CODIGO" 0
fingir 0.02 1; ponte conselho; quero "conselho com cadeira vazia avisa" "$CODIGO/$(grep -c 'SEM RESPOSTA' <<< "$SAIDA")" "11/1"
fingir 0.71 1; ponte ancora-continuar; quero "âncora sem início" "$CODIGO" 2
ponte ancora-iniciar; ponte ancora-continuar; tem "âncora continua a conversa" conv-1
fingir 0.71 1 vazio; ponte consultar explorar 9; quero "resposta vazia não é sucesso" "$CODIGO" 14
fingir 0.71 1 tempo; ponte consultar explorar 9; quero "tempo esgotado" "$CODIGO" 12
fingir 0.71 1 lixo; ponte consultar explorar 9; quero "saída quebrada" "$CODIGO" 14
fingir 0.71 1; ponte consultar inventada 9; quero "tarefa fora da tabela" "$CODIGO" 2
ponte consultar explorar 11; quero "nota fora de 1 a 10" "$CODIGO" 2
CLAUDECODE='' ponte consultar explorar 9; quero "só o Claude Code chama" "$CODIGO" 2
touch .claude/state/pausada; ponte consultar explorar 9; quero "pausada" "$CODIGO" 10; rm .claude/state/pausada
AGY_BIN=$T/nao-existe ponte consultar explorar 9; quero "agy ausente" "$CODIGO" 10
quero "não sobra cópia nem filtro" "$(find "$TMPDIR" -mindepth 1 | wc -l)" 0
echo; ((FALHAS == 0)) && echo "Tudo certo." || { echo "$FALHAS falha(s)."; exit 1; }
