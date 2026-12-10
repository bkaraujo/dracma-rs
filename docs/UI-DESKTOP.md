# Interface do DRACMA desktop: o modelo das telas

Este documento diz como uma tela do `dracma-desktop` (GTK 4) deve se comportar e se parecer. Siga-o ao criar ou mexer numa
tela. Ele complementa [`CRUD.md`](CRUD.md), que descreve as operações de cadastro, leitura, edição e exclusão no sistema
(web); aqui ficam as regras visuais e de interação do desktop. Quando os dois divergem, vale este para o desktop.

Telas de referência: **Plano de Contas** (árvore), **Extrato** e **Parcelamentos** (tabela de lançamentos).

## Organização do código

- **`views/`**: uma tela (ou janela) por módulo — o que ela desenha e como reage. Nada de HTTP nem de leitura de JSON aqui.
- **`client.rs`** (e `client/<tela>.rs`): a conversa com o servidor — `Api` (GET/POST/upload, erros e recusas), os tipos que a
  API manda e a leitura do JSON (`*_of`), e o que se envia ao gravar. Teste a leitura do JSON junto dela, em `client/`.
- **`ui.rs`**: as constantes e os **componentes reutilizáveis**; antes de montar um widget numa tela, veja se ele já existe:

| Componente | Para quê |
|---|---|
| `ui::edit_button(tip, run)` | o lápis de editar (amarelo, `dr-edit`) |
| `ui::trash_button(tip, run)` | a lixeira de excluir (vermelha, `dr-trash`) |
| `ui::icon_button(glyph, tip, run)` | outro botão de ícone (`dr-icon`) |
| `ui::blocked(button, reason)` | bloqueia o botão, visível e esmaecido, com o motivo na dica |
| `ui::on_shell(&me, \|shell\| …)` | o clique que age sobre a tela (o `Shell`) |
| `ui::dropdown` / `ui::picked` | lista suspensa de opções, e o valor escolhido |
| `ui::choose_dropdown` / `ui::chosen` | a mesma, com "Escolha…" na frente |
| `ui::expander(row, into, branch, label, toggle)` / `ui::show_open` | o abre/fecha de uma linha de árvore: a seta e o clique na linha toda |

  Componente que mais de uma tela usaria entra em `ui.rs`, não copiado entre telas.
- **`shell.rs`**: a moldura (barra lateral, troca de tela, avisos, janelas modais); `tree.rs`, `theme.rs`, `prefs.rs`,
  `config.rs`: regras da árvore, temas, preferências e configuração local.

## Ícones

Os ícones são da **Font Awesome Free (sólida)**, a mesma da web. A fonte vai embutida no executável
(`crates/dracma-desktop/fonts/FontAwesomeSolid.ttf`, licença em `FontAwesome-LICENSE.txt`). O ícone é um glifo de texto: o
botão leva o código do glifo e a classe da fonte (`dr-fa` na barra lateral; `dr-trash` na lixeira).

- **Os glifos vêm de `br_commons::font_awesome`** (Font Awesome Free 7.3.1, um módulo por estilo). Use sempre a constante
  (`solid::TRASH_CAN.text()`, `solid::PENCIL.text()`, …), nunca o código do glifo solto nem caracteres como `✕` ou `✎`.
- As demais constantes da interface (tamanhos, limites, textos) ficam em `crates/dracma-desktop/src/ui.rs`, não num módulo
  de tela.
- **Um ícone, um significado**, em todas as telas.

