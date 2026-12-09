//! Testes do serializador independentes de formato: documento, sobreposição, construtor, eventos e binding.

use super::testing::{TempDir, config, map, text};
use super::*;
use crate::{json_enum, json_record};
use std::sync::Mutex;

mod document {
    use super::*;

    #[test]
    fn same_value_comes_from_the_cache() {
        let doc = config(vec![("db", map(vec![("host", text("x"))]))]);
        let (first, second) = (doc.subtree("db"), doc.subtree("db"));
        assert!(Arc::ptr_eq(&first.unwrap(), &second.unwrap()));
        assert!(doc.list("none").is_empty());
        assert!(doc.subtree("none").is_none());
    }

    #[test]
    fn same_text_gives_the_same_document_inside_the_window() {
        struct Echo;
        impl Format for Echo {
            fn name(&self) -> &'static str {
                "echo"
            }
            fn policy(&self) -> Policy {
                Policy::Wire
            }
            fn repeated(&self) -> Repeated {
                Repeated::Replace
            }
            fn emitter(&self, text: &str) -> Box<dyn Emitter> {
                let text = text.to_owned();
                Box::new(move |processor: &mut dyn Processor| {
                    processor.start_map();
                    processor.key("echo");
                    processor.scalar(&Node::Text(text.clone()));
                    processor.end_map();
                    Ok(())
                })
            }
            fn printer(&self) -> Box<dyn Printer> {
                unreachable!("not used")
            }
        }
        let (first, second) = (
            Echo.read_text("same").unwrap(),
            Echo.read_text("same").unwrap(),
        );
        assert!(Arc::ptr_eq(&first, &second));
        assert_eq!(first.as_string("echo").as_deref(), Some("same"));
    }

    #[test]
    fn reads_keys_scalars_and_defaults() {
        let doc = config(vec![
            (
                "server",
                map(vec![
                    ("port", Node::Int(8080)),
                    ("debug", Node::Bool(true)),
                    ("ratio", Node::Float(0.5)),
                    ("tags", Node::List(vec![text("a"), text("b")])),
                ]),
            ),
            ("kind", text("  CREDIT ")),
            ("empty", Node::Null),
        ]);
        assert!(doc.contains("server.port"));
        assert!(doc.contains("server.tags.1"));
        assert!(doc.contains("empty"));
        assert!(!doc.contains("server.none"));
        assert_eq!(doc.as_int("server.port"), Some(8080));
        assert_eq!(doc.as_long("server.port"), Some(8080));
        assert_eq!(doc.as_boolean("server.debug"), Some(true));
        assert_eq!(doc.as_double("server.ratio"), Some(0.5));
        assert_eq!(doc.as_string("server.tags.1").as_deref(), Some("b"));
        assert_eq!(doc.as_int_or("server.missing", 7), 7);
        assert_eq!(doc.as_string("kind").as_deref(), Some("CREDIT"));
        assert_eq!(doc.as_string("empty"), None);
        assert_eq!(doc.as_string("server.tags.9"), None);
    }

    #[test]
    fn configuration_trims_and_wire_keeps_the_text() {
        let tree = map(vec![("name", text("  Alice  "))]);
        let config = Document::new(tree.clone(), None, Policy::Config);
        let wire = Document::new(tree, None, Policy::Wire);
        assert_eq!(config.as_string("name").as_deref(), Some("Alice"));
        assert_eq!(wire.as_string("name").as_deref(), Some("  Alice  "));
    }

    #[test]
    fn text_that_is_not_a_number_reads_as_none() {
        let doc = config(vec![("port", text("abc")), ("ok", text("8080"))]);
        assert_eq!(doc.as_int("port"), None);
        assert_eq!(doc.as_int("ok"), Some(8080));
    }

    #[test]
    fn subtree_of_a_list_is_wrapped_under_its_name() {
        let doc = config(vec![(
            "server",
            map(vec![("tags", Node::List(vec![text("a")]))]),
        )]);
        let sub = doc.subtree("server.tags").unwrap();
        assert_eq!(sub.as_string("tags.0").as_deref(), Some("a"));
        assert_eq!(doc.list("server.tags").len(), 1);
    }

    #[test]
    fn root_that_is_a_list_has_no_keys() {
        let doc = Document::new(Node::List(vec![Node::Int(1)]), None, Policy::Wire);
        assert!(!doc.is_empty());
        assert!(!doc.contains("0"));
        assert!(doc.keys().is_empty());
        assert!(Document::new(Node::Null, None, Policy::Wire).is_empty());
        assert!(Document::new(Node::List(vec![]), None, Policy::Wire).is_empty());
    }

    #[test]
    fn text_lists_and_tuples() {
        let doc = config(vec![
            ("ports", text("1, 2,3")),
            (
                "props",
                Node::List(vec![
                    map(vec![("name", text("a")), ("value", text("1"))]),
                    map(vec![("name", text("a")), ("value", text("2"))]),
                    map(vec![("name", text("b"))]),
                    map(vec![("name", text("c")), ("value", text("3"))]),
                ]),
            ),
        ]);
        assert_eq!(doc.as_ints("ports"), Ok(vec![1, 2, 3]));
        assert!(doc.as_ints("none").is_err());
        assert_eq!(
            doc.as_tuples("props"),
            vec![Tuple::new("a", "1"), Tuple::new("c", "3")]
        );
    }

    #[test]
    fn as_enum_reads_the_name() {
        let doc = config(vec![("level", text("DEBUG")), ("bad", text("NOPE"))]);
        let parse = |name: &str| (name == "DEBUG").then_some(1);
        assert_eq!(doc.as_enum("level", parse), Some(1));
        assert_eq!(doc.as_enum("bad", parse), None);
        assert_eq!(doc.as_enum("none", parse), None);
    }

    #[test]
    fn folder_comes_from_the_source() {
        let doc = Document::new(
            Node::Null,
            Some(PathBuf::from("/a/b/app.yaml")),
            Policy::Config,
        );
        assert_eq!(doc.folder(), Some(PathBuf::from("/a/b")));
        assert_eq!(config(vec![]).folder(), None);
    }

    #[test]
    fn a_map_lists_its_keys_in_order_and_a_dotted_key_is_one_key() {
        let doc = config(vec![(
            "logging",
            map(vec![
                ("level", text("info")),
                ("br.commons", text("debug")),
                ("br.x.y", text("warn")),
            ]),
        )]);
        let logging = doc.subtree("logging").unwrap();
        assert_eq!(logging.keys(), ["level", "br.commons", "br.x.y"]);
        assert_eq!(logging.as_string("br.commons").as_deref(), Some("debug"));
        assert!(config(vec![]).keys().is_empty());
    }
}

