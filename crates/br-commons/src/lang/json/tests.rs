use super::*;
use crate::serializer::{Node, Serializer, SerializerExt};
use crate::{json_enum, json_record};

#[derive(Debug, PartialEq)]
enum Kind {
    Debit,
    Credit,
}
json_enum!(Kind { Debit = "DEBIT", Credit = "CREDIT" });

#[derive(Debug, PartialEq)]
struct Entry {
    id: String,
    description: String,
    kind: Kind,
    cents: i32,
}
json_record!(Entry {
    id,
    description,
    kind,
    cents
});

const ID: &str = "00000000-0000-0000-0000-000000000001";

fn entry(description: &str, kind: Kind, cents: i32) -> Entry {
    Entry {
        id: ID.to_owned(),
        description: description.to_owned(),
        kind,
        cents,
    }
}

#[test]
fn writes_and_reads_records() {
    let json = write(&entry("PADARIA", Kind::Debit, 1250)).unwrap();
    assert_eq!(
        json,
        format!(r#"{{"id":"{ID}","description":"PADARIA","kind":"DEBIT","cents":1250}}"#)
    );
    let document = from(&json).unwrap();
    assert_eq!(
        document.as_type::<Entry>(),
        Ok(entry("PADARIA", Kind::Debit, 1250))
    );
    assert_eq!(
        document.as_string("description").as_deref(),
        Some("PADARIA")
    );
}

#[test]
fn reads_top_level_arrays() {
    let entries = vec![entry("A", Kind::Credit, 1), entry("B", Kind::Debit, 2)];
    let json = write(&entries.iter().map(ToJson::to_json).collect::<Vec<_>>()).unwrap();
    assert_eq!(from(&json).unwrap().as_list_of::<Entry>(), Ok(entries));
}

#[test]
fn empty_document_has_no_keys() {
    assert!(from("{}").unwrap().is_empty());
    assert!(from("[]").unwrap().is_empty());
    assert!(!from(r#"{"a":1}"#).unwrap().is_empty());
}

/// O que o [`Serializer`](crate::serializer::Serializer) dá aos formatos: chaves pontuadas, escalares, padrões e enums.
#[test]
fn reads_keys_scalars_and_enums_like_yaml() {
    let json = from(
        r#"{"server":{"port":8080,"debug":true,"ratio":0.5,"tags":["a","b"]},"kind":"CREDIT","other":"NOPE"}"#,
    )
    .unwrap();
    assert!(json.contains("server.port"));
    assert!(json.contains("server.tags.1"));
    assert!(!json.contains("server.none"));
    assert_eq!(json.as_int("server.port"), Some(8080));
    assert_eq!(json.as_long("server.port"), Some(8080));
    assert_eq!(json.as_boolean("server.debug"), Some(true));
    assert_eq!(json.as_double("server.ratio"), Some(0.5));
    assert_eq!(json.as_string("server.tags.1").as_deref(), Some("b"));
    assert_eq!(json.as_int_or("server.missing", 7), 7);
    assert_eq!(json.as_enum("kind", Kind::from_name), Some(Kind::Credit));
    assert_eq!(json.as_enum("other", Kind::from_name), None);
    assert_eq!(json.as_enum("missing", Kind::from_name), None);
}

#[test]
fn same_text_gives_the_same_document() {
    assert!(Arc::ptr_eq(
        &from(r#"{"a":1,"cache":true}"#).unwrap(),
        &from(r#"{"a":1,"cache":true}"#).unwrap()
    ));
}

#[test]
fn numbers_are_integers_unless_they_have_a_fraction_or_exponent() {
    let tree = tree(r#"[1, -2, 1.5, 1e3, 123456789012345678901234567890, 0]"#)
        .unwrap()
        .unwrap();
    assert_eq!(
        tree,
        Node::List(vec![
            Node::Int(1),
            Node::Int(-2),
            Node::Float(1.5),
            Node::Float(1000.0),
            Node::Big("123456789012345678901234567890".into()),
            Node::Int(0),
        ])
    );
}

#[test]
fn strings_unescape_and_escape() {
    let text = "tab\t\"q\" \\ \n é \u{1}";
    let json = write(text).unwrap();
    assert_eq!(json, r#""tab\t\"q\" \\ \n é \u0001""#);
    assert_eq!(tree(&json), Ok(Some(Node::Text(text.to_owned()))));
    assert_eq!(
        tree(r#""\u00e9\ud83d\ude00\/""#),
        Ok(Some(Node::Text("é😀/".to_owned())))
    );
}

#[test]
fn syntax_errors_give_the_position() {
    for bad in [
        "{} x",
        "{\"a\" 1}",
        "[1 2]",
        "{\"a\":1",
        "\"open",
        "tru",
        "[1,",
        "-",
        "{\"a\":}",
    ] {
        let error = tree(bad).unwrap_err();
        assert!(
            error.message().chars().any(|c| c.is_ascii_digit()) || bad.len() < 4,
            "{bad}: {error}"
        );
    }
    assert!(tree(r#""\q""#).is_err());
    assert_eq!(tree(""), Ok(None));
    assert_eq!(tree("  \n"), Ok(None));
}

#[test]
fn a_repeated_key_keeps_the_last() {
    assert_eq!(from(r#"{"a":1,"a":2}"#).unwrap().as_int("a"), Some(2));
}

#[test]
fn json_writes_a_document() {
    let doc = crate::serializer::builder().put("a.b", 1).build();
    assert_eq!(write(&*doc).unwrap(), r#"{"a":{"b":1}}"#);
    assert!(from(&write(&*doc).unwrap()).unwrap().contains("a.b"));
}

#[test]
fn pretty_indents_by_two_and_reads_back_the_same() {
    let mut value = crate::serializer::Map::new();
    value.insert("a", Node::Int(1));
    value.insert("none", Node::Null);
    value.insert(
        "list",
        Node::List(vec![
            Node::Text("x".into()),
            Node::Map([("k", Node::Bool(true))].into_iter().collect()),
        ]),
    );
    value.insert("empty", Node::List(vec![]));
    value.insert(
        "item",
        Node::Map(
            [
                ("name", Node::Text("n".into())),
                ("count", Node::Int(2)),
                ("tags", Node::List(vec![])),
            ]
            .into_iter()
            .collect(),
        ),
    );
    let value = Node::Map(value);

    let pretty = pretty(&value).unwrap();

    assert_eq!(
        pretty,
        r#"{
  "a": 1,
  "none": null,
  "list": [
    "x",
    {
      "k": true
    }
  ],
  "empty": [],
  "item": {
    "name": "n",
    "count": 2,
    "tags": []
  }
}"#
    );
    assert_eq!(
        write(&from(&write(&value).unwrap()).unwrap().node().clone()),
        write(&from(&pretty).unwrap().node().clone())
    );
    assert_eq!(tree(&pretty), Ok(Some(value)));
}

struct Item {
    name: String,
    count: i32,
    tags: Vec<String>,
}
json_record!(Item { name, count, tags });

fn item(name: &str, count: i32) -> Item {
    Item {
        name: name.to_owned(),
        count,
        tags: vec![],
    }
}

#[test]
fn entity_diff_lists_the_components_that_changed() {
    assert_eq!(
        entity_diff(Some(&item("a", 1)), &item("a", 1)),
        " (no changes)"
    );
    assert_eq!(
        entity_diff(Some(&item("a", 1)), &item("b", 2)),
        "\n  count: 1 → 2\n  name: a → b"
    );
    assert_eq!(entity_diff(None, &"x".to_owned()), " [NEW] x");
    assert_eq!(
        entity_diff(Some(&"a".to_owned()), &"b".to_owned()),
        " (diff unavailable: not an object: String)"
    );
    assert_eq!(item("a", 1).tags.len(), 0);
}
