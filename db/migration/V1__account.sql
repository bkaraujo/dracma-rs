-- The natures and the types of account, read by the application: every rule that asked for a fixed nature or type is a
-- column here. A new root type is a row of a nature that is not financial plus its root account (cod_parent null) in each
-- ledger.
-- flg_financial: the account holds money; one that does not groups other accounts, and only such an account is a parent.
create table account_nature (
    txt_code      varchar(20) primary key,
    flg_financial numeric(1)  default 0 not null check (flg_financial in (0, 1))
);

insert into account_nature (txt_code, flg_financial)
values
    ('FINANCE',    1),
    ('ACCOUNTING', 0);

create table account_type (
    txt_code              varchar(20) primary key,
    txt_nature            varchar(20) not null references account_nature (txt_code),
    num_order             numeric(3)  not null unique,
    flg_statement         numeric(1)  default 0 not null check (flg_statement in (0, 1)),
    flg_reversed          numeric(1)  default 0 not null check (flg_reversed in (0, 1)),
    flg_balance_sheet     numeric(1)  default 0 not null check (flg_balance_sheet in (0, 1)),
    flg_default_statement numeric(1)  default 0 not null check (flg_default_statement in (0, 1)),
    flg_evolution         numeric(1)  default 0 not null check (flg_evolution in (0, 1)),
    flg_revenue           numeric(1)  default 0 not null check (flg_revenue in (0, 1))
);

insert into account_type
    (txt_code, txt_nature, num_order, flg_statement, flg_reversed, flg_balance_sheet, flg_default_statement, flg_evolution, flg_revenue)
values
    ('BANK',      'FINANCE',    1, 1, 0, 0, 1, 0, 0),
    ('CASH',      'FINANCE',    2, 1, 0, 0, 0, 0, 0),
    ('CREDIT',    'FINANCE',    3, 1, 0, 0, 0, 0, 0),
    ('BROKER',    'FINANCE',    4, 1, 0, 0, 0, 0, 0),
    ('ASSET',     'ACCOUNTING', 5, 0, 0, 1, 0, 0, 0),
    ('LIABILITY', 'ACCOUNTING', 6, 0, 0, 1, 0, 0, 0),
    ('EQUITY',    'ACCOUNTING', 7, 0, 1, 0, 0, 0, 0),
    ('EXPENSE',   'ACCOUNTING', 8, 0, 0, 0, 0, 1, 0),
    ('INCOME',    'ACCOUNTING', 9, 0, 1, 0, 0, 1, 1);

-- A ledger: the books of one owner, root of the data. An account, a project and a budget belong to one (cod_ledger); a
-- transaction, to the ledger of the accounts of its legs; a row of budget_item, to that of its
-- budget. dat_closed_until: the last day of the month closed, up to which no transaction is written, rewritten
-- or removed; null, the ledger is open.
create table ledger (
    id_ledger        char(36)  primary key,
    dat_closed_until date,
    tms_created_at   timestamp not null,
    tms_updated_at   timestamp not null
);

-- The ledger of the database, open.
insert into ledger (id_ledger, dat_closed_until, tms_created_at, tms_updated_at)
values ('00000000-0000-0000-0000-000000000000', null, current_timestamp, current_timestamp);

create table account (
    cod_ledger         char(36)    not null references ledger (id_ledger),
    id_account         char(36)    primary key,
    num_sequence       bigint      not null,
    cod_parent         char(36)    references account (id_account),
    txt_name           varchar(60) not null,
    txt_type           varchar(20) not null references account_type (txt_code),
    flg_opening_equity numeric(1)  default 0 not null check (flg_opening_equity in (0, 1)),
    num_closing_day    numeric(2),
    num_due_day        numeric(2),
    flg_inactive       numeric(1)  default 0 not null check (flg_inactive in (0, 1)),
    tms_created_at     timestamp   not null,
    tms_updated_at     timestamp   not null,
    constraint uq_account_sequence unique (cod_ledger, num_sequence)
);