mod overlay {
    use super::*;

    #[test]
    fn overrides_win_and_are_trimmed_and_asked_every_time() {
        let base = config(vec![("level", text("INFO")), ("ports", text("1, 2"))]);
        let value = Arc::new(Mutex::new(Some(" DEBUG ".to_owned())));
        let source = Arc::clone(&value);
        let overlay = super::super::overlay(Arc::clone(&base), move |key| {
            if key == "level" {
                source.lock().unwrap().clone()
            } else {
                None
            }
        });
        assert_eq!(overlay.as_string("level").as_deref(), Some("DEBUG"));
        assert_eq!(base.as_string("level").as_deref(), Some("INFO"));
        assert_eq!(overlay.as_string("ports").as_deref(), Some("1, 2"));
        *value.lock().unwrap() = None;
        assert_eq!(overlay.as_string("level").as_deref(), Some("INFO"));
    }

    #[test]
    fn text_lists_follow_the_overrides() {
        let base = config(vec![("ports", text("1, 2"))]);
        let overlay = super::super::overlay(Arc::clone(&base), |key| {
            (key == "ports").then(|| "7, 8, 9".to_owned())
        });
        assert_eq!(overlay.as_ints("ports"), Ok(vec![7, 8, 9]));
        assert_eq!(base.as_ints("ports"), Ok(vec![1, 2]));
        assert!(overlay.contains("ports"));
    }

