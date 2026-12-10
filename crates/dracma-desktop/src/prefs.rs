//! Preferências locais: as chaves `dracma.client.*` do `application.yaml` (o mesmo arquivo do servidor).
//!
//! Guarda o que faz o app abrir como foi deixado: tema, fontes, última tela, mês, tamanho da janela, grupos abertos e os
//! filtros dos relatórios. As chaves são caminhos com ponto relativos a `dracma.client` (`ui.font.panels`,
//! `screen.net-worth.open`). A leitura usa `br_commons::lang::yaml`; a gravação troca só a linha da chave (ou a
//! acrescenta ao fim do grupo), para o resto do arquivo (comentários, ordem, `dracma.server`) ficar como está.
//!
//! O arquivo é o de [`init`] (`--config`, `DRACMA_CONFIG` ou `./application.yaml`). Quem vinha do antigo
//! `~/.config/dracma/config.yaml` tem os valores copiados uma vez por [`migrate`]; o antigo não é apagado.

use br_commons::lang::yaml;
use br_commons::serializer::{Map, Node, Serializer};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// O grupo das preferências no arquivo.
const ROOT: &str = "dracma.client";
/// O grupo do nível de log (o mesmo para todos os modos).
const LOGGER: &str = "dracma.logger";

static FILE: OnceLock<PathBuf> = OnceLock::new();

/// Define o arquivo das preferências. Só a primeira chamada vale.
pub fn init(file: &Path) {
    let _ = FILE.set(file.to_owned());
}

fn file() -> Option<&'static Path> {
    FILE.get().map(PathBuf::as_path)
}

/// O caminho absoluto do arquivo em uso, para mostrar na interface.
pub fn file_text() -> String {
    file().map_or_else(String::new, |file| {
        std::path::absolute(file)
            .unwrap_or_else(|_| file.to_owned())
            .display()
            .to_string()
    })
}

/// O texto do arquivo em uso, com os segredos mascarados, para mostrar na interface.
///
/// # Errors
/// Arquivo não definido ou que não se consegue ler.
pub fn file_content() -> Result<String, String> {
    let file = file().ok_or_else(|| "nenhum arquivo de configuração".to_owned())?;
    fs::read_to_string(file)
        .map(|text| mask_secrets(&text))
        .map_err(|error| error.to_string())
}

/// O que aparece no lugar de um segredo.
const MASK: &str = "••••••";
/// Trechos de chave que indicam segredo.
const SECRETS: [&str; 4] = ["password", "senha", "secret", "token"];

/// Troca por [`MASK`] tudo que vem depois de uma chave de segredo (inclusive em comentário, em `{...}`, na query de uma
/// URL ou num bloco `|`) e a senha de `://usuário:senha@`. Na dúvida, esconde a mais.
fn mask_secrets(text: &str) -> String {
    // Recuo da chave cujo valor continua nas linhas de baixo.
    let mut block: Option<usize> = None;
    let mut lines = Vec::new();
    for line in text.lines() {
        let indent = line.len() - line.trim_start().len();
        if let Some(key) = block {
            if line.trim().is_empty() {
                lines.push(String::new());
                continue;
            }
            if indent > key {
                lines.push(format!("{}{MASK}", " ".repeat(indent)));
                continue;
            }
            block = None;
        }
        let lower = line.to_ascii_lowercase();
        let value_start = SECRETS
            .iter()
            .filter_map(|word| lower.find(word))
            .min()
            .and_then(|at| line[at..].find([':', '=']).map(|offset| at + offset + 1));
        let Some(start) = value_start else {
            lines.push(mask_user_info(line));
            continue;
        };
        let value = line[start..].trim();
        if value.is_empty() || value.starts_with(['|', '>']) {
            block = Some(indent);
            lines.push(line.to_owned());
        } else {
            lines.push(format!("{} {MASK}", mask_user_info(&line[..start])));
        }
    }
    lines.join("\n")
}

/// A senha de `esquema://usuário:senha@servidor`.
fn mask_user_info(line: &str) -> String {
    let Some(authority) = line.find("://").map(|at| at + 3) else {
        return line.to_owned();
    };
    let end = line[authority..]
        .find(['/', '?', ' '])
        .map_or(line.len(), |offset| authority + offset);
    let Some(at) = line[authority..end].rfind('@').map(|o| authority + o) else {
        return line.to_owned();
    };
    match line[authority..at].find(':') {
        Some(colon) => format!("{}{MASK}{}", &line[..=authority + colon], &line[at..]),
        None => line.to_owned(),
    }
}

