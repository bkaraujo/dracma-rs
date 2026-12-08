# Modelo de dados

Gerado a partir de `src/main/resources/db/migration/V1__account.sql`.

```mermaid
erDiagram
    ledger ||--o{ account : "possui"
    ledger ||--o{ project : "possui"
    ledger ||--o{ budget : "possui"
    account_nature ||--o{ account_type : "classifica"
    account_type ||--o{ account : "tipa"
    account |o--o{ account : "pai de"
    account ||--o{ transaction_split : "recebe perna"
    transaction ||--|{ transaction_split : "tem pernas"
    account ||--o{ budget_item : "planejada em"
    budget ||--o{ budget_item : "contém"
    project ||--o{ project_transaction : "agrupa (cascade)"
    project ||--o{ project_item : "planeja (cascade)"
    account ||--o{ project_item : "categoria (cascade)"
    project_item |o--o{ project_transaction : "recebe (cascade)"
    transaction |o--o| project_transaction : "vinculada a projeto (cascade)"

    account_nature {
        varchar txt_code PK
        numeric flg_financial
    }

    account_type {
        varchar txt_code PK
        varchar txt_nature FK
        numeric num_order UK
        numeric flg_statement
        numeric flg_reversed
        numeric flg_balance_sheet
        numeric flg_default_statement
        numeric flg_evolution
        numeric flg_revenue
    }

    account {
        char cod_ledger FK,UK "uq_account_sequence(cod_ledger, num_sequence)"
        char id_account PK
        bigint num_sequence UK "uq_account_sequence"
        char cod_parent FK
        varchar txt_name
        varchar txt_type FK
        numeric flg_opening_equity
        numeric num_closing_day
        numeric num_due_day
        timestamp tms_created_at
        timestamp tms_updated_at
    }

    transaction {
        char id_transaction PK
        numeric num_installment_total
        date dat_posted_on "IX ix_transaction_posted_on"
        varchar txt_name
        varchar txt_description
        varchar txt_note
        timestamp tms_created_at
        timestamp tms_updated_at
    }

    transaction_split {
        char id_split PK
        char cod_transaction FK,UK "uq_transaction_split(cod_transaction, num_split)"
        char cod_account FK,UK "IX ix_transaction_split_account; uq_transaction_split_installment(cod_transaction, num_installment, cod_account)"
        numeric num_split UK "uq_transaction_split"
        numeric dec_amount
        numeric num_installment UK "1..total; null quando paga de uma vez"
        date dat_installment_due "projetado como dat_posted_on + (num_installment - 1) meses, editável; null quando paga de uma vez"
        numeric flg_realized "0 = só planejada, não entra em saldo"
        timestamp tms_created_at
        timestamp tms_updated_at
    }

    ledger {
        char id_ledger PK
        date dat_closed_until "último dia do mês fechado; null = aberta"
        timestamp tms_created_at
        timestamp tms_updated_at
    }

    project {
        char cod_ledger FK,UK "uq_project_name(cod_ledger, txt_name)"
        char id_project PK
        varchar txt_name UK "uq_project_name"
        timestamp tms_created_at
        timestamp tms_updated_at
    }

    budget {
        char cod_ledger FK,UK "uq_budget_year(cod_ledger, num_year)"
        char id_budget PK
        numeric num_year UK "uq_budget_year"
        timestamp tms_created_at
        timestamp tms_updated_at
    }

    budget_item {
        char cod_budget PK,FK
        char cod_account PK,FK
        numeric num_month PK "1..12"
        numeric dec_amount "> 0"
    }

    project_item {
        char id_item PK
        char cod_project FK "cascade; IX ix_project_item_project"
        char cod_account FK "conta de despesa, cascade"
        varchar txt_description
        date dat_planned "null = sem data, de qualquer ano"
        numeric dec_amount "> 0, valor esperado"
        timestamp tms_created_at
        timestamp tms_updated_at
    }

    project_transaction {
        char cod_transaction PK,FK
        char cod_project FK "IX ix_project_transaction_project"
        char cod_item FK "item obrigatório (UseCase), cascade; IX ix_project_transaction_item"
        timestamp tms_created_at
    }

    configuration {
        varchar txt_name PK
        varchar txt_value
    }
```