    #[test]
    fn structure_and_keys_go_to_the_base() {
        let base = config(vec![("a", text("1"))]);
        let overlay = super::super::overlay(base, |_| None);
        assert_eq!(overlay.keys(), ["a"]);
        assert!(!overlay.is_empty());
        #[derive(Debug, PartialEq)]
        struct A {
            a: String,
        }
        json_record!(A { a });
        assert_eq!(overlay.as_type::<A>(), Ok(A { a: "1".into() }));
    }

    #[test]
    fn an_override_that_is_not_a_number_reads_as_none() {
        let base = config(vec![("port", Node::Int(1))]);
        let overlay = super::super::overlay(base, |_| Some("abc".to_owned()));
        assert_eq!(overlay.as_int("port"), None);
    }
}

mod builder {
    use super::*;

    #[test]
    fn put_top_level_and_nested_keys() {
        let doc = builder()
            .put("name", "Bob")
            .put("server.port", "9090")
            .build();
        assert_eq!(doc.as_string("name").as_deref(), Some("Bob"));
        assert_eq!(doc.as_int("server.port"), Some(9090));
    }

    #[test]
    fn append_key_value_and_entries() {
        let doc = builder()
            .append("env", "production")
            .append_entries(&[Entry::new("host", "localhost")])
            .append_items(
                "users",
                &[Entry::new("name", "ana"), Entry::new("name", "bia")],
            )
            .append_item("users", "name", "caio")
            .build();
        assert_eq!(doc.as_string("env").as_deref(), Some("production"));
        assert_eq!(doc.as_string("host").as_deref(), Some("localhost"));
        assert_eq!(doc.list("users").len(), 3);
        assert_eq!(doc.as_string("users.2.name").as_deref(), Some("caio"));
    }

    #[test]
    fn append_into_a_nested_list() {
        let doc = builder()
            .append_item("a.b.items", "n", 1)
            .append_item("a.b.items", "n", 2)
            .build();
        assert_eq!(doc.as_int("a.b.items.1.n"), Some(2));
    }

    #[test]
    fn clear_removes_all_data() {
        assert!(builder().put("key", "value").clear().build().is_empty());
    }

    #[test]
    fn editing_keeps_the_original() {
        let original = config(vec![("port", Node::Int(8080))]);
        let edited = edit(&*original).put("port", 9090).put("host", "x").build();
        assert_eq!(original.as_int("port"), Some(8080));
        assert_eq!(original.as_string("host"), None);
        assert_eq!(edited.as_int("port"), Some(9090));
    }

    #[test]
    fn a_builder_can_build_again_and_keeps_source_and_policy() {
        let base = Document::new(
            Node::Map(Map::new()),
            Some(PathBuf::from("/x/app.xml")),
            Policy::Wire,
        );
        let mut builder = edit(&base);
        let first = builder.put("a", 1).build();
        let second = builder.put("b", 2).build();
        assert!(!first.contains("b"));
        assert!(second.contains("b"));
        assert_eq!(second.source(), Some(Path::new("/x/app.xml")));
        assert_eq!(second.policy(), Policy::Wire);
    }

    #[test]
    fn put_through_a_list_appends_a_map() {
        let doc = builder()
            .append_item("users", "name", "ana")
            .put("users.x.age", 3)
            .build();
        assert_eq!(doc.list("users").len(), 2);
    }

    #[test]
    fn entry_stores_key_and_value() {
        let entry = Entry::new("myKey", "myValue");
        assert_eq!(entry.key, "myKey");
        assert_eq!(entry.value, text("myValue"));
        assert_eq!(entry, Entry::new("myKey", "myValue"));
        assert_ne!(Entry::new("k1", "v"), Entry::new("k2", "v"));
        assert_eq!(
            Entry::new("port", 8080).to_map().get("port"),
            Some(&Node::Int(8080))
        );
        assert_eq!(Entry::new("host", "localhost").to_map().len(), 1);
    }
}