-- The roots of the chart of accounts of the ledger, one per type that is not financial, named after it; every other account
-- hangs below one.
insert into account (cod_ledger, id_account, num_sequence, cod_parent, txt_name, txt_type, tms_created_at, tms_updated_at)
select ledger.id_ledger, root.id_account, root.num_order, null, root.txt_type, root.txt_type, current_timestamp, current_timestamp
from ledger
cross join (
    select '00000000-0000-0000-0000-000000000001' as id_account, 1 as num_order, 'ASSET' as txt_type
    union all select '00000000-0000-0000-0000-000000000002', 2, 'LIABILITY'
    union all select '00000000-0000-0000-0000-000000000003', 3, 'EQUITY'
    union all select '00000000-0000-0000-0000-000000000004', 4, 'INCOME'
    union all select '00000000-0000-0000-0000-000000000005', 5, 'EXPENSE'
) root;

-- A transaction: what its legs (transaction_split) share. num_installment_total: in how many installments it was bought, 1
-- when paid at once; dat_posted_on: the day it was bought, the one the statement shows and sorts by, the latest first; seen
-- first at installment k > 1, the probable one, k - 1 months before the day installment k shows. Removing it removes its legs,
-- and with them their links to the items of projects.
create table transaction (
    id_transaction        char(36)     primary key,
    num_installment_total numeric(3)   not null check (num_installment_total >= 1),
    dat_posted_on         date         not null,
    txt_name              varchar(80),
    txt_description       varchar(80),
    txt_note              varchar(500),
    tms_created_at        timestamp    not null,
    tms_updated_at        timestamp    not null,
    constraint ck_transaction_text check (txt_name is not null or txt_description is not null)
);

create index ix_transaction_posted_on on transaction (dat_posted_on);

-- A leg of a transaction: the amount it moves in an account; the legs of a transaction add up to zero. Paid at once
-- (num_installment_total = 1), num_installment and dat_installment_due are null, and the leg counts on dat_posted_on. Bought
-- in N installments, every installment is a pair of legs, source and destination, that adds up to zero, both with its number
-- (1..N) and dat_installment_due = dat_posted_on plus number - 1 months; bought at installment k > 1, only the pairs k..N. The
-- amounts: the purchase divided by the installments kept, cut to the cent, and the cents left over in the first one kept. An
-- installment sent again with another amount changes only its pair. A leg counts in balances, periods and reports on
-- coalesce(dat_installment_due, dat_posted_on). The rules across rows (number up to num_installment_total, the pairs, the
-- days) are the use case's; uq_transaction_split_installment keeps one leg per account and item in each installment.
-- txt_memo: what the leg is, an item of a purchase of many; legs of the same account and installment with other items are kept
-- apart. Null: none.
-- cod_item: the item of a project the leg is on (project_item, below, whose foreign key comes after it); a leg in a project is on
-- one of its items, so the item tells the project. A transaction may touch many projects, one per leg. Removing the item, or the
-- project with its items, takes the leg out of the project (on delete set null); the leg stays.
-- flg_realized: the money already moved; 0, the leg is only planned (a budget): it shows in the statement, but no balance
-- counts it until it is realized.
-- flg_reversal: 1, the leg reverses the one of the same installment and account, the other way and of the same amount, on the
-- day in dat_installment_due, even when paid at once. Each installment of a purchase has its own, marked as it is realized (as when the bank
-- confirms it); its day tells in which month it counts. A purchase not on a card may get new installments after the last
-- one, and num_installment_total grows when they go past it.
-- flg_reversal 2: the leg gives back part of an item of the purchase, as the bank credited it (a refund): any amount, in no
-- installment, on the day in dat_installment_due; a pair of legs, out of the account of the item (with its txt_memo and
-- cod_item) and into the account the purchase was paid from. It reverses no installment.
create table transaction_split (
    id_split            char(36)       primary key,
    cod_transaction     char(36)       not null references transaction (id_transaction) on delete cascade,
    cod_account         char(36)       not null references account (id_account),
    num_split           numeric(3)     not null,
    dec_amount          numeric(12, 2) not null,
    num_installment     numeric(3)     check (num_installment >= 1),
    dat_installment_due date,
    flg_realized        numeric(1)     default 1 not null check (flg_realized in (0, 1)),
    flg_reversal        numeric(1)     default 0 not null check (flg_reversal in (0, 1, 2)),
    txt_memo            varchar(80),
    cod_item            char(36),
    tms_created_at      timestamp      not null,
    tms_updated_at      timestamp      not null,
    constraint uq_transaction_split unique (cod_transaction, num_split),
    constraint uq_transaction_split_installment unique (cod_transaction, num_installment, cod_account, flg_reversal, txt_memo, cod_item),
    constraint ck_transaction_split_installment check (
        (flg_reversal = 1 and dat_installment_due is not null)
        or (flg_reversal = 2 and num_installment is null and dat_installment_due is not null)
        or (flg_reversal = 0 and (num_installment is null) = (dat_installment_due is null)))
);

