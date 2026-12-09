use super::*;
use crate::logger::LogLevel;
use crate::serializer::testing::{TempDir, map, text};
use crate::serializer::{Map, NodeEmitter, Pipeline, SerializerExt};

fn parse(lines: &[&str]) -> Result<Option<Node>> {
    Pipeline::tree(&*emitter(&lines.join("\n")))
}

fn tree(lines: &[&str]) -> Node {
    parse(lines).unwrap().unwrap()
}

fn list(items: Vec<Node>) -> Node {
    Node::List(items)
}

fn write_tree(node: &Node) -> String {
    Pipeline::print(&NodeEmitter(node), printer::YamlPrinter::new()).unwrap()
}

fn config(pairs: Vec<(&str, Node)>) -> Arc<Document> {
    from_map(pairs.into_iter().collect::<Map>())
}

// ── factory ──────────────────────────────────────────────────────────────

#[test]
fn from_empty_is_empty() {
    assert!(from_empty().is_empty());
}

#[test]
fn from_populated_map_is_not_empty() {
    assert!(!config(vec![("key", text("value"))]).is_empty());
}

#[test]
fn from_no_path_is_empty() {
    assert!(from_path(None).is_empty());
}

// ── queries ──────────────────────────────────────────────────────────────

#[test]
fn contains_present_missing_and_nested_keys() {
    let yaml = config(vec![
        ("host", text("localhost")),
        ("server", map(vec![("port", Node::Int(8080))])),
    ]);
    assert!(yaml.contains("host"));
    assert!(!yaml.contains("port"));
    assert!(yaml.contains("server.port"));
}

#[test]
fn as_string_and_defaults() {
    let yaml = config(vec![("name", text("Alice"))]);
    assert_eq!(yaml.as_string("name").as_deref(), Some("Alice"));
    assert_eq!(yaml.as_string("missing"), None);
    assert_eq!(yaml.as_string_or("missing", "default"), "default");
    assert_eq!(yaml.as_string_or("name", "default"), "Alice");
}

#[test]
fn as_int_from_number_or_text() {
    let yaml = config(vec![("port", Node::Int(8080)), ("text", text("8080"))]);
    assert_eq!(yaml.as_int("port"), Some(8080));
    assert_eq!(yaml.as_int("text"), Some(8080));
    assert_eq!(yaml.as_int("none"), None);
    assert_eq!(yaml.as_int_or("none", 9090), 9090);
}

#[test]
fn as_long_double_and_boolean() {
    let yaml = config(vec![
        ("ttl", Node::Int(86400)),
        ("ratio", Node::Float(0.5)),
        ("enabled", Node::Bool(true)),
        ("disabled", Node::Bool(false)),
    ]);
    assert_eq!(yaml.as_long("ttl"), Some(86400));
    assert_eq!(yaml.as_long_or("none", 100), 100);
    assert_eq!(yaml.as_double("ratio"), Some(0.5));
    assert_eq!(yaml.as_double_or("none", 1.0), 1.0);
    assert_eq!(yaml.as_boolean("enabled"), Some(true));
    assert_eq!(yaml.as_boolean("disabled"), Some(false));
    assert!(yaml.as_boolean_or("none", true));
}

#[test]
fn as_enum_valid_missing_and_invalid() {
    let yaml = config(vec![("level", text("DEBUG")), ("bad", text("NONEXISTENT"))]);
    let parse = |name: &str| match name {
        "DEBUG" => Some(LogLevel::Debug),
        _ => None,
    };
    assert_eq!(yaml.as_enum("level", parse), Some(LogLevel::Debug));
    assert_eq!(yaml.as_enum("missing", parse), None);
    assert_eq!(yaml.as_enum("bad", parse), None);
}

#[test]
fn subtree_list_and_folder() {
    let yaml = config(vec![(
        "db",
        map(vec![("host", text("localhost")), ("port", Node::Int(5432))]),
    )]);
    let sub = yaml.subtree("db").unwrap();
    assert_eq!(sub.as_string("host").as_deref(), Some("localhost"));
    assert_eq!(sub.as_int("port"), Some(5432));
    assert!(from_empty().subtree("db").is_none());
    assert!(from_empty().list("items").is_empty());
    assert_eq!(from_empty().folder(), None);
    assert_eq!(
        config(vec![("server", map(vec![("host", text("example.com"))]))])
            .as_string("server.host")
            .as_deref(),
        Some("example.com")
    );
}

struct Server {
    host: String,
    port: i32,
}
crate::json_record!(Server { host, port });

