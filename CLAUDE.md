Ao responder uma pergunta evite explicações longas. Seja conciso e sucinto.

## Servidores MCP

Faça extenso uso de MPC.

Todos os comandos referentes a edição de código-fonte, MAVEN, e scripts `config/worktree` devem ser executado pelo MCP idea

## Gestão de tarefas

Plano e tarefas ficam no OpenBoard, projeto `DRC` (MCP `openboard` ou CLI `openboard`), não em `.md` locais.
Módulos: `Core` = F1 (`br-commons`), `Desktop` = F2, `Server` = F3. Mover para `doing` ao começar, `done` ao terminar,
registrar o feito com `append_notes`; arquivar em vez de apagar.

## Antes de começar qualquer mudança de código

O snapshot de `git status` do início da sessão fica velho: o usuário (IDE) ou outra sessão pode editar arquivos no meio da conversa.
Antes de criar branch ou editar o primeiro arquivo, sempre:

1. Rodar `git status --short` agora (não confiar no snapshot) e `git stash list`.
2. Se houver alteração que não é sua (modificada, staged ou nova): **parar e perguntar** ao usuário antes de qualquer edição — não
   criar branch por cima, não misturar com o trabalho novo. Sugerir: commit/stash do usuário, ou `git worktree` separado.
3. Só começar com a árvore limpa (ou com a decisão explícita do usuário) e com o build compilando no ponto de partida.
4. Antes de rodar testes ou commitar, rodar `git status --short` de novo e conferir que só há arquivos seus.
5. Sugira trabalhar em worktree separado, criado com o script (nunca com `git worktree add` direto):
   `config/worktree/setup.sh <branch>`. Ele cria, a partir do `master`, a branch, o worktree `.excluded/worktree/<branch>` e o
   schema `<branch>`. O nome não aceita `/` (só `a-z`, `0-9`, `-`, `_`).

## Encerrar um worktree

Somente após o merge na `master`, e a pedido do usuário: `config/worktree/teardown.sh <branch>`, a partir do checkout principal.
Remove worktree, schema e branch; recusa se a branch não estiver na `master` ou houver alteração não commitada. Não contorne a
recusa nem remova manualmente.

## Após concluir um atarefa

Inicie a aplicação para análise visual. No worktree, execute a partir da raiz dele com
`DRACMA_CONFIG=.excluded/application.yaml` (schema da branch, http://localhost:9001).


## Implementações de Referência

/home/baraujo/dracma-rs/.excluded/dracma
/home/baraujo/dracma-rs/.excluded/openboard