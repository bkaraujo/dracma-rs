# Interfaces CRUD no DRACMA: o modelo do sistema

Cadastrar, visualizar, editar e excluir são o dia a dia de quem usa o DRACMA. Este documento diz como uma tela de CRUD deve se
comportar aqui. Siga-o ao criar uma tela nova.

A forma de redação e a divisão por operação seguem o guia
[Usabilidade em interfaces CRUD](https://thiagonasc.com/usabilidade/usabilidade-interfaces-crud), de Thiago Nascimento. As
regras são as deste sistema. Os códigos `UI-NN` apontam para [`.agents/UI.md`](../.agents/UI.md).

Telas de referência: **Contas** (árvore), **Projetos** (lista e itens) e **Extrato** (lançamentos).

As imagens mostram o sistema com dados fictícios. As marcadas como **não recomendado** são montagens, feitas só para
contraste: essas telas não existem no DRACMA.

## Cadastrar (Create)

### 1. Fácil acesso

- **Botão no cabeçalho da tela:** "Nova conta" e "Novo projeto" ficam ao lado do título, visíveis sem rolar (UI-11).
- **Lançar de qualquer lugar:** o botão "Lançar" fica no cabeçalho fixo da aplicação (UI-10, UI-53).
- **Atalho no contexto:** quando o pai já é conhecido, ofereça o cadastro na própria linha ou bloco, como "nova subconta" no
  grupo (com pai e tipo preenchidos) e "Novo item" no projeto.

![Plano de contas com os botões "Nova conta" e "Lançar" em destaque](crud/cadastrar-acesso.png)
*Os dois cadastros visíveis sem rolar a página.*

### 2. Janela ou página: qual utilizar?

- **Cadastre em janela modal:** o usuário não perde o lugar onde estava (UI-50).
- **Uma coisa por janela:** sem abas. Alargue a janela só quando o formulário pedir, como no lançamento.
- **A janela também é uma página:** todo botão que a abre é um link. Sem JavaScript, o formulário funciona pelo próprio
  endereço (UI-04).

![Janela "Nova conta" com nome, tipo e conta pai](crud/cadastrar-janela.png)
*Cadastro curto, em janela.*

### 3. Formulários

- **Poucos campos, em duas colunas:** campos longos ocupam a linha inteira (UI-51).
- **Foco no que mais se preenche:** o nome ou a descrição.
- **Listas com filtro:** todo `<select>` filtra ao digitar e funciona pelo teclado (UI-42).
- **Teclado:** a ordem do Tab é a ordem dos campos na tela, e Enter envia. Não force `tabindex`.
- **Cadastro em série:** "Salvar e novo" limpa o formulário e mantém a data e a conta (UI-73).
- **Cresça sob demanda:** o lançamento começa com uma linha e ganha outras a pedido, em vez de usar etapas ou rascunho.

### 4. Validação

- **Erro ao lado do campo:** inclusive as recusas de regra de negócio. O que não é de um campo vai no topo do formulário
  (UI-70).
- **Nada se perde:** o formulário inválido volta com o que foi digitado (UI-71).

| Não recomendado | Recomendado |
|---|---|
| ![Formulário com um único aviso "Dados inválidos"](crud/validacao-nao-recomendado.png) | ![Formulário com "Obrigatório" abaixo de cada campo](crud/validacao-recomendado.png) |
| *Não diz o que corrigir.* | *Cada erro ao lado do seu campo.* |

### 5. Permita cancelar a qualquer momento

- **"Cancelar" sempre ao lado do botão principal.** Cancela na hora, sem confirmação.
- **Sem fechamento acidental:** clicar no fundo ou apertar Esc não fecha a janela (UI-50). É isso que protege o que foi
  digitado.

## Visualizar (Read)

### 1. Listagem de registros

- **Título curto:** o nome da coisa ("Plano de Contas", "Projetos").
- **O vazio nunca está vazio:** diga o que falta e, se der, o próximo passo: `Nenhum projeto. Crie o primeiro em "Novo projeto".`
- **Só as colunas que identificam o registro:** o resto vai como legenda abaixo do texto ou na tela de detalhes (UI-60).
- **Ordem natural do dado:** lançamentos por data, itens por criação, contas pela árvore.
- **Recorte em vez de paginação:** o período global (UI-25) e a seleção de contas limitam o que aparece.
- **Totais no rodapé da tabela**, quando há valores a somar.
- **Números à direita**, com cor e sinal, nunca só a cor (UI-33).
- **Hierarquia recolhível**, lembrando o que estava aberto (UI-61).
- **Só desktop:** não há layout para telas estreitas (UI-03).

| Não recomendado | Recomendado |
|---|---|
| ![Bloco de itens do projeto em branco](crud/vazio-nao-recomendado.png) | ![Bloco com a mensagem "Este projeto não tem itens"](crud/vazio-recomendado.png) |
| *Está vazio ou falhou?* | *A tela diz o que acontece e oferece o cadastro.* |

![Extrato com resumo, seleção de contas e lançamentos](crud/listagem.png)
*Extrato: recorte por período e conta, valores à direita com sinal e cor.*

### 2. Filtro e pesquisa

- **Filtre, não pesquise:** a tela abre com os registros à mostra e o filtro remove os que não interessam.
- **Filtro ao vivo:** sem botão, sem distinguir acento ou caixa (UI-61).
- **Filtro sem resultado tem mensagem própria:** "Nenhuma conta encontrada."
- **Escolha na URL:** o projeto mostrado e as contas do extrato sobrevivem ao "voltar" e valem como link (UI-22).

![Árvore de contas filtrada por "mer"](crud/filtro.png)
*O filtro mantém as contas acima da encontrada, para dar contexto.*

## Editar (Update)

- **O mesmo formulário do cadastro**, já preenchido e com título próprio ("Editar conta").
- **Ícone de lápis na linha**, com o nome do registro na dica e no `aria-label`.
- **Registro complexo tem tela própria:** o lançamento é editado nos detalhes (`/lancamento/{id}`), onde "Editar" libera os
  campos no lugar (UI-54).
- **Bloqueado, mas visível:** campo fixo aparece como texto, com o motivo (UI-51). Ação indisponível fica desabilitada e a
  dica explica, como em "posição fechada" ou conta inativa por herança.
- **Mostre o que mudou:** a linha editada fica destacada por alguns segundos e a rolagem é mantida (UI-60).
- **Ação reversível não pede confirmação:** inativar e reativar uma conta valem na hora.

![Janela "Editar conta" preenchida](crud/editar.png)
*O mesmo formulário do cadastro, já preenchido.*

![Linhas do extrato com os botões de editar e excluir desabilitados](crud/bloqueado.png)
*Posição fechada: as ações continuam visíveis, mas desabilitadas.*

## Excluir (Delete)

- **O termo é "Excluir".** Use-o em botões, títulos e avisos. Não use "apagar", "deletar" ou "eliminar".
- **Exclusão é sempre em janela modal:** nunca exclua direto no clique, nem com o `confirm()` do navegador (UI-52).
- **Também dentro de uma edição:** excluir uma linha ou um estorno do lançamento abre a janela, e vale ao salvar.
- **Diga o que será afetado:** nomeie o registro e conte o que vai junto (subcontas, itens, lançamentos). Diga também o que
  fica: "os lançamentos continuam no livro".
- **Não deixe órfãos:** conta com lançamentos pede a conta de destino, e o botão passa a "Mover e excluir".
- **Botão destrutivo**, em destaque (`.danger`) e com o nome da ação.
- **Se não pode excluir, mostre só o motivo**, sem o botão.
- **Não há desfazer.** Por isso a confirmação precisa ser completa.

| Não recomendado | Recomendado |
|---|---|
| ![Janela que só pergunta "Tem certeza?"](crud/excluir-nao-recomendado.png) | ![Janela "Excluir conta" com o impacto e o destino dos lançamentos](crud/excluir-recomendado.png) |
| *Excluir o quê? Com qual consequência?* | *Nomeia o registro, diz o impacto e a ação.* |

## Depois de gravar

- **Feche a janela e avise:** `Item "X" criado.` / `atualizado.` / `excluído.` (UI-72).
- **Ofereça o caminho até o resultado:** "Ver em …", quando ele está em outra tela (UI-24).
- **Atualize só o que mudou**, sem recarregar a página nem voltar ao topo (UI-21).
- **Registro que sumiu não é erro:** feche com o aviso de atenção "O item não existe mais."

![Linha destacada e aviso "Conta atualizada"](crud/depois-de-gravar.png)
*A linha editada fica destacada e o aviso confirma a gravação.*

## Lista de conferência

- [ ] Botão de cadastro visível sem rolar
- [ ] Formulário em janela, que também funciona como página
- [ ] Erros ao lado dos campos, sem perder o digitado
- [ ] Mensagem para lista vazia e para filtro sem resultado
- [ ] Exclusão em janela modal, que diz o impacto
- [ ] Aviso após cada gravação
- [ ] Textos por chave, em pt-BR e en-US (UI-02)