#[test]
fn as_type_binds_the_document_to_a_struct() {
    let server = config(vec![("host", text("localhost")), ("port", Node::Int(8080))])
        .as_type::<Server>()
        .unwrap();
    assert_eq!((server.host.as_str(), server.port), ("localhost", 8080));
}

#[test]
fn as_string_trims_and_still_reads_nested_keys() {
    let yaml = config(vec![("server", map(vec![("name", text("  Alice  "))]))]);
    assert_eq!(yaml.as_string("server.name").as_deref(), Some("Alice"));
    assert!(yaml.contains("server.name"));
}

// ── persistence ──────────────────────────────────────────────────────────

#[test]
fn create_save_and_read_back() {
    let dir = TempDir::new();
    let file = dir.join("app.yaml");
    save_to(
        &*crate::serializer::builder()
            .put("server.port", 8080)
            .append_item("users", "name", "ana")
            .build(),
        &file,
    );

    let read = from_path(Some(&file));
    assert_eq!(read.as_int("server.port"), Some(8080));
    assert_eq!(read.as_string("users.0.name").as_deref(), Some("ana"));
    assert_eq!(read.folder().as_deref(), Some(dir.path()));
}

#[test]
fn same_file_comes_from_the_cache_until_saved() {
    let dir = TempDir::new();
    let file = dir.join("app.yaml");
    save_to(&*crate::serializer::builder().put("port", 1).build(), &file);

    let first = from_path(Some(&file));
    assert!(Arc::ptr_eq(&first, &from_path(Some(&file))));

    save(&*crate::serializer::edit(&*first).put("port", 2).build());
    assert_eq!(from_path(Some(&file)).as_int("port"), Some(2));
    assert_eq!(first.as_int("port"), Some(1));
}

#[test]
fn missing_empty_and_invalid_files_are_empty() {
    let dir = TempDir::new();
    assert!(from_path(Some(&dir.join("none.yaml"))).is_empty());
    std::fs::write(dir.join("empty.yaml"), "").unwrap();
    assert!(from_path(Some(&dir.join("empty.yaml"))).is_empty());
    std::fs::write(dir.join("bad.yaml"), "a: &x 1").unwrap();
    assert!(from_path(Some(&dir.join("bad.yaml"))).is_empty());
    std::fs::write(dir.join("list.yaml"), "- 1\n- 2").unwrap();
    assert!(from_path(Some(&dir.join("list.yaml"))).is_empty());
    assert!(from_text("- 1").is_err());
}

// ── the reader ───────────────────────────────────────────────────────────

#[test]
fn a_configuration_file_reads_as_nested_mappings() {
    let tree = tree(&[
        "# Lookup: DRACMA_CONFIG=<file>",
        "database:",
        "  url: jdbc:h2:file:./dracmadb;DATABASE_TO_LOWER=TRUE",
        "  password: \"\"",
        "  pool:",
        "    min: 1",
        "    connection-timeout: 30000",
        "",
        "seed:",
        "  gnucash: /home/x/Família/financas.gnucash   # the book",
        "logger:",
        "  level: info",
        "  br.commons: ERROR",
    ]);

    assert_eq!(
        tree,
        map(vec![
            (
                "database",
                map(vec![
                    (
                        "url",
                        text("jdbc:h2:file:./dracmadb;DATABASE_TO_LOWER=TRUE")
                    ),
                    ("password", text("")),
                    (
                        "pool",
                        map(vec![
                            ("min", Node::Int(1)),
                            ("connection-timeout", Node::Int(30000))
                        ]),
                    ),
                ]),
            ),
            (
                "seed",
                map(vec![("gnucash", text("/home/x/Família/financas.gnucash"))]),
            ),
            (
                "logger",
                map(vec![("level", text("info")), ("br.commons", text("ERROR"))]),
            ),
        ])
    );
}

#[test]
fn sequences_may_hold_scalars_mappings_and_sequences() {
    let tree = tree(&[
        "ports:",
        "  - 80",
        "  - 443",
        "same-indent:",
        "- a",
        "- b",
        "users:",
        "  - name: ana",
        "    roles:",
        "      - admin",
        "  - name: bia",
        "    roles: []",
        "matrix:",
        "  - - 1",
        "    - 2",
        "  -",
        "    - 3",
        "empty-item:",
        "  -",
        "last: x",
    ]);

    assert_eq!(
        tree,
        map(vec![
            ("ports", list(vec![Node::Int(80), Node::Int(443)])),
            ("same-indent", list(vec![text("a"), text("b")])),
            (
                "users",
                list(vec![
                    map(vec![
                        ("name", text("ana")),
                        ("roles", list(vec![text("admin")]))
                    ]),
                    map(vec![("name", text("bia")), ("roles", list(vec![]))]),
                ]),
            ),
            (
                "matrix",
                list(vec![
                    list(vec![Node::Int(1), Node::Int(2)]),
                    list(vec![Node::Int(3)]),
                ]),
            ),
            ("empty-item", list(vec![Node::Null])),
            ("last", text("x")),
        ])
    );
}