mod events {
    use super::*;

    #[derive(Default)]
    struct Recorder(Vec<String>);

    impl Processor for Recorder {
        fn start_map(&mut self) {
            self.0.push("{".into());
        }
        fn key(&mut self, name: &str) {
            self.0.push(format!("{name}:"));
        }
        fn end_map(&mut self) {
            self.0.push("}".into());
        }
        fn start_list(&mut self) {
            self.0.push("[".into());
        }
        fn end_list(&mut self) {
            self.0.push("]".into());
        }
        fn scalar(&mut self, value: &Node) {
            self.0
                .push(value.scalar_text().unwrap_or_else(|| "null".into()));
        }
    }

    struct Point {
        x: i32,
        label: Option<String>,
        colors: Vec<String>,
    }
    json_record!(Point { x, label, colors });

    fn events(value: &Node) -> Vec<String> {
        Pipeline::run(&NodeEmitter(value), Recorder::default())
            .unwrap()
            .0
    }

    #[test]
    fn a_value_is_sent_as_the_events_of_its_structure() {
        let point = Point {
            x: 2,
            label: None,
            colors: vec!["RED".into()],
        };
        let value = map(vec![
            ("1", point.to_json()),
            (
                "array",
                Node::List(vec![Node::Bool(true), Node::Float(1.5)]),
            ),
        ]);
        assert_eq!(
            events(&value),
            [
                "{", "1:", "{", "x:", "2", "label:", "null", "colors:", "[", "RED", "]", "}",
                "array:", "[", "true", "1.5", "]", "}"
            ]
        );
        assert_eq!(events(&Node::Null), ["null"]);
        assert_eq!(events(&Node::List(vec![])), ["[", "]"]);
    }

    #[test]
    fn the_tree_keeps_the_order_and_empty_is_none() {
        let value = map(vec![(
            "only",
            Node::List(vec![Node::Int(1), map(vec![("k", text("v"))])]),
        )]);
        assert_eq!(Pipeline::tree(&NodeEmitter(&value)), Ok(Some(value)));
        assert_eq!(Pipeline::tree(&|_: &mut dyn Processor| Ok(())), Ok(None));
    }

    fn repeated(processor: &mut dyn Processor) -> Result<()> {
        processor.start_map();
        for value in ["a", "b", "c"] {
            processor.key("item");
            processor.scalar(&text(value));
        }
        processor.key("one");
        processor.scalar(&text("x"));
        processor.end_map();
        Ok(())
    }

    #[test]
    fn a_repeated_key_replaces_or_gathers() {
        assert_eq!(
            Pipeline::tree(&repeated),
            Ok(Some(map(vec![("item", text("c")), ("one", text("x"))])))
        );
        assert_eq!(
            Pipeline::tree_with(&repeated, Repeated::Collect),
            Ok(Some(map(vec![
                ("item", Node::List(vec![text("a"), text("b"), text("c")])),
                ("one", text("x")),
            ])))
        );
    }

    #[test]
    fn events_out_of_order_are_a_fault_of_the_emitter() {
        let faults: Vec<fn(&mut dyn Processor)> = vec![
            |p| p.key("x"),
            |p| {
                p.start_map();
                p.scalar(&text("value without key"));
            },
            |p| {
                p.start_map();
                p.key("pending");
                p.end_map();
            },
            |p| {
                p.start_list();
                p.end_map();
            },
            |p| {
                p.scalar(&Node::Int(1));
                p.scalar(&Node::Int(2));
            },
            |p| p.start_list(),
        ];
        for fault in faults {
            let result = Pipeline::tree(&move |p: &mut dyn Processor| {
                fault(p);
                Ok(())
            });
            assert_eq!(result.unwrap_err().kind(), ErrorKind::State);
        }
    }
}

