//! Cada formato se liga aos mesmos eventos: o emissor de um no impressor de outro converte sem árvore no meio.

use super::{json, xml, yaml};
use crate::serializer::{Pipeline, Printer};

const YAML: &str = "name: dracma
ports:
  - 80
  - 443
db:
  url: \"jdbc:h2:mem:x\"
  pool: {min: 1, max: 5}
empty: []
";

fn convert(emitter: &dyn crate::serializer::Emitter, printer: Box<dyn Printer>) -> String {
    Pipeline::print(emitter, printer).unwrap()
}

#[test]
fn yaml_becomes_json_and_back() {
    let json = convert(&*yaml::emitter(YAML), json::printer(true));

    assert_eq!(
        json,
        r#"{
  "name": "dracma",
  "ports": [
    80,
    443
  ],
  "db": {
    "url": "jdbc:h2:mem:x",
    "pool": {
      "min": 1,
      "max": 5
    }
  },
  "empty": []
}"#
    );
    assert_eq!(
        convert(&*json::emitter(&json), yaml::printer()),
        "name: dracma
ports:
  - 80
  - 443
db:
  url: jdbc:h2:mem:x
  pool:
    min: 1
    max: 5
empty: []
"
    );
}

#[test]
fn json_becomes_xml_and_xml_comes_back_through_the_tree() {
    let xml = convert(
        &*json::emitter(r#"{"user": {"name": "ana", "roles": ["a", "b"]}}"#),
        xml::printer("doc"),
    );

    assert_eq!(
        xml,
        "<doc><user><name>ana</name><roles>a</roles><roles>b</roles></user></doc>"
    );
    // Irmãos repetidos se juntam em lista só na árvore: os eventos do XML mandam a chave de novo.
    assert_eq!(
        json::write(&*xml::from_text(&xml).unwrap()).unwrap(),
        r#"{"user":{"name":"ana","roles":["a","b"]}}"#
    );
}

#[test]
fn xml_events_keep_repeated_siblings_as_repeated_keys() {
    let json = convert(
        &*xml::emitter("<doc><roles>a</roles><roles>b</roles></doc>"),
        json::printer(false),
    );
    assert_eq!(json, r#"{"roles":"a","roles":"b"}"#);
}

#[test]
fn a_printer_that_refuses_an_event_reports_it() {
    let result = Pipeline::print(&*json::emitter(r#"{"1st": 1}"#), xml::printer("doc"));
    assert!(result.is_err());
}
