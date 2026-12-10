//! `ProjectUseCaseTest`, `ProjectGroupUseCaseTest`, `ProjectItemUseCaseTest` e as leituras do uso (`ProjectUsage`,
//! `ReportProjectReadsTest`) do Java, sobre o PostgreSQL: as regras que a tela não alcança e o que um projeto usou.

use super::testing::{Book, database_or_skip};
use crate::domain::{Project, ProjectGroup, ProjectItem};
use br_commons::business::BusinessError;
use br_commons::chrono::Date;
use br_commons::money::MonetaryAmount;

fn key<T: std::fmt::Debug>(result: Result<T, BusinessError>) -> String {
    result.unwrap_err().key().to_owned()
}

fn hundred() -> MonetaryAmount {
    MonetaryAmount::of_whole(100)
}

fn day() -> Date {
    Date::new(2027, 2, 5).unwrap()
}

#[test]
fn a_project_has_a_name_of_its_own_and_is_found_by_its_id() {
    let book = Book::new(database_or_skip!());
    assert_eq!(key(book.projects.create("  ")), "project.name.required");
    assert_eq!(
        key(book.projects.create(&"p".repeat(61))),
        "project.name.too_long"
    );
    let reform = book.projects.create(" Reforma ").unwrap();
    assert_eq!(reform.name, "Reforma");
    assert_eq!(
        key(book.projects.create("REFORMA")),
        "project.name.repeated"
    );
    let works = book.projects.create("Obras").unwrap();
    assert_eq!(
        key(book.projects.update(&works, "reforma")),
        "project.name.repeated"
    );
    assert_eq!(
        book.projects.update(&reform, "reforma").unwrap().name,
        "reforma"
    );
    assert_eq!(
        book.projects.find(&reform.id.to_uppercase()).unwrap(),
        Some(reform.clone())
    );
    assert_eq!(book.projects.find("not-an-id").unwrap(), None);
    assert_eq!(
        book.projects.find(&br_commons::strings::uuid()).unwrap(),
        None
    );
    let names: Vec<String> = book
        .projects
        .projects()
        .unwrap()
        .into_iter()
        .map(|project| project.name)
        .collect();
    assert_eq!(names, ["Obras", "reforma"]);
}

#[test]
fn a_project_gone_is_not_found() {
    let book = Book::new(database_or_skip!());
    let gone = Project::new(br_commons::strings::uuid(), "Sumido");
    assert_eq!(
        book.projects.update(&gone, "Outro"),
        Err(BusinessError::not_found(
            "project.not_found",
            br_commons::args![gone.id.as_str()]
        ))
    );
    assert_eq!(key(book.projects.delete(&gone)), "project.not_found");
    assert_eq!(
        key(book
            .projects
            .create_item(&gone, &book.rent, "Tinta", hundred())),
        "project.not_found"
    );
}

#[test]
fn a_group_has_a_name_of_its_own_and_what_is_gone_is_not_found() {
    let book = Book::new(database_or_skip!());
    let events = book.groups.create(" Eventos ").unwrap();
    assert_eq!(events.name, "Eventos");
    assert_eq!(book.groups.find(&events.id).unwrap(), Some(events.clone()));
    assert_eq!(book.groups.find("abc").unwrap(), None);
    assert_eq!(key(book.groups.create(" ")), "project.group.name.required");
    assert_eq!(
        key(book.groups.create(&"g".repeat(61))),
        "project.group.name.too_long"
    );
    assert_eq!(
        key(book.groups.create("EVENTOS")),
        "project.group.name.repeated"
    );
    let works = book.groups.create("Obras").unwrap();
    assert_eq!(
        key(book.groups.update(&works, "eventos")),
        "project.group.name.repeated"
    );
    let names: Vec<String> = book
        .groups
        .groups()
        .unwrap()
        .into_iter()
        .map(|group| group.name)
        .collect();
    assert_eq!(names, ["Eventos", "Obras"]);

    let project = book.projects.create("Reforma").unwrap();
    let gone = ProjectGroup::new(br_commons::strings::uuid(), "Sumido");
    book.groups.assign(&project, Some(&works)).unwrap();
    assert_eq!(
        key(book.groups.update(&gone, "Outro")),
        "project.group.not_found"
    );
    assert_eq!(key(book.groups.delete(&gone)), "project.group.not_found");
    assert_eq!(
        key(book.groups.assign(&project, Some(&gone))),
        "project.group.not_found"
    );
    let memberships = book.reports.memberships().unwrap();
    assert_eq!(
        memberships.get(&project.id),
        Some(&works),
        "a refusal moved the project"
    );
    book.projects.delete(&project).unwrap();
    assert_eq!(
        key(book.groups.assign(&project, Some(&works))),
        "project.not_found"
    );
    assert!(book.reports.memberships().unwrap().is_empty());
}