/// A árvore do arquivo; mapa vazio se faltar ou não ler.
fn load(file: &Path) -> Map {
    // Sem `yaml::from_path`: ele guarda o arquivo em cache e a leitura logo após uma gravação veria o texto velho.
    let Ok(text) = fs::read_to_string(file) else {
        return Map::new();
    };
    match yaml::from_text(&text).map(|document| document.node().clone()) {
        Ok(Node::Map(map)) => map,
        _ => Map::new(),
    }
}

/// O escalar de `map` em `path` (`dracma.client.ui.font.panels`: um mapa por parte).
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

/// O mapa em `path` (`dracma.logger`).
fn group<'a>(map: &'a Map, path: &str) -> Option<&'a Map> {
    let (first, rest) = match path.split_once('.') {
        Some((first, rest)) => (first, Some(rest)),
        None => (path, None),
    };
    match (map.get(first)?, rest) {
        (Node::Map(inner), Some(rest)) => group(inner, rest),
        (Node::Map(inner), None) => Some(inner),
        _ => None,
    }
}

/// O valor não vazio de `key` (relativa a `dracma.client`) em `file`.
fn read_in(file: &Path, key: &str) -> Option<String> {
    get(&load(file), &format!("{ROOT}.{key}")).filter(|value| !value.trim().is_empty())
}

/// O valor guardado em `key` (ex.: `ui.theme`), se houver.
pub fn read(key: &str) -> Option<String> {
    read_in(file()?, key)
}

/// Guarda `value` (uma linha) em `key`; falha de disco não é motivo para incomodar o usuário.
pub fn write(key: &str, value: &str) {
    let Some(file) = file() else { return };
    write_in(file, key, value);
}

fn write_in(file: &Path, key: &str, value: &str) {
    let value = value.replace(['\n', '\r'], ",");
    if read_in(file, key).as_deref() == Some(value.as_str()) {
        return;
    }
    let text = fs::read_to_string(file).unwrap_or_default();
    let full = format!("{ROOT}.{key}");
    let path: Vec<&str> = full.split('.').collect();
    let updated = set_in_text(&text, &path, &value);
    if let Some(parent) = file
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        let _ = fs::create_dir_all(parent);
    }
    // Grava num arquivo ao lado e renomeia: o servidor ou o usuário nunca leem o arquivo pela metade.
    let temporary = file.with_extension("yaml.tmp");
    if fs::write(&temporary, updated).is_ok() && fs::rename(&temporary, file).is_err() {
        let _ = fs::remove_file(&temporary);
    }
}