| Ação | Ícone | Glifo | Onde |
|---|---|---|---|
| **Excluir** | lixeira (`trash-can`) | `\u{f2ed}` (`solid::TRASH_CAN`) | toda exclusão: linha do extrato, conta, linha e estorno do lançamento |
| **Editar** | lápis (`pencil`) | `\u{f303}` (`solid::PENCIL`) | Plano de Contas (as tabelas de lançamentos não têm) |
| **Vincular a projeto** | corrente (`link`) | `\u{f0c1}` (`solid::LINK`) | linha do lançamento (detalhes e novo lançamento); classe `dr-link`, destaque `dr-linked` quando vinculada |
| Plano de Contas | `sitemap` | `\u{f0e8}` | barra lateral |
| Extrato | `file-invoice` | `\u{f570}` | barra lateral |
| Parcelamentos | `credit-card` | `\u{f09d}` | barra lateral |
| Orçamento | `piggy-bank` | `\u{f4d3}` | barra lateral |
| Projetos | `diagram-project` | `\u{f542}` | barra lateral |
| Evolução | `chart-line` | `\u{f201}` | barra lateral |
| Patrimônio | `scale-balanced` | `\u{f24e}` | barra lateral |
| Importação | `file-import` | `\u{f56f}` | barra lateral |
| Configuração | `gear` | `\u{f013}` | barra lateral |
| Vincular a projeto | `link` | `\u{f0c1}` (`solid::LINK`) | linha da revisão da importação |
| Estorno | `rotate-left` | `\u{f2ea}` (`solid::ROTATE_LEFT`) | linha da revisão da importação |
| Regra de categoria | `flag` | `\u{f024}` (`solid::FLAG`) | linha da revisão da importação |
| Fechar painel | `xmark` | `\u{f00d}` (`solid::XMARK`) | painéis abaixo da linha da importação |

### O lápis é o padrão de edição

- **Todo ícone de editar é o lápis**, com a constante `solid::PENCIL` e a classe `dr-edit`.
- **Cor:** sempre amarela (`@warn`), em repouso e ao passar o mouse; desabilitado, fica esmaecido.
- **A dica nomeia o registro:** `Editar lançamento "Descrição"`.

### A lixeira é o padrão de exclusão

- **Todo ícone de excluir é a lixeira**, usando a constante `solid::TRASH_CAN` e a classe `dr-trash`. Não troque por "✕".
- **Cor:** sempre vermelha (`@danger`, classe `dr-danger-icon`), em repouso e ao passar o mouse; desabilitada, fica esmaecida.
- **A dica diz o que será excluído:** `Excluir lançamento "Descrição"`, `Excluir <conta>`; nunca só "Excluir".
- **Bloqueada, mas visível:** quando a posição está fechada ou a conta não permite, o ícone fica desabilitado e a dica traz o
  motivo (como em `CRUD.md`).
- **O "×" de fechar aviso** (toast) não é exclusão: continua sendo "×".
- Para criar um ícone novo, ponha o glifo na tabela acima antes de usá-lo.

## Exclusão

A regra é a de `CRUD.md`: o termo é "Excluir", a exclusão é sempre em janela modal e a janela diz o impacto.

- **Esc cancela a confirmação de exclusão** (e fecha as janelas só de leitura, como a dos relatórios) (diferente dos formulários, onde Esc não fecha, para não perder o digitado).
  Cancelar é seguro: nada foi alterado.
- A janela de exclusão chama `cancel_on_escape()` depois de abrir; vale também quando ela volta com o erro do servidor.
- O botão principal é destrutivo (`dr-danger`) e leva o nome da ação ("Excluir", "Mover e excluir").

## Tabelas de lançamentos (Extrato e Parcelamentos)

- **Uma só tabela** (`views::statement::lines_table`) serve às duas telas. Colunas: DATA, CONTA, DESCRIÇÃO, VALOR e as ações.
- **Clicar na linha abre o lançamento**, e o "Voltar" (ou Esc / Alt+←) traz de volta à tela de origem.
- **Ação da linha:** só a lixeira, no Extrato e nos Parcelamentos. Não há lápis: editar se faz nos detalhes do lançamento,
  que a linha abre ao ser clicada.
- **Valores à direita**, com sinal e cor (nunca só a cor).
- **Selos:** `x/y` é a parcela do mês do período. `▶ x/y` (cor de destaque) é a que começa no mês e `■ x/y` (vermelho) a que
  termina; as do meio têm borda discreta. A dica traz o texto longo do servidor.
- **Cabeçalho de Parcelamentos:** cinco totais, nesta ordem e cores:

| Total | Cor | Cálculo |
|---|---|---|
| Transações parceladas | azul (`info`) | quantidade vinda do servidor |
| Total que entrou | verde (`accent`) | soma das parcelas que **começam** no mês (selo ▶) |
| Total que saiu | vermelho (`danger`) | soma das parcelas que **terminam** no mês (selo ■) |
| Total do mês | âmbar (`warn`) | total do servidor |
| Total a pagar | violeta (`violet`) | total do servidor |

## Relatórios (Evolução e Patrimônio)

- **Uma só grade em árvore** (`views/reports.rs`) serve às duas telas: conta, um valor por mês e, no fim, o total (Evolução: total e
  média; Patrimônio: variação). A linha "PATRIMÔNIO LÍQUIDO" abre o Patrimônio.
- **Filtros no cabeçalho, à direita:** ANO, MÊS e MESES; na Evolução, também "Considerar planejados". Mudar qualquer um lê o
  relatório de novo. O padrão vem do servidor.
- **Grupos:** clicar em qualquer ponto da linha de um grupo (ou na seta) abre e fecha, como no Plano de Contas e no Orçamento
  (`ui::expander`); os valores e campos da linha têm o próprio clique. As raízes (Receita e Despesa; Ativo e Passivo)
  abrem na primeira vez; cada tela lembra os seus grupos abertos
  (`evolution-open`, `net-worth-open` no `application.yaml`). Linhas de receita e ativo levam um fundo azulado; as de despesa e passivo,
  avermelhado.
- **Valores:** traço (`—`) quando zero. Na Evolução, o valor e a participação na receita embaixo, sem cor. No Patrimônio, verde
  (`better`) ou vermelho (`worse`) conforme o servidor diz; sem marca, a cor do texto.
- **Clicar num valor abre uma janela só de leitura** com o que o compõe: na Evolução, as transações e o total; no Patrimônio, saldo
  anterior, entradas, saídas, saldo final e as linhas (a mesma tabela do Extrato). Esc e "Fechar" a fecham. Clicar numa linha do
  Patrimônio abre o lançamento; a lixeira exclui (e o relatório é lido de novo).

## Orçamento

- **Uma grade em árvore** (`views/budget.rs`), a de receitas e despesas da Evolução: conta e um campo por mês nas contas sem subcontas;
  nas contas-pai, a soma das filhas. Embaixo, fixa, a linha RESULTADO (receita menos despesa por mês); só a grade rola.
- **Cabeçalho, à direita:** ANO (mudar lê o orçamento dele; o não salvo se perde, como na web), "Copiar realizado de <ano
  anterior>", "Limpar" e "Salvar". Copiar e Limpar só mexem nos campos; nada grava antes de "Salvar".
- **Totais do topo:** receitas, despesas e resultado orçados e o resultado realizado no ano anterior (cartão em destaque).
  Somas, resultado e totais se refazem a cada tecla. Traço (`—`) quando zero; negativo em vermelho, com o sinal.
- **Campo:** sem moldura até o mouse ou o foco, texto à direita, `0,00` de dica; vazio ou zero não planeja nada.
- **Salvar** grava a grade inteira. Recusado, os campos fora de forma ficam com borda vermelha e o motivo na dica, e o motivo
  geral aparece sob a legenda; o digitado não se perde. Aceito, as marcas saem e o aviso do servidor aparece.
- **Grupos:** receita e despesa abrem na primeira vez; os grupos abertos ficam em `budget-open` no `application.yaml`.

## Projetos