#[test]
fn removing_a_group_leaves_its_projects_in_none() {
    let book = Book::new(database_or_skip!());
    let trips = book.groups.create("Viagens").unwrap();
    let project = book.projects.create("Praia").unwrap();
    book.groups.assign(&project, Some(&trips)).unwrap();
    book.groups.delete(&trips).unwrap();
    assert!(book.reports.memberships().unwrap().is_empty());
    assert_eq!(book.projects.projects().unwrap(), [project]);
}

#[test]
fn an_item_needs_a_description_that_fits_a_positive_value_and_an_account_of_expenses() {
    let book = Book::new(database_or_skip!());
    let reform = book.projects.create("Reforma").unwrap();
    let create = |account, description: &str, expected| {
        key(book
            .projects
            .create_item(&reform, account, description, expected))
    };
    assert_eq!(
        create(&book.rent, "  ", hundred()),
        "project.item.description.required"
    );
    assert_eq!(
        create(&book.rent, "d", hundred()),
        "project.item.description.too_short"
    );
    assert_eq!(
        create(&book.rent, &"d".repeat(81), hundred()),
        "transaction.description.too_long"
    );
    assert_eq!(
        create(&book.rent, "Tinta", MonetaryAmount::ZERO),
        "project.item.expected.invalid"
    );
    assert_eq!(
        create(&book.bank, "Tinta", hundred()),
        "project.item.account.invalid"
    );
    assert_eq!(
        create(&book.expenses, "Tinta", hundred()),
        "project.item.account.invalid"
    );
    assert!(
        book.projects.items(&reform).unwrap().is_empty(),
        "a refusal created an item"
    );

    let created = book
        .projects
        .create_item(&reform, &book.rent, " Tinta ", hundred())
        .unwrap();
    assert_eq!(created.description, "Tinta");
    let found = book.projects.item(&created.id).unwrap().unwrap();
    assert_eq!(found.project, reform);
    assert_eq!(found.account, book.rent);
    assert_eq!(found.group(), &book.housing);
    assert_eq!(found.expected, hundred());
    assert_eq!(book.projects.item("não é um id").unwrap(), None);
    assert_eq!(
        book.projects.item(&br_commons::strings::uuid()).unwrap(),
        None
    );

    let group = book
        .projects
        .create_item(&reform, &book.housing, "Obra", MonetaryAmount::cents(1050))
        .unwrap();
    assert_eq!(
        group.group(),
        &book.housing,
        "a group of expenses is its own"
    );
    let expected = book.reports.expected().unwrap();
    assert_eq!(expected[&reform.id], MonetaryAmount::cents(11_050));
}

#[test]
fn an_item_gone_is_not_found_and_a_refusal_changes_nothing() {
    let book = Book::new(database_or_skip!());
    let reform = book.projects.create("Reforma").unwrap();
    let missing = ProjectItem {
        id: br_commons::strings::uuid(),
        project: reform.clone(),
        account: book.rent.clone(),
        description: "Fantasma".to_owned(),
        expected: hundred(),
    };
    assert_eq!(
        key(book
            .projects
            .update_item(&missing, &book.rent, "Outro", hundred())),
        "project.item.not_found"
    );
    assert_eq!(
        key(book.projects.delete_item(&missing)),
        "project.item.not_found"
    );
    assert_eq!(
        key(book.projects.unlink(&missing, &br_commons::strings::uuid())),
        "project.item.not_found"
    );
    let item = book
        .projects
        .create_item(&reform, &book.rent, "Tinta", hundred())
        .unwrap();
    assert_eq!(
        key(book.projects.update_item(&item, &book.rent, "", hundred())),
        "project.item.description.required"
    );
    assert_eq!(
        book.projects.item(&item.id).unwrap().unwrap().description,
        "Tinta"
    );
    book.projects.unlink(&item, "não é um id").unwrap();
    book.projects
        .unlink(&item, &br_commons::strings::uuid())
        .unwrap();
    let updated = book
        .projects
        .update_item(&item, &book.market, "Feira", MonetaryAmount::cents(5_000))
        .unwrap();
    let stored = book.projects.item(&item.id).unwrap().unwrap();
    assert_eq!(
        (stored.account, stored.description, stored.expected),
        (
            updated.account,
            "Feira".to_owned(),
            MonetaryAmount::cents(5_000)
        )
    );
    assert_eq!(book.projects.items(&reform).unwrap().len(), 1);
}