/// Os níveis de log do arquivo: `dracma.logger.level` (global) e as demais chaves de `dracma.logger` como níveis por
/// pacote (`br.commons: ERROR`).
pub fn log_levels() -> (Option<String>, Vec<(String, String)>) {
    let Some(file) = file() else {
        return (None, Vec::new());
    };
    let tree = load(file);
    let Some(logger) = group(&tree, LOGGER) else {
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

// ---------------------------------------------------------------------------------------------------------------
// Edição do texto: troca a linha da chave, sem reescrever o arquivo.

fn indent_of(line: &str) -> usize {
    line.len() - line.trim_start_matches(' ').len()
}

/// Linha com conteúdo (nem em branco, nem só comentário).
fn is_content(line: &str) -> bool {
    let trimmed = line.trim();
    !trimmed.is_empty() && !trimmed.starts_with('#')
}

/// O nome da chave de uma linha `chave: ...` (sem aspas).
fn key_of(line: &str) -> Option<&str> {
    let trimmed = line.trim_start_matches(' ');
    let (key, rest) = trimmed.split_once(':')?;
    (rest.is_empty() || rest.starts_with(' ')).then(|| key.trim_matches(['"', '\'']))
}

/// O valor como vai no arquivo: entre aspas quando um texto simples seria lido de outro jeito.
fn render(value: &str) -> String {
    let plain = !value.is_empty()
        && value.trim() == value
        && !value.starts_with([
            '-', '?', '!', '&', '*', '|', '>', '%', '@', '`', '#', '"', '\'', '[', ']', '{', '}',
        ])
        && !value.contains([',', '#', '"', '\\'])
        && !value.contains(": ")
        && !value.ends_with(':');
    if plain {
        value.to_owned()
    } else {
        format!("\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\""))
    }
}

/// O comentário no fim de uma linha de valor simples (` # ...`), para mantê-lo ao trocar o valor.
fn trailing_comment(rest: &str) -> &str {
    let value = rest.trim_start();
    if value.starts_with(['"', '\'']) {
        return "";
    }
    value.find(" #").map_or("", |at| &value[at..])
}

/// `text` com `value` em `path` (chaves aninhadas por indentação). Cria o que faltar; nada mais muda.
fn set_in_text(text: &str, path: &[&str], value: &str) -> String {
    let had_newline = text.ends_with('\n') || text.is_empty();
    let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
    // `range` é o bloco onde procurar a próxima chave; `parent` a indentação do pai (nenhum, na raiz).
    let (mut start, mut end, mut parent) = (0, lines.len(), None::<usize>);
    for (depth, key) in path.iter().enumerate() {
        let last = depth + 1 == path.len();
        let child_indent = lines[start..end]
            .iter()
            .find(|line| is_content(line))
            .map_or_else(
                || parent.map_or(0, |indent| indent + 2),
                |line| indent_of(line),
            );
        let found = (start..end).find(|&at| {
            is_content(&lines[at])
                && indent_of(&lines[at]) == child_indent
                && key_of(&lines[at]) == Some(*key)
        });
        let Some(at) = found else {
            // Insere o resto do caminho no fim do bloco do pai.
            let mut insert_at = start;
            for (offset, line) in lines[start..end].iter().enumerate() {
                if is_content(line) {
                    insert_at = start + offset + 1;
                }
            }
            let mut new = Vec::new();
            for (extra, name) in path[depth..].iter().enumerate() {
                let spaces = " ".repeat(child_indent + 2 * extra);
                if depth + extra + 1 == path.len() {
                    new.push(format!("{spaces}{name}: {}", render(value)));
                } else {
                    new.push(format!("{spaces}{name}:"));
                }
            }
            lines.splice(insert_at..insert_at, new);
            return finish(&lines, had_newline);
        };
        // O bloco filho: as linhas seguintes mais fundas que a da chave.
        let key_indent = indent_of(&lines[at]);
        let mut block_end = at + 1;
        while block_end < end
            && (!is_content(&lines[block_end]) || indent_of(&lines[block_end]) > key_indent)
        {
            block_end += 1;
        }
        // Comentários/linhas em branco no fim do bloco pertencem ao que vem depois.
        while block_end > at + 1 && !is_content(&lines[block_end - 1]) {
            block_end -= 1;
        }
        if last {
            let rest = lines[at].split_once(':').map_or("", |(_, rest)| rest);
            let comment = trailing_comment(rest).to_owned();
            lines[at] = format!(
                "{}{key}: {}{comment}",
                " ".repeat(key_indent),
                render(value)
            );
            lines.drain(at + 1..block_end);
            return finish(&lines, had_newline);
        }
        // Chave intermediária com valor na própria linha (ou nula): vira um grupo vazio.
        if !lines[at].trim_end().ends_with(':') {
            lines[at] = format!("{}{key}:", " ".repeat(key_indent));
        }
        (start, end, parent) = (at + 1, block_end, Some(key_indent));
    }
    finish(&lines, had_newline)
}

fn finish(lines: &[String], newline: bool) -> String {
    let mut text = lines.join("\n");
    if newline && !text.is_empty() {
        text.push('\n');
    }
    text
}

// ---------------------------------------------------------------------------------------------------------------
// Migração do `~/.config/dracma/config.yaml` anterior.

/// Preferência do arquivo antigo → chave nova.
const MOVED: [(&str, &str); 13] = [
    ("api.server", "api.server"),
    ("ui.theme", "ui.theme"),
    ("ui.font.panels", "ui.font.panels"),
    ("ui.font.sidebar", "ui.font.sidebar"),
    ("window.width", "window.width"),
    ("window.height", "window.height"),
    ("window.maximized", "window.maximized"),
    ("screen", "screen.current"),
    ("period", "period"),
    ("tree-open", "screen.accounts.open"),
    ("evolution-open", "screen.evolution.open"),
    ("net-worth-open", "screen.net-worth.open"),
    ("budget-open", "screen.budget.open"),
];

/// O `config.yaml` anterior: `$XDG_CONFIG_HOME/dracma` ou `~/.config/dracma`.
fn old_file() -> Option<PathBuf> {
    let base = env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))?;
    Some(base.join("dracma").join("config.yaml"))
}

