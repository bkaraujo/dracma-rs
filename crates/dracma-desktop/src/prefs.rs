//! Configuração local do usuário: um único arquivo `config.yaml` em `$XDG_CONFIG_HOME/dracma` (ou `~/.config/dracma`).
//!
//! Guarda o que faz o app abrir como foi deixado: tema, fontes, última tela, mês, tamanho da janela, grupos abertos.
//! Os grupos são mapas YAML aninhados (`ui.theme`, `ui.font.panels`, `window.width`…), lidos e escritos com
//! `br_commons::lang::yaml`; no código as chaves são caminhos com ponto e cada valor ocupa uma linha. Os arquivos de versões anteriores (os soltos
//! `theme`, `font`… e o `config.conf`) são absorvidos por [`migrate`] na abertura e apagados: depois disso só existe o
//! `config.yaml`.

use br_commons::lang::yaml;
use br_commons::serializer::{Map, Node, Serializer};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

/// Nome do arquivo de configuração.
const FILE: &str = "config.yaml";
/// O formato anterior (`chave=valor`), só para migrar.
const OLD_FILE: &str = "config.conf";

/// `$XDG_CONFIG_HOME/dracma` ou `~/.config/dracma`.
fn folder() -> Option<PathBuf> {
    let base = env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))?;
    Some(base.join("dracma"))
}

/// A árvore do `config.yaml` de `folder` (lido por `lang::yaml`); mapa vazio se faltar ou não ler.
fn load(folder: &Path) -> Map {
    match yaml::from_path(Some(&folder.join(FILE))).node() {
        Node::Map(map) => map.clone(),
        _ => Map::new(),
    }
}

/// Um inteiro puro vira número (sem aspas no arquivo); o resto, texto.
fn scalar(value: &str) -> Node {
    match value.parse::<i64>() {
        Ok(number) if number.to_string() == value => Node::Int(number),
        _ => Node::Text(value.to_owned()),
    }
}

/// O escalar de `map` em `path` (`ui.font.panels`: um mapa por parte).
fn get(map: &Map, path: &str) -> Option<String> {
    let (first, rest) = match path.split_once('.') {
        Some((first, rest)) => (first, Some(rest)),
        None => (path, None),
    };
    match (map.get(first)?, rest) {
        (Node::Map(inner), Some(rest)) => get(inner, rest),
        (node, None) => node.scalar_text(),
        _ => None,
    }
}

/// Põe `value` em `map` no caminho `path`, criando os mapas intermediários; o resto da árvore (inclusive chaves que
/// este módulo não conhece, como as do `logger`) fica como está.
fn put(map: &mut Map, path: &str, value: &str) {
    match path.split_once('.') {
        None => {
            map.insert(path, scalar(value));
        }
        Some((first, rest)) => {
            let node = map.entry_mut(first, || Node::Map(Map::new()));
            if !matches!(node, Node::Map(_)) {
                *node = Node::Map(Map::new());
            }
            if let Node::Map(inner) = node {
                put(inner, rest, value);
            }
        }
    }
}

/// Grava a árvore em `folder/config.yaml` com `lang::yaml`.
fn save(folder: &Path, tree: Map) {
    let _ = fs::create_dir_all(folder);
    yaml::save_to(&*yaml::from_map(tree), &folder.join(FILE));
}

/// O caminho atual de uma chave dos formatos anteriores (planos): `theme` → `ui.theme`.
fn renamed(old: &str) -> &str {
    match old {
        "theme" => "ui.theme",
        "font" => "ui.font.panels",
        "font_sidebar" => "ui.font.sidebar",
        "window_width" => "window.width",
        "window_height" => "window.height",
        "window_maximized" => "window.maximized",
        other => other,
    }
}

/// O formato `chave=valor` anterior.
fn parse_old(content: &str) -> Vec<(String, String)> {
    content
        .lines()
        .filter(|line| !line.trim().is_empty() && !line.trim_start().starts_with('#'))
        .filter_map(|line| line.split_once('='))
        .map(|(key, value)| (key.trim().to_owned(), value.trim().to_owned()))
        .collect()
}

/// Os arquivos soltos de versões anteriores, um valor por arquivo.
const LEGACY: [&str; 4] = ["theme", "font", "font_sidebar", "tree-open"];