mod bind {
    use super::*;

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
        note: Option<String>,
    }
    json_record!(Entry {
        id,
        description,
        kind,
        cents,
        note
    });

    fn entry() -> Entry {
        Entry {
            id: "1".into(),
            description: "PADARIA".into(),
            kind: Kind::Debit,
            cents: 1250,
            note: None,
        }
    }

    #[test]
    fn a_record_goes_to_the_tree_and_back() {
        let node = entry().to_json();
        assert_eq!(
            node,
            map(vec![
                ("id", text("1")),
                ("description", text("PADARIA")),
                ("kind", text("DEBIT")),
                ("cents", Node::Int(1250)),
                ("note", Node::Null),
            ])
        );
        assert_eq!(Entry::from_json(&node), Ok(entry()));
    }

    #[test]
    fn records_bind_from_a_document_and_a_top_level_list() {
        let doc = Document::new(
            Node::List(vec![entry().to_json(), entry().to_json()]),
            None,
            Policy::Wire,
        );
        assert_eq!(doc.as_list_of::<Entry>(), Ok(vec![entry(), entry()]));
        let one = Document::new(entry().to_json(), None, Policy::Wire);
        assert_eq!(one.as_type::<Entry>(), Ok(entry()));
        assert!(one.as_list_of::<Entry>().unwrap().is_empty());
    }

    #[test]
    fn scalars_coerce_from_text() {
        let node = map(vec![
            ("id", Node::Int(7)),
            ("description", text("d")),
            ("kind", text("CREDIT")),
            ("cents", text("12")),
        ]);
        let bound = Entry::from_json(&node).unwrap();
        assert_eq!(
            (bound.id.as_str(), bound.kind, bound.cents),
            ("7", Kind::Credit, 12)
        );
    }

    #[test]
    fn what_cannot_bind_is_an_error() {
        assert_eq!(
            Entry::from_json(&Node::Null).unwrap_err().kind(),
            ErrorKind::Invalid
        );
        assert!(Entry::from_json(&text("x")).is_err());
        let missing = map(vec![("id", text("1"))]);
        assert!(Entry::from_json(&missing).is_err());
        let wrong = map(vec![
            ("id", text("1")),
            ("description", text("d")),
            ("kind", text("NOPE")),
            ("cents", text("1")),
        ]);
        assert!(Entry::from_json(&wrong).is_err());
        assert!(i32::from_json(&text("abc")).is_err());
        assert!(<Vec<i32>>::from_json(&Node::Int(1)).is_err());
    }

    #[test]
    fn collections_and_options_bind() {
        let node = vec![Some(1_i64), None].to_json();
        assert_eq!(node, Node::List(vec![Node::Int(1), Node::Null]));
        assert_eq!(
            <Vec<Option<i64>>>::from_json(&node),
            Ok(vec![Some(1), None])
        );
        let mut tree = std::collections::BTreeMap::new();
        tree.insert("a".to_owned(), 1_u64);
        assert_eq!(
            <std::collections::BTreeMap<String, u64>>::from_json(&tree.to_json()),
            Ok(tree)
        );
        assert_eq!(u64::MAX.to_json(), Node::Big(u64::MAX.to_string()));
    }
}

#[test]
fn the_cache_forgets_a_source_after_it_is_invalidated() {
    let dir = TempDir::new();
    let path = dir.join("none.txt");
    let source = cache::Source::path(&path);
    let first = cache::cached(source.clone(), || {
        Ok::<_, ()>(Arc::new(Document::empty(None, Policy::Wire)))
    })
    .unwrap();
    let again = cache::cached(source.clone(), || {
        Ok::<_, ()>(Arc::new(Document::empty(None, Policy::Wire)))
    })
    .unwrap();
    assert!(Arc::ptr_eq(&first, &again));
    cache::invalidate(&source);
    let other = cache::cached(source, || {
        Ok::<_, ()>(Arc::new(Document::empty(None, Policy::Wire)))
    })
    .unwrap();
    assert!(!Arc::ptr_eq(&first, &other));
    assert!(dir.path().exists());
}