Notas:
- Chaves: `PK` primária, `FK` estrangeira, `UK` única. Unicidade composta repete `UK` em cada coluna e nomeia a constraint no comentário. Índices não únicos aparecem como `IX <nome>` (`ix_transaction_posted_on`, `ix_transaction_split_account`, `ix_project_item_project`, `ix_project_transaction_project`, `ix_project_transaction_item`). PK, UK e FK `unique` já têm índice implícito.
- `ledger` é a raiz do tenant: `account`, `project` e `budget` pertencem a uma `ledger` (`cod_ledger`). `transaction` herda a ledger pelas contas de `transaction_split`; `budget_item` e `project_transaction`, por `budget` e `project`.
- Unicidades que eram globais (`num_sequence`, `project.txt_name`, `budget.num_year`) passam a valer por ledger.
- `account_nature`, `account_type` e `configuration` são globais (sem FK para ledger).
- `transaction` guarda o que é comum à transação (em quantas parcelas, data da compra, textos, auditoria); `transaction_split` guarda cada perna (conta, valor, ordem, nº da parcela, liquidação esperada, realizada, auditoria própria). Remover a transação remove as pernas (cascade).
- Paga de uma vez (débito, crédito à vista, pagamento de fatura): `num_installment_total = 1` e toda perna com `num_installment` e `dat_installment_due` nulos.
- Parcelamento em N vezes: 1 transação com `num_installment_total = N` e um par de pernas por parcela (origem e destino, somando zero), as duas com o mesmo `num_installment` e o mesmo `dat_installment_due`. Ao criar, o vencimento é projetado por `dat_posted_on + (n − 1) meses` (mês mais curto: último dia); depois é o gravado que vale: o usuário pode mudá-lo na edição, e a parcela que o banco cobrou antes (antecipada) fica com o dia em que foi cobrada. Valores: total ÷ parcelas, truncado no centavo; a sobra vai na primeira parcela gravada (R$ 100,00 em 3×: 33,34 + 33,33 + 33,33). Todas as parcelas `flg_realized = 1`.
- Compra vista primeiro na parcela k>1 (importação "03/10"): grava só os pares k..N, e `dat_posted_on` é a data provável, `data da linha no mês da fatura − (k − 1) meses`, para a parcela k cair na fatura em que apareceu.
- Parcela reenviada com outro valor: muda só o par dela.
- Data efetiva de uma perna: `coalesce(dat_installment_due, dat_posted_on)`. Ela define período do extrato, saldo, relatórios e fechamento; o extrato mostra sempre `dat_posted_on` e ordena por ela, da mais recente para a mais antiga (parcelas de compras antigas ficam nas últimas linhas).
- Regras entre linhas (nº da parcela até o total, pares somando zero, datas) ficam no caso de uso; o banco só tem `check` e `unique`.
- `ledger.dat_closed_until`: nenhuma transação com perna de data efetiva até esse dia é gravada, reescrita ou removida; só a parcela ainda aberta de uma compra pode ser reenviada. A migração cria a ledger `00000000-0000-0000-0000-000000000000` aberta, com 5 contas raiz (ASSET, LIABILITY, EQUITY, INCOME, EXPENSE; `cod_parent` nulo) — uma por tipo de natureza não financeira.
- `flg_realized = 0`: perna só planejada (orçamento); aparece no extrato, mas nenhum saldo a conta até realizar.
- `budget_item` é removido em cascade com a conta ou o orçamento.
- `project_transaction` é a associativa projeto↔transação: `cod_transaction` referencia `transaction.id_transaction` e ignora `transaction_split`. Cada transação pertence a no máximo um projeto; removida a transação ou o projeto, o vínculo some (cascade). `tms_created_at` para auditoria.
- `project_item` é o que o projeto planeja gastar: uma conta de despesa (um grupo, o 1º nível abaixo da raiz, ou uma conta abaixo dele), uma descrição, o valor esperado e, se conhecida, a data prevista (de qualquer ano, sem relação com o ano de um orçamento). Removido o projeto ou a conta, os itens somem (cascade). O item não guarda o que foi usado: isso vem das transações ligadas a ele.
- `project_transaction.cod_item` põe a transação num item do mesmo projeto. Transação em projeto exige item: o `TransactionUseCase` recusa projeto com "Nenhum item"; "Novo item" cria um item com o nome efetivo e a despesa da transação, na mesma transação de banco. Excluído o item (pela tela ou em cascade com a sua conta), ou desvinculada a transação dele (✕), a transação sai do projeto (a linha some; a transação fica no extrato). Só conta como utilizada a transação realizada, nas pernas de contas de despesa.
- A tela do projeto é a lista de seus itens, com o previsto (soma de `dec_amount`) e o consumido por grupo. `budget` é só o orçamento anual: um por ano em cada ledger; o projeto não tem orçamento mensal.