/// Passa os arquivos antigos de `folder` para o `config.yaml` (sem sobrescrever chave já presente) e os apaga.
fn migrate_in(folder: &Path) {
    let mut tree = load(folder);
    let mut moved = false;
    let absorb = |tree: &mut Map, key: &str, value: &str| {
        let path = renamed(key);
        if !value.is_empty() && get(tree, path).is_none() {
            put(tree, path, value);
        }
    };
    if let Ok(content) = fs::read_to_string(folder.join(OLD_FILE)) {
        for (key, value) in parse_old(&content) {
            absorb(&mut tree, &key, &value);
        }
        moved = true;
        let _ = fs::remove_file(folder.join(OLD_FILE));
    }
    for name in LEGACY {
        let path = folder.join(name);
        let Ok(content) = fs::read_to_string(&path) else {
            continue;
        };
        absorb(&mut tree, name, &content.trim().replace(['\n', '\r'], ","));
        moved = true;
        let _ = fs::remove_file(&path);
    }
    if moved {
        save(folder, tree);
    }
}

/// Junta os arquivos antigos no `config.yaml`. Chamar uma vez, na abertura.
pub fn migrate() {
    if let Some(folder) = folder() {
        migrate_in(&folder);
    }
}

/// O valor guardado em `path` (ex.: `ui.theme`), se houver.
pub fn read(path: &str) -> Option<String> {
    get(&load(&folder()?), path)
}

/// Guarda `value` (uma linha) em `path`; falha de disco não é motivo para incomodar o usuário.
pub fn write(path: &str, value: &str) {
    let Some(folder) = folder() else { return };
    let mut tree = load(&folder);
    let value = value.replace(['\n', '\r'], ",");
    if get(&tree, path).as_deref() != Some(value.as_str()) {
        put(&mut tree, path, &value);
        save(&folder, tree);
    }
}

/// O nível de log do arquivo: `logger.level` (global) e as demais chaves de `logger` como níveis por pacote
/// (`br.commons: ERROR`).
pub fn log_levels() -> (Option<String>, Vec<(String, String)>) {
    let Some(folder) = folder() else {
        return (None, Vec::new());
    };
    let tree = load(&folder);
    let Some(Node::Map(logger)) = tree.get("logger") else {
        return (None, Vec::new());
    };
    let global = logger.get("level").and_then(Node::scalar_text);
    let packages = logger
        .iter()
        .filter(|(key, _)| *key != "level")
        .filter_map(|(key, node)| Some((key.to_owned(), node.scalar_text()?)))
        .collect();
    (global, packages)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let dir = env::temp_dir().join(format!("dracma-prefs-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn got(dir: &Path, path: &str) -> Option<String> {
        get(&load(dir), path)
    }

    #[test]
    fn put_get_round_trip_keeps_unknown_keys_and_order() {
        let dir = temp("round");
        fs::write(
            dir.join(FILE),
            "logger:\n  level: info\n  br.commons: ERROR\nui:\n  theme: dark\n  font: \n    panels: 18\n    sidebar: 15\nscreen: statement\n",
        )
        .unwrap();
        let mut tree = load(&dir);
        put(&mut tree, "ui.font.panels", "20");
        put(&mut tree, "period", "2026-10");
        save(&dir, tree);
        assert_eq!(got(&dir, "ui.font.panels").as_deref(), Some("20"));
        assert_eq!(got(&dir, "ui.font.sidebar").as_deref(), Some("15"));
        assert_eq!(got(&dir, "ui.theme").as_deref(), Some("dark"));
        assert_eq!(got(&dir, "screen").as_deref(), Some("statement"));
        assert_eq!(got(&dir, "period").as_deref(), Some("2026-10"));
        let text = fs::read_to_string(dir.join(FILE)).unwrap();
        assert!(
            text.contains("br.commons: ERROR"),
            "chave com ponto preservada: {text}"
        );
        assert!(
            text.find("logger").unwrap() < text.find("ui:").unwrap(),
            "ordem mantida: {text}"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn missing_file_is_empty() {
        assert!(load(&temp("missing")).is_empty());
    }

    #[test]
    fn migrates_old_files_into_the_nested_yaml() {
        let dir = temp("migrate");
        fs::write(dir.join("theme"), "dark").unwrap();
        fs::write(dir.join("tree-open"), "a\nb\n").unwrap();
        fs::write(dir.join(OLD_FILE), "theme=light\nscreen=budget\nfont=18\n").unwrap();
        migrate_in(&dir);
        assert_eq!(got(&dir, "ui.theme").as_deref(), Some("light"));
        assert_eq!(got(&dir, "ui.font.panels").as_deref(), Some("18"));
        assert_eq!(got(&dir, "tree-open").as_deref(), Some("a,b"));
        assert_eq!(got(&dir, "screen").as_deref(), Some("budget"));
        assert!(!dir.join("theme").exists() && !dir.join(OLD_FILE).exists());
        let _ = fs::remove_dir_all(&dir);
    }
}
