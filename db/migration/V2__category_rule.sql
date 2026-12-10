-- A rule of category of the import: the line whose name starts with txt_prefix, whatever the case of the letters, goes to
-- cod_account. num_uses: how many lines imported took it. Removing the account removes its rules.
create table category_rule (
    cod_ledger     char(36)    not null references ledger (id_ledger),
    id_rule        char(36)    primary key,
    txt_prefix     varchar(80) not null,
    cod_account    char(36)    not null references account (id_account) on delete cascade,
    num_uses       numeric(9)  not null default 0 check (num_uses >= 0),
    tms_created_at timestamp   not null,
    tms_updated_at timestamp   not null,
    constraint uq_category_rule_prefix unique (cod_ledger, txt_prefix)
);