#[test]
fn plain_scalars_follow_the_core_schema() {
    let tree = tree(&[
        "nothing:",
        "tilde: ~",
        "null: null",
        "yes: true",
        "no: False",
        "int: -42",
        "plus: +7",
        "long: 9000000000",
        "big: 123456789012345678901234567890",
        "hex: 0x1F",
        "octal: 0o17",
        "float: 1.5",
        "exp: 1e3",
        "dot: .5",
        "inf: -.inf",
        "nan: .NaN",
        "text: yes",
        "version: 1.0.0",
        "on: on",
        "colon: a:b",
        "url: http://x/y#frag",
    ]);
    let expected = [
        ("nothing", Node::Null),
        ("tilde", Node::Null),
        ("null", Node::Null),
        ("yes", Node::Bool(true)),
        ("no", Node::Bool(false)),
        ("int", Node::Int(-42)),
        ("plus", Node::Int(7)),
        ("long", Node::Int(9_000_000_000)),
        ("big", Node::Big("123456789012345678901234567890".into())),
        ("hex", Node::Int(31)),
        ("octal", Node::Int(15)),
        ("float", Node::Float(1.5)),
        ("exp", Node::Float(1000.0)),
        ("dot", Node::Float(0.5)),
        ("inf", Node::Float(f64::NEG_INFINITY)),
        ("text", text("yes")),
        ("version", text("1.0.0")),
        ("on", text("on")),
        ("colon", text("a:b")),
        ("url", text("http://x/y#frag")),
    ];
    for (key, value) in expected {
        assert_eq!(tree.get(key), Some(&value), "{key}");
    }
    assert!(matches!(tree.get("nan"), Some(Node::Float(nan)) if nan.is_nan()));
}

#[test]
fn quoted_scalars_are_text_with_their_escapes() {
    let tree = tree(&[
        "single: 'it''s # not a comment'",
        "double: \"tab\\tline\\nquote\\\" \\u00e9\\x41\"",
        "number: \"8080\"",
        "\"quoted key\": 1",
        "'true': 2",
        "apostrophe: it's",
        "empty: ''",
    ]);

    assert_eq!(tree.get("single"), Some(&text("it's # not a comment")));
    assert_eq!(tree.get("double"), Some(&text("tab\tline\nquote\" éA")));
    assert_eq!(tree.get("number"), Some(&text("8080")));
    assert_eq!(tree.get("quoted key"), Some(&Node::Int(1)));
    assert_eq!(tree.get("true"), Some(&Node::Int(2)));
    assert_eq!(tree.get("apostrophe"), Some(&text("it's")));
    assert_eq!(tree.get("empty"), Some(&text("")));
}

#[test]
fn flow_collections_nest_on_one_line() {
    assert_eq!(
        tree(&[
            "list: [1, two, [x, 3.5], {k: v}]",
            "map: {a: 1, b: [], c: {}}",
            "trailing: [1, 2,]",
            "quoted: ['a, b', \"]\"]",
        ]),
        map(vec![
            (
                "list",
                list(vec![
                    Node::Int(1),
                    text("two"),
                    list(vec![text("x"), Node::Float(3.5)]),
                    map(vec![("k", text("v"))]),
                ]),
            ),
            (
                "map",
                map(vec![
                    ("a", Node::Int(1)),
                    ("b", list(vec![])),
                    ("c", map(vec![])),
                ]),
            ),
            ("trailing", list(vec![Node::Int(1), Node::Int(2)])),
            ("quoted", list(vec![text("a, b"), text("]")])),
        ])
    );
}

#[test]
fn literal_and_folded_blocks_keep_or_join_their_lines() {
    let tree = tree(&[
        "literal: |",
        "  first",
        "    indented # kept",
        "",
        "  last",
        "strip: |-",
        "  no break",
        "keep: |+",
        "  breaks",
        "",
        "folded: >",
        "  one",
        "  two",
        "",
        "  three",
        "after: x",
    ]);

    assert_eq!(
        tree.get("literal"),
        Some(&text("first\n  indented # kept\n\nlast\n"))
    );
    assert_eq!(tree.get("strip"), Some(&text("no break")));
    assert_eq!(tree.get("keep"), Some(&text("breaks\n\n")));
    assert_eq!(tree.get("folded"), Some(&text("one two\nthree\n")));
    assert_eq!(tree.get("after"), Some(&text("x")));
}