create index ix_transaction_split_account on transaction_split (cod_account);

-- A project: only a name, unique in its ledger; its items are in project_item, and the legs of the transactions on them point at
-- them (transaction_split.cod_item). Removing it removes its items, and the legs leave it.
create table project (
    cod_ledger     char(36)    not null references ledger (id_ledger),
    id_project     char(36)    primary key,
    txt_name       varchar(60) not null,
    tms_created_at timestamp   not null,
    tms_updated_at timestamp   not null,
    constraint uq_project_name unique (cod_ledger, txt_name)
);

-- A group of projects, created by the user: only a name, unique in its ledger; its projects are in project_group_member.
create table project_group (
    cod_ledger     char(36)    not null references ledger (id_ledger),
    id_group       char(36)    primary key,
    txt_name       varchar(60) not null,
    tms_created_at timestamp   not null,
    tms_updated_at timestamp   not null,
    constraint uq_project_group_name unique (cod_ledger, txt_name)
);

-- The projects of a group: a project is in one group at most; removing either removes the row.
create table project_group_member (
    cod_project    char(36)  primary key references project (id_project) on delete cascade,
    cod_group      char(36)  not null references project_group (id_group) on delete cascade,
    tms_created_at timestamp not null
);

create index ix_project_group_member_group on project_group_member (cod_group);

-- An item of a project: something it plans to spend on, in an account of expenses (a group, the first level below the root, or
-- an account below it). dec_amount: what it is expected to cost. Removing the project removes its items; removing the account
-- removes the items on it (and the transactions linked to them leave the project).
create table project_item (
    id_item         char(36)       primary key,
    cod_project     char(36)       not null references project (id_project) on delete cascade,
    cod_account     char(36)       not null references account (id_account) on delete cascade,
    txt_description varchar(80)    not null,
    dec_amount      numeric(12, 2) not null check (dec_amount > 0),
    tms_created_at  timestamp      not null,
    tms_updated_at  timestamp      not null
);

create index ix_project_item_project on project_item (cod_project);

-- A budget: the year it plans, month by month in budget_item; one per year in its ledger.
create table budget (
    cod_ledger     char(36)   not null references ledger (id_ledger),
    id_budget      char(36)   primary key,
    num_year       numeric(4) not null,
    tms_created_at timestamp  not null,
    tms_updated_at timestamp  not null,
    constraint uq_budget_year unique (cod_ledger, num_year)
);

-- The value planned for an account of income or expense in a month of the year of its budget; a month without a row plans
-- nothing. Deleting an account moves what it plans to the account its transactions move to, when a budget plans that one
-- (AccountUseCaseImpl); otherwise the rows go with it.
create table budget_item (
    cod_budget  char(36)       not null references budget (id_budget) on delete cascade,
    cod_account char(36)       not null references account (id_account) on delete cascade,
    num_month   numeric(2)     not null check (num_month between 1 and 12),
    dec_amount  numeric(12, 2) not null check (dec_amount > 0),
    primary key (cod_budget, cod_account, num_month)
);

-- The legs of the transactions on an item of a project: transaction_split.cod_item, whose table comes before project_item.
alter table transaction_split
    add constraint fk_transaction_split_item foreign key (cod_item) references project_item (id_item) on delete set null;

create index ix_transaction_split_item on transaction_split (cod_item);

-- The settings of the interface, read by the application: one row per name, the value as text. DURATION_TOAST: how long a
-- notice stays on screen; DURATION_HIGHLIGHT: how long the line just edited in a table stays marked; both in whole seconds.
create table configuration (
    txt_name  varchar(40)  primary key,
    txt_value varchar(200) not null
);

insert into configuration (txt_name, txt_value)
values
    ('DURATION_TOAST',     '3'),
    ('DURATION_HIGHLIGHT', '5');