/// Copia as preferências do `config.yaml` antigo para `dracma.client` do arquivo atual, uma vez: só quando o arquivo
/// atual ainda não tem nenhuma delas (fora `api.server`). O antigo fica como está. Chamar na abertura.
pub fn migrate() {
    if let (Some(old), Some(new)) = (old_file(), file()) {
        migrate_from(&old, new);
    }
}

fn migrate_from(old: &Path, new: &Path) {
    if !old.is_file() || new == old {
        return;
    }
    let already = MOVED
        .iter()
        .any(|(_, to)| *to != "api.server" && read_in(new, to).is_some());
    if already {
        return;
    }
    let old_tree = load(old);
    for (from, to) in MOVED {
        let value = get(&old_tree, from).filter(|value| !value.trim().is_empty());
        if let Some(value) = value.filter(|_| read_in(new, to).is_none()) {
            write_in(new, to, &value);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn secrets_are_hidden_and_the_rest_stays() {
        let text = "database:\n  user: dracma\n  password: abc123\n  # PASSWORD=velha\n  url: jdbc:x://h/b?password=zz\n  \
                    other: postgres://u:p4ss@host:5432/db\n  token: |\n    linha-secreta\n  pool: 3";
        assert_eq!(
            mask_secrets(text),
            "database:\n  user: dracma\n  password: ••••••\n  # PASSWORD= ••••••\n  url: jdbc:x://h/b?password= ••••••\n  \
             other: postgres://u:••••••@host:5432/db\n  token: |\n    ••••••\n  pool: 3"
        );
    }

    fn temp(name: &str) -> PathBuf {
        let dir = env::temp_dir().join(format!("dracma-prefs-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    const SAMPLE: &str = "dracma:\n  mode: client # server, standalone\n  logger:\n    level: info\n    br.commons: ERROR\n  server:\n    web:\n      port: 9000\n  client:\n    api:\n      server: http://localhost:9000 # onde\n    ui:\n      theme: dark\n      font:\n        panels: 16\n        sidebar: 12\n    period: 2027-04\n    screen:\n      current: import\n      evolution:\n        period: 2027-04\n        open: \"a,b\"\n";

    #[test]
    fn reads_the_client_group_only() {
        let dir = temp("read");
        let file = dir.join("application.yaml");
        fs::write(&file, SAMPLE).unwrap();
        assert_eq!(read_in(&file, "ui.theme").as_deref(), Some("dark"));
        assert_eq!(read_in(&file, "ui.font.panels").as_deref(), Some("16"));
        assert_eq!(
            read_in(&file, "screen.evolution.open").as_deref(),
            Some("a,b")
        );
        assert_eq!(
            read_in(&file, "api.server").as_deref(),
            Some("http://localhost:9000")
        );
        assert_eq!(
            read_in(&file, "web.port"),
            None,
            "dracma.server não é do client"
        );
        assert_eq!(read_in(&dir.join("nao-existe.yaml"), "ui.theme"), None);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn writing_replaces_the_line_and_keeps_comments_and_the_rest() {
        let dir = temp("write");
        let file = dir.join("application.yaml");
        fs::write(&file, SAMPLE).unwrap();
        write_in(&file, "ui.font.panels", "20");
        write_in(&file, "api.server", "http://outro:1");
        write_in(&file, "screen.evolution.open", "x,y");
        let text = fs::read_to_string(&file).unwrap();
        assert!(text.contains("        panels: 20\n"), "{text}");
        assert!(
            text.contains("      server: http://outro:1 # onde\n"),
            "{text}"
        );
        assert!(text.contains("        open: \"x,y\"\n"), "{text}");
        assert!(text.contains("mode: client # server, standalone"), "{text}");
        assert!(text.contains("    br.commons: ERROR\n"), "{text}");
        assert!(text.contains("      port: 9000\n"), "{text}");
        assert_eq!(read_in(&file, "ui.font.sidebar").as_deref(), Some("12"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn writing_creates_missing_keys_in_their_group() {
        let dir = temp("create");
        let file = dir.join("application.yaml");
        fs::write(&file, SAMPLE).unwrap();
        write_in(&file, "window.width", "1000");
        write_in(&file, "screen.net-worth.length", "6");
        write_in(&file, "screen.evolution.length", "12");
        let text = fs::read_to_string(&file).unwrap();
        assert_eq!(read_in(&file, "window.width").as_deref(), Some("1000"));
        assert_eq!(
            read_in(&file, "screen.net-worth.length").as_deref(),
            Some("6")
        );
        assert_eq!(
            read_in(&file, "screen.evolution.length").as_deref(),
            Some("12")
        );
        assert_eq!(
            read_in(&file, "screen.evolution.open").as_deref(),
            Some("a,b"),
            "{text}"
        );
        assert_eq!(read_in(&file, "screen.current").as_deref(), Some("import"));
        assert_eq!(
            get(&load(&file), "dracma.server.web.port").as_deref(),
            Some("9000")
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn writing_to_a_new_or_client_less_file_builds_the_tree() {
        let dir = temp("new");
        let file = dir.join("sub").join("application.yaml");
        write_in(&file, "ui.theme", "light");
        assert_eq!(
            fs::read_to_string(&file).unwrap(),
            "dracma:\n  client:\n    ui:\n      theme: light\n"
        );
        let other = dir.join("server-only.yaml");
        fs::write(&other, "# server\ndracma:\n  mode: server\n").unwrap();
        write_in(&other, "period", "2026-10");
        assert_eq!(
            fs::read_to_string(&other).unwrap(),
            "# server\ndracma:\n  mode: server\n  client:\n    period: 2026-10\n"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn values_are_quoted_when_needed() {
        assert_eq!(render("dark"), "dark");
        assert_eq!(render("2027-04"), "2027-04");
        assert_eq!(render("a,b"), "\"a,b\"");
        assert_eq!(render(""), "\"\"");
        assert_eq!(render("http://localhost:9000"), "http://localhost:9000");
    }

    #[test]
    fn migrates_the_old_config_once_without_removing_it() {
        let dir = temp("migrate");
        let old = dir.join("config.yaml");
        fs::write(
            &old,
            "api:\n  server: http://velho:1\nui:\n  theme: light\n  font:\n    panels: 18\nscreen: budget\nperiod: 2026-03\ntree-open: a,b\nevolution-open: c\nwindow:\n  width: 900\n",
        )
        .unwrap();
        let new = dir.join("application.yaml");
        fs::write(
            &new,
            "dracma:\n  mode: client\n  client:\n    api:\n      server: http://novo:2\n",
        )
        .unwrap();
        migrate_from(&old, &new);
        assert_eq!(read_in(&new, "ui.theme").as_deref(), Some("light"));
        assert_eq!(read_in(&new, "ui.font.panels").as_deref(), Some("18"));
        assert_eq!(read_in(&new, "screen.current").as_deref(), Some("budget"));
        assert_eq!(
            read_in(&new, "screen.accounts.open").as_deref(),
            Some("a,b")
        );
        assert_eq!(read_in(&new, "screen.evolution.open").as_deref(), Some("c"));
        assert_eq!(read_in(&new, "window.width").as_deref(), Some("900"));
        assert_eq!(read_in(&new, "period").as_deref(), Some("2026-03"));
        assert_eq!(
            read_in(&new, "api.server").as_deref(),
            Some("http://novo:2"),
            "não sobrescreve"
        );
        assert!(old.is_file());
        // Segunda vez: o usuário muda e nada é refeito.
        write_in(&new, "ui.theme", "dark");
        migrate_from(&old, &new);
        assert_eq!(read_in(&new, "ui.theme").as_deref(), Some("dark"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_file_that_already_has_preferences_is_not_migrated() {
        let dir = temp("nomigrate");
        let old = dir.join("config.yaml");
        fs::write(&old, "ui:\n  theme: light\nscreen: budget\n").unwrap();
        let new = dir.join("application.yaml");
        fs::write(&new, SAMPLE).unwrap();
        migrate_from(&old, &new);
        assert_eq!(read_in(&new, "ui.theme").as_deref(), Some("dark"));
        assert_eq!(read_in(&new, "screen.current").as_deref(), Some("import"));
        let _ = fs::remove_dir_all(&dir);
    }
}