#[test]
fn document_markers_and_empty_documents() {
    assert_eq!(
        parse(&["---", "a: 1", "...", "ignored: true"]),
        Ok(Some(map(vec![("a", Node::Int(1))])))
    );
    assert_eq!(parse(&[""]), Ok(None));
    assert_eq!(parse(&["# only a comment", "", "   "]), Ok(None));
    assert_eq!(parse(&["scalar"]), Ok(Some(text("scalar"))));
    assert_eq!(
        parse(&["- 1", "- 2"]),
        Ok(Some(list(vec![Node::Int(1), Node::Int(2)])))
    );
    assert_eq!(
        parse(&["[a, b]"]),
        Ok(Some(list(vec![text("a"), text("b")])))
    );
}

#[test]
fn what_is_not_supported_fails_with_its_line() {
    for yaml in [
        "a: &anchor 1",
        "a: *alias",
        "a: !!str 1",
        "? complex",
        "%YAML 1.2",
        "a: 1\n---\nb: 2",
        "a: |2\n  x",
        "a: 1\n\tb: 2",
        "a: 1\n  b: 2",
        "a:\n  b: 1\n c: 2",
        "a: 1\na: 2",
        "a: 'open",
        "a: \"open",
        "a: [1, 2",
        "a: {b: 1",
        "a: b: c",
        "a: |x",
        "plain\n  continued",
        "a: \"\\q\"",
        "{a: 1, a: 2}",
        "a: [1, , 2]",
        "- a\nb: 1",
    ] {
        let error = Pipeline::tree(&*emitter(yaml)).expect_err(yaml);
        assert!(
            error.message().chars().any(|c| c.is_ascii_digit()),
            "{yaml:?}: {}",
            error.message()
        );
    }
}

#[test]
fn what_is_written_reads_back_the_same() {
    let nested = map(vec![
        ("null", Node::Null),
        ("bool", Node::Bool(true)),
        ("int", Node::Int(7)),
        ("double", Node::Float(2.5)),
        ("nan", Node::Float(f64::NAN)),
        ("plain", text("jdbc:h2:file:./x;A=B")),
        ("accented", text("Família ok")),
        ("looks like number", text("8080")),
        ("looks like bool", text("true")),
        ("colon", text("a: b")),
        ("hash", text("a #b")),
        ("indicator", text("- x")),
        ("blank ends", text(" x ")),
        ("newline", text("a\nb\t\"c\"\\")),
        ("empty", text("")),
        ("emptyList", list(vec![])),
        ("emptyMap", map(vec![])),
        ("8080", text("numeric key")),
    ]);
    let items = list(vec![
        Node::Int(1),
        text("a"),
        map(vec![
            ("k", text("v")),
            ("inner", list(vec![text("x"), text("y")])),
        ]),
        list(vec![Node::Int(1), list(vec![Node::Int(2), Node::Int(3)])]),
        map(vec![]),
    ]);
    let tree = map(vec![
        ("root", nested.clone()),
        ("list", items.clone()),
        ("top: key", text("quoted key")),
    ]);

    let yaml = write_tree(&tree);
    let back = Pipeline::tree(&*emitter(&yaml)).unwrap().unwrap();

    assert_eq!(back.get("list"), Some(&items), "{yaml}");
    assert_eq!(back.get("top: key"), Some(&text("quoted key")), "{yaml}");
    let (Some(Node::Map(read)), Node::Map(written)) = (back.get("root"), &nested) else {
        panic!("{yaml}");
    };
    for (key, value) in written.iter() {
        match value {
            Node::Float(nan) if nan.is_nan() => {
                assert!(
                    matches!(read.get(key), Some(Node::Float(back)) if back.is_nan()),
                    "{key}"
                );
            }
            other => assert_eq!(read.get(key), Some(other), "{key}\n{yaml}"),
        }
    }
    assert_eq!(
        read.keys().collect::<Vec<_>>(),
        written.keys().collect::<Vec<_>>()
    );
}

#[test]
fn scalars_and_empty_collections_at_the_root_are_written_alone() {
    assert_eq!(write_tree(&Node::Null), "null\n");
    assert_eq!(write_tree(&map(vec![])), "{}\n");
    assert_eq!(write_tree(&list(vec![])), "[]\n");
    assert_eq!(
        write_tree(&list(vec![Node::Int(1), text("a")])),
        "- 1\n- a\n"
    );
    assert_eq!(
        write_tree(&map(vec![("a", map(vec![("b", Node::Int(1))]))])),
        "a:\n  b: 1\n"
    );
}