- **Lista à esquerda, projeto à direita** (`views/projects.rs`). A lista traz os projetos fora de grupo e, abaixo, cada grupo com o seu
  nome, editar e excluir; cada projeto mostra o previsto dos itens, e o aberto fica marcado. O servidor escolhe o projeto
  mostrado (o primeiro, se o pedido não existe mais).
- **Cabeçalho:** "Novo grupo" e "Novo projeto". No painel do projeto: "Novo item", editar e excluir.
- **Painel:** totais por grupo de despesa (previsto, usado, saldo; vermelho quando passou do previsto) e a tabela de itens com
  editar e excluir por linha, e o total.
- **Janelas** (nome, grupo; ou descrição, categoria, previsto) seguem o `docs/CRUD.md`: erro ao lado do campo, o digitado não se
  perde, Esc cancela só as confirmações de exclusão. Na edição do item, "Desvincular" tira um lançamento do item na hora e a tela
  atrás se atualiza.

## Configuração

- **Abas:** Info (servidor, origem do endereço e tamanho das fontes, gravados no `application.yaml`) e Toast (os tempos do servidor,
  `GET/POST /api/configuracao`).
- **Toast, como na web:** a explicação, os dois tempos (aviso e destaque da linha editada) **lado a lado**, e Salvar; Enter em
  qualquer campo também salva. O intervalo aceito (`min`/`max` do servidor) vai no texto de ajuda e na dica do campo.
- **Validação** segue o `docs/CRUD.md`: o erro do servidor aparece logo abaixo do seu campo (reaproveita `views::accounts::field`), o
  geral no topo, e o digitado não se perde. Aceito, avisa e **lê de novo**: a tela mostra o valor como ficou gravado e os novos
  tempos passam a valer na hora.

## Importação

- **Duas abas** (`views/importing.rs`, `views/rules.rs`), como na web: "Importar arquivo" e "Regras de categoria". A aba, o lote em revisão
  e a conta escolhida ficam guardados enquanto o aplicativo está aberto (não vão para o `application.yaml`).
- **Arquivo:** "Escolher arquivo…" abre o diálogo de arquivo do GTK (`Widget::choose_file`, filtro PDF/CSV); a senha do PDF é
  um campo mascarado, nunca guardada. "Ler arquivo" envia em `multipart/form-data` (`Api::upload`); a recusa aparece no cartão.
