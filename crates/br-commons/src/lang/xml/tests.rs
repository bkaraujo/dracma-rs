use super::*;
use crate::serializer::SerializerExt;
use crate::serializer::testing::{TempDir, map, text};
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

#[derive(Debug, PartialEq)]
struct Statement {
    account: String,
    entries: Vec<Entry>,
}
json_record!(Statement { account, entries });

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
    let value = entry("PÃO & CAFÉ <1>", Kind::Debit, 1250);
    let xml = write_root(&value, "entry").unwrap();
    assert_eq!(
        xml,
        format!(
            "<entry><id>{ID}</id><description>PÃO &amp; CAFÉ &lt;1&gt;</description><kind>DEBIT</kind><cents>1250</cents></entry>"
        )
    );
    assert_eq!(from_text(&xml).unwrap().as_type::<Entry>(), Ok(value));
}

#[test]
fn list_under_a_key_repeats_the_element() {
    let statement = Statement {
        account: "123".into(),
        entries: vec![entry("A", Kind::Credit, 1), entry("B", Kind::Debit, 2)],
    };
    let xml = write(&statement).unwrap();
    assert!(
        xml.starts_with("<root><account>123</account><entries><id>"),
        "{xml}"
    );
    assert_eq!(
        from_text(&xml).unwrap().as_type::<Statement>(),
        Ok(statement)
    );
}

#[test]
fn list_not_under_a_key_becomes_items() {
    let xml = write(&vec![Some("a"), None, Some("b")]).unwrap();
    assert_eq!(xml, "<root><item>a</item><item/><item>b</item></root>");
    let read = from_text(&xml).unwrap();
    assert_eq!(read.as_string("item.0").as_deref(), Some("a"));
    assert_eq!(read.as_string("item.1"), None);
    assert_eq!(read.as_string("item.2").as_deref(), Some("b"));
}

/// Atributos e elementos são chaves; o texto ao lado deles é "value"; irmãos repetidos são uma lista.
#[test]
fn reads_attributes_text_and_repeated_siblings() {
    let xml = from_text(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!-- configuration -->
<server port="8080" debug="true">
  <host>localhost</host>
  <tag>a</tag>
  <tag><![CDATA[<b>]]></tag>
  <limit unit="MB">512</limit>
  <empty/>
</server>"#,
    )
    .unwrap();
    assert_eq!(xml.as_int("port"), Some(8080));
    assert_eq!(xml.as_boolean("debug"), Some(true));
    assert_eq!(xml.as_string("host").as_deref(), Some("localhost"));
    assert_eq!(xml.as_string("tag.1").as_deref(), Some("<b>"));
    assert_eq!(xml.list("tag").len(), 2);
    assert_eq!(xml.as_string("limit.unit").as_deref(), Some("MB"));
    assert_eq!(xml.as_int(&format!("limit.{TEXT}")), Some(512));
    assert!(xml.contains("empty"));
    assert_eq!(xml.as_string("empty"), None);
    assert_eq!(xml.as_int_or("missing", 7), 7);
}

#[test]
fn namespace_prefixes_are_dropped() {
    let xml =
        from_text(r#"<a:doc xmlns:a="urn:a" xmlns:b="urn:b" b:id="1"><a:name>x</a:name></a:doc>"#)
            .unwrap();
    assert_eq!(xml.as_string("id").as_deref(), Some("1"));
    assert_eq!(xml.as_string("name").as_deref(), Some("x"));
    assert!(!xml.contains("xmlns:a"));
}

#[test]
fn scalar_root_is_the_document() {
    assert_eq!(write("x").unwrap(), "<root>x</root>");
    assert!(from_text("<root/>").unwrap().is_empty());
    assert_eq!(
        from_text("<!DOCTYPE root><root><a>1</a></root>")
            .unwrap()
            .as_string("a")
            .as_deref(),
        Some("1")
    );
}

#[test]
fn entities_and_character_references_are_decoded() {
    let xml = from_text("<a x=\"1 &lt; 2\"><b>&amp;&#65;&#x42;&quot;&apos;</b><c>l1\r\nl2</c></a>")
        .unwrap();
    assert_eq!(xml.as_string("x").as_deref(), Some("1 < 2"));
    assert_eq!(xml.as_string("b").as_deref(), Some("&AB\"'"));
    assert_eq!(xml.as_string("c").as_deref(), Some("l1\nl2"));
}

#[test]
fn malformed_text_fails_with_position() {
    let error = from_text("<a><b></a>").unwrap_err();
    assert!(error.message().contains('1'), "{error}");
    for bad in [
        "<a/><b/>",
        "",
        "   ",
        "<a>",
        "<a b=1/>",
        "<a b=\"1\" b=\"2\"/>",
        "<a>&nope;</a>",
        "text",
        "<a></b>",
        "<1a/>",
        "<a><!-- open</a>",
    ] {
        assert!(from_text(bad).is_err(), "{bad:?}");
    }
}

#[test]
fn external_entities_are_rejected() {
    let dir = TempDir::new();
    let secret = dir.join("secret.txt");
    std::fs::write(&secret, "SECRET").unwrap();
    let xml = format!(
        "<!DOCTYPE a [<!ENTITY x SYSTEM \"file://{}\">]><a>&x;</a>",
        secret.display()
    );
    assert!(from_text(&xml).is_err());
}

#[test]
fn invalid_names_and_characters_are_rejected() {
    assert!(write(&map(vec![("1st", text("x"))])).is_err());
    assert!(write(&map(vec![("a b", text("x"))])).is_err());
    assert!(write("\u{1}").is_err());
}

#[test]
fn saves_keeping_the_root_and_reads_back() {
    let dir = TempDir::new();
    let path = dir.join("app.xml");
    std::fs::write(&path, "<config><server><port>8080</port></server></config>").unwrap();
    let cfg = from_path(Some(&path));
    assert_eq!(cfg.as_int("server.port"), Some(8080));

    save(
        &*crate::serializer::edit(&*cfg)
            .put("server.port", 9090)
            .append_item("users", "name", "ana")
            .build(),
    );

    let saved = std::fs::read_to_string(&path).unwrap();
    assert!(
        saved.starts_with(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<config>\n  <server>\n    <port>9090</port>"
        ),
        "{saved}"
    );
    let reread = from_path(Some(&path));
    assert_eq!(reread.as_int("server.port"), Some(9090));
    assert_eq!(reread.as_string("users.name").as_deref(), Some("ana"));
}

#[test]
fn a_new_file_gets_the_default_root() {
    let dir = TempDir::new();
    let path = dir.join("new.xml");
    save_to(&*crate::serializer::builder().put("a", 1).build(), &path);
    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<root>\n  <a>1</a>\n</root>\n"
    );
}

#[test]
fn missing_file_is_empty() {
    let dir = TempDir::new();
    assert!(from_path(Some(&dir.join("none.xml"))).is_empty());
    assert!(from_path(None).is_empty());
}

#[test]
fn text_beside_children_is_the_value_key() {
    let tree =
        crate::serializer::Pipeline::tree_with(&*emitter("<a x=\"1\">hi</a>"), Repeated::Collect);
    assert_eq!(
        tree,
        Ok(Some(map(vec![("x", text("1")), (TEXT, text("hi"))])))
    );
}

#[test]
fn text_beside_only_attributes_keeps_its_spaces() {
    let tree =
        crate::serializer::Pipeline::tree_with(&*emitter("<a x=\"1\"> hi </a>"), Repeated::Collect);
    assert_eq!(
        tree,
        Ok(Some(map(vec![("x", text("1")), (TEXT, text(" hi "))])))
    );
}