#[test]
fn the_report_has_the_use_of_each_item_and_of_each_group_of_expenses() {
    let book = Book::new(database_or_skip!());
    let reform = book.projects.create("Reforma").unwrap();
    let empty = book.reports.report(&reform).unwrap();
    assert!(empty.items.is_empty() && empty.groups.is_empty());

    let paint = book
        .projects
        .create_item(&reform, &book.rent, "Tinta", hundred())
        .unwrap();
    let lunch = book
        .projects
        .create_item(
            &reform,
            &book.restaurant,
            "Almoço",
            MonetaryAmount::of_whole(10),
        )
        .unwrap();
    book.projects
        .create_item(&reform, &book.market, "Feira", MonetaryAmount::of_whole(50))
        .unwrap();
    let first = book.spend(&paint, &book.rent, 4_000, day(), true);
    book.spend(
        &paint,
        &book.rent,
        2_000,
        Date::new(2027, 1, 7).unwrap(),
        true,
    );
    book.spend(&paint, &book.rent, 999, day(), false);
    book.spend(&lunch, &book.restaurant, 3_000, day(), true);

    let report = book.reports.report(&reform).unwrap();
    let items: Vec<(String, i64, MonetaryAmount)> = report
        .items
        .iter()
        .map(|line| (line.item.description.clone(), line.entries, line.used))
        .collect();
    assert_eq!(
        items,
        [
            ("Tinta".to_owned(), 3, MonetaryAmount::cents(6_000)),
            ("Almoço".to_owned(), 1, MonetaryAmount::cents(3_000)),
            ("Feira".to_owned(), 0, MonetaryAmount::ZERO),
        ],
        "a planned transaction counts, but uses nothing"
    );
    let groups: Vec<(String, MonetaryAmount, MonetaryAmount)> = report
        .groups
        .iter()
        .map(|line| (line.group.name.clone(), line.expected, line.used))
        .collect();
    assert_eq!(
        groups,
        [
            (
                "Alimentação".to_owned(),
                MonetaryAmount::of_whole(10),
                MonetaryAmount::of_whole(30)
            ),
            (
                "Moradia".to_owned(),
                MonetaryAmount::of_whole(150),
                MonetaryAmount::of_whole(60)
            ),
        ],
        "in the order of the chart"
    );
    assert_eq!(book.reports.transactions(&reform).unwrap(), 4);

    let entries = book.reports.entries(&paint).unwrap();
    assert_eq!(
        (entries[0].date, entries[0].amount),
        (Date::new(2027, 1, 7).unwrap(), MonetaryAmount::cents(2_000)),
        "by the day of the purchase"
    );
    let mut same_day: Vec<MonetaryAmount> = entries[1..].iter().map(|entry| entry.amount).collect();
    same_day.sort_by_key(|amount| amount.minor());
    assert_eq!(
        same_day,
        [MonetaryAmount::cents(999), MonetaryAmount::cents(4_000)]
    );
    assert!(entries.iter().all(|entry| entry.description == "Compra"));

    book.projects.unlink(&paint, &first).unwrap();
    assert_eq!(book.reports.entries(&paint).unwrap().len(), 2);
    assert_eq!(book.reports.transactions(&reform).unwrap(), 3);

    book.projects.delete_item(&lunch).unwrap();
    assert_eq!(
        book.reports.transactions(&reform).unwrap(),
        2,
        "the legs leave the project"
    );
    book.projects.delete(&reform).unwrap();
    assert!(book.project_repository.list().unwrap().is_empty());
    let left: i64 = book
        .database
        .query(
            "select count(*) from transaction_split where cod_item is not null",
            &[],
        )
        .unwrap()[0]
        .get_at(0)
        .unwrap();
    assert_eq!(left, 0, "the transactions stay, in no project");
    let kept: i64 = book
        .database
        .query("select count(*) from transaction", &[])
        .unwrap()[0]
        .get_at(0)
        .unwrap();
    assert_eq!(kept, 4);
}