- **Revisão:** cabeçalho com a origem do documento e a CONTA (trocar lê o lote de novo e descarta as escolhas); selos da
  conferência do total (verde confere, vermelho não, neutro sem total) e o quadro "Antes de importar" (borda âmbar; recusa do
  servidor, vermelha). Colunas: ✓, DATA, LANÇAMENTO (nome, selo de quem propôs a categoria, projeto vinculado e "▸ N nome(s)
  usado(s) antes"), DESCRIÇÃO, CATEGORIA, VALOR, AÇÕES, SITUAÇÃO.
- **Ações da linha:** vincular a projeto (`link`), estorno (`rotate-left`) e regra (`flag`); o ícone ligado fica em destaque
  (`dr-on`). Cada um abre um painel abaixo da linha (só um aberto por vez; o `xmark` fecha): nomes usados antes (clicar
  escolhe a categoria; as descrições dadas antes preenchem a descrição), projeto e item (o item vincula e fecha; "Nenhum
  projeto" desvincula), e a compra estornada (a primeira linha, "Não é estorno", desfaz). A regra abre uma janela.
- **Linhas já importadas ou de mês fechado** ficam só de leitura, apagadas, com o motivo na dica; desmarcada, a linha fica
  esmaecida e a situação diz "Não importar".
- **Importar** envia `linha.N.*`; aceito, o aviso e a revisão lida de novo; recusado, o erro vai ao lado de cada linha e no
  quadro do topo. "Cancelar" larga o lote e volta ao arquivo, sem gravar nada. Lote que não existe mais volta ao arquivo com
  o aviso.
- **Regras (aba):** a categoria e "Nome começa com" no alto (Enter inclui); abaixo, as categorias com regras (com a contagem)
  e os prefixos da escolhida, cada um com lápis e lixeira; "Excluir todos" apaga os da categoria. As exclusões confirmam em
  janela (Esc cancela). **Regras (janela sobre a revisão):** a regra nova vem preenchida com o nome da linha sem a parcela
  (`03/10`); criada, a janela fecha e a linha passa a usá-la e à categoria dela.

## Barra lateral

- Cada item é **ícone + nome**, alinhado à esquerda; Configuração fica embaixo, com o seletor de tema.
- Atalhos: `Alt+1…8` trocam de tela; `Alt+←` / `Alt+→` mudam o mês; `F5` recarrega.

## Fechamento de posição

- **O cadeado fica ao lado da marca**, na barra lateral (`views/closing.rs`), como o da web entre a marca e o menu. Aberto
  (`solid::UNLOCK`), discreto; fechado (`solid::LOCK`), destacado (`dr-lock dr-on`) e com o mês (`2026/10`). A dica diz o
  estado ("Posição aberta. Fechar posição" / "Posição fechada até 2026/10. Mudar ou reabrir"). Lido do servidor ao abrir o app.
- **Clicar abre a janela** (`GET /api/fechamento`, com o mês do período): título, a explicação do servidor (o impacto) e
  "Fechar até" (mês e ano). Aberta: "Fechar posição"; fechada: "Mudar fechamento" e "Reabrir posição". Esc não fecha (é
  formulário); a recusa aparece ao lado do campo.
- **Aceito:** aviso, o cadeado muda e a tela lê de novo. Até o fim do mês fechado as ações das linhas ficam desabilitadas e a
  dica traz o motivo do servidor (o `locked` da linha), como a lixeira bloqueada.

## Cores e temas

- Toda cor vem de uma cor nomeada da paleta (`@accent`, `@danger`, `@info`, `@warn`, `@violet`, `@muted`, …), definida **nos
  dois temas** em `theme.rs`. Nunca escreva um valor de cor direto no `style.css`; o teste
  `palettes_define_every_color_the_style_uses` quebra se faltar uma cor num dos temas.
- Cor nunca é a única informação: acompanhe-a de sinal, texto ou ícone.

## Configuração local

Um só arquivo, o `application.yaml` (`--config <arquivo>`, senão `DRACMA_CONFIG`, senão `./application.yaml`), serve ao servidor e ao
desktop. O desktop guarda tudo em `dracma.client`: `api.server`, `window.{width,height,maximized}`, `ui.theme`,
`ui.font.{panels,sidebar}`, `period`, `screen.current`, `screen.accounts.open`, `screen.budget.open` e, nos relatórios,
`screen.{evolution,net-worth}.{period,length,open}` (período `aaaa-mm`, quantidade de meses e grupos abertos). Ao gravar, o app
troca só a linha da chave (ou a acrescenta ao grupo): comentários, ordem e `dracma.server` ficam como estão. O nível de log é
`dracma.logger`.

Prioridade do endereço da API: servidor próprio do modo `standalone` (nunca gravado), variável `DRACMA_SERVER`,
`dracma.client.api.server`, `dracma.server.web.port` em `localhost`, porta 9000.

**Migração:** quem usava o `~/.config/dracma/config.yaml` anterior tem as preferências copiadas uma vez para `dracma.client` do
arquivo em uso, na abertura, e só se esse arquivo ainda não tiver nenhuma delas; chaves já presentes não são sobrescritas. O antigo
não é apagado nem lido de novo (pode ser removido à mão).

## Modos de execução

Um só executável, `dracma` (`cargo run -p dracma`), com `dracma.mode`:

- `server`: só a API em `localhost:dracma.server.web.port`.
- `client`: só a janela, contra `dracma.client.api.server`.
- `standalone`: sobe a API em `localhost`, numa porta de 30000 em diante (a de `dracma.server.web.port` se for uma delas e
  estiver livre, senão a primeira livre), e abre a janela apontada para ela, sem gravar esse endereço em `api.server`. A barra
  lateral mostra a porta em uso.

`--mode client|server|standalone` e a variável `DRACMA_MODE` mandam mais que o arquivo (ordem: argumento, variável, arquivo, `client`).
`dracma` é o único binário; `dracma-server` e `dracma-desktop` são bibliotecas.

## Lista de conferência

- [ ] Ícones da Font Awesome (glifos da tabela), sem caracteres soltos
- [ ] Toda exclusão com a lixeira (`solid::TRASH_CAN` + `dr-trash`) e dica nomeando o registro
- [ ] Confirmação de exclusão em janela modal, que diz o impacto, e Esc cancela
- [ ] Cores da paleta, definidas nos dois temas
- [ ] Valores com sinal e cor; tabela compartilhada em vez de uma nova
- [ ] Atalhos e Esc/Alt+← coerentes com as outras telas

## Vínculo da linha a um projeto

- **O 🔗 da linha do lançamento** (`views/link.rs`) abre uma janela com o projeto ("Nenhum projeto" limpa o vínculo) e o item dele
  ("Nenhum item", "Novo item", ou um existente). Trocar o projeto lê os itens do novo.
- **Só na leitura e com a linha aberta:** na edição o vínculo seria gravado antes do resto; em mês fechado o ícone fica
  desabilitado e diz o porquê.
- **Grava na hora** (`lineProject{n}` e `lineItem{n}`, os mesmos campos da edição); recusado, o motivo aparece ao lado do campo;
  aceito, o lançamento é lido de novo e a coluna PROJETO mostra o vínculo.

## Novo lançamento

- **"Lançar" na barra lateral**, abaixo da marca, em toda tela (o botão do cabeçalho fixo da web, UI-10/UI-53). Abre a janela
  `views/new_entry.rs` (`GET /lancamento/novo`), que grava em `POST /lancamento`.
- **Janela larga, como a da web:** Data (dd/mm/aaaa, enviada como `aaaa-mm-dd`), Descrição (recebe o foco), as linhas, Observação
  e "Realizado (desmarque para só planejar)". Cada linha: Vencimento, Parcela, Saída, Valor, Entrada, Item, o vínculo (corrente)
  e a lixeira. As contas são listas com busca ao digitar.
- **Cresce sob demanda:** começa com uma linha; "Mais uma linha" acrescenta outra (até o máximo do servidor) e leva o foco a
  ela; a lixeira tira a linha na hora (o índice deixa de ser enviado; nada foi gravado, então não pede confirmação).
- **Vínculo da linha:** a corrente troca a janela pela escolha de projeto e item ("Vincular", "Remover vínculo", "Cancelar") e
  volta ao formulário com o digitado; vinculada, a corrente fica na cor de destaque e a dica diz o projeto e o item.
- **Botões:** "Mais uma linha" à esquerda; "Cancelar", "Salvar e novo" e "Salvar" à direita. Enter num campo de texto salva.
  Esc não fecha (formulário).
- **Recusado:** a janela volta com o digitado e cada erro abaixo do seu campo; os do vínculo, abaixo da linha; o resto, no topo.
- **Aceito:** aviso, e a tela atrás lê de novo (Extrato, Parcelamentos e relatórios mantêm a rolagem; os detalhes de outro
  lançamento ficam como estão). "Salvar e novo" reabre limpa, mantendo a data, a conta de saída e o vínculo da primeira linha e o
  realizado.

## Detalhes do lançamento: linhas e estornos

- **Excluir uma linha ou um estorno pede confirmação** numa janela que diz o que sai ("A linha de … para …, no valor de …, será
  excluída quando você salvar"); confirmado, a linha fica marcada e sai ao salvar. Tirar a marca não pergunta. Esc cancela.
- **Excluir o lançamento pelos detalhes** volta à tela de origem (a web vai ao extrato).
