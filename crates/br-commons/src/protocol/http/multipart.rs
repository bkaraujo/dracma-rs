//! `multipart/form-data` (RFC 7578): `br.commons.protocol.http.Multipart` e `server.MultipartParser`.
//!
//! Diferença em relação ao Java: o corpo da requisição (limitado por `max_request_size`) é lido em memória antes
//! de analisado; só os arquivos vão para disco.

use crate::locale::{ErrorKey, Errors};
use crate::strings;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Tamanho máximo de um campo de texto ou de cabeçalhos de parte; acima disso a parte é malformada.
pub const MAX_FIELD_SIZE: usize = 1024 * 1024;

/// Os limites e o destino dos arquivos enviados.
#[derive(Debug, Clone)]
pub struct Limits {
    /// Onde os arquivos temporários são gravados (precisa existir).
    pub upload_dir: PathBuf,
    /// Acima disso o arquivo é marcado `too_large` e só os primeiros bytes ficam em disco.
    pub max_file_size: u64,
    /// Acima disso a requisição toda é recusada (413).
    pub max_request_size: u64,
}

/// Um arquivo enviado, gravado em disco até o fim da requisição.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UploadedFile {
    /// O nome do campo.
    pub field: String,
    /// O nome informado pelo cliente.
    pub filename: String,
    /// O `Content-Type` da parte.
    pub content_type: String,
    /// O arquivo temporário (só os bytes até `max_file_size`).
    pub path: PathBuf,
    /// O tamanho real enviado.
    pub size: u64,
    /// Se passou de `max_file_size`: rejeite o envio.
    pub too_large: bool,
}

/// Os campos e arquivos de um corpo multipart.
#[derive(Debug, Default, Clone)]
pub struct Multipart {
    fields: Vec<(String, String)>,
    files: Vec<UploadedFile>,
}

impl Multipart {
    /// O primeiro campo de texto `name`.
    pub fn field(&self, name: &str) -> Option<&str> {
        self.fields
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
    }

    /// Os arquivos do campo `name`.
    pub fn files(&self, name: &str) -> Vec<&UploadedFile> {
        self.files
            .iter()
            .filter(|file| file.field == name)
            .collect()
    }

    /// Todos os arquivos.
    pub fn all_files(&self) -> &[UploadedFile] {
        &self.files
    }

    /// Apaga os arquivos temporários; idempotente.
    ///
    /// # Errors
    /// O primeiro erro de E/S (os demais arquivos são tentados mesmo assim).
    pub fn delete(&self) -> io::Result<()> {
        let mut first = Ok(());
        for file in &self.files {
            match fs::remove_file(&file.path) {
                Err(error) if error.kind() != io::ErrorKind::NotFound => {
                    first = first.and(Err(error));
                }
                _ => {}
            }
        }
        first
    }
}

/// Por que a análise parou.
#[derive(Debug)]
pub enum MultipartError {
    /// Acima de `max_request_size`.
    TooLarge,
    /// Corpo malformado (400).
    Malformed(String),
    /// Falha ao gravar um arquivo.
    Io(io::Error),
}

fn malformed(key: ErrorKey, args: &[crate::locale::Value]) -> MultipartError {
    MultipartError::Malformed(Errors::message(key, args).value().to_owned())
}

/// Se `content_type` anuncia `multipart/form-data`.
pub fn accepts(content_type: Option<&str>) -> bool {
    content_type.is_some_and(|value| {
        strings::lower(value.split(';').next().unwrap_or_default().trim()) == "multipart/form-data"
    })
}

/// O `boundary` de um `Content-Type`, com ou sem aspas.
pub fn boundary(content_type: &str) -> Option<String> {
    content_type.split(';').skip(1).find_map(|parameter| {
        let (name, value) = parameter.split_once('=')?;
        (strings::lower(name.trim()) == "boundary")
            .then(|| value.trim().trim_matches('"').to_owned())
            .filter(|value| !value.is_empty())
    })
}

fn find(haystack: &[u8], needle: &[u8], from: usize) -> Option<usize> {
    if needle.is_empty() || from > haystack.len() {
        return None;
    }
    haystack[from..]
        .windows(needle.len())
        .position(|window| window == needle)
        .map(|position| position + from)
}

/// Analisa `body`; arquivos vão para `limits.upload_dir`, e os já gravados são apagados se algo falha.
///
/// # Errors
/// Corpo grande demais, malformado ou falha ao gravar.
pub fn parse(
    content_type: &str,
    body: &[u8],
    limits: &Limits,
) -> Result<Multipart, MultipartError> {
    let mut result = Multipart::default();
    match parse_into(content_type, body, limits, &mut result) {
        Ok(()) => Ok(result),
        Err(error) => {
            let _ = result.delete();
            Err(error)
        }
    }
}

fn parse_into(
    content_type: &str,
    body: &[u8],
    limits: &Limits,
    result: &mut Multipart,
) -> Result<(), MultipartError> {
    if body.len() as u64 > limits.max_request_size {
        return Err(MultipartError::TooLarge);
    }
    let boundary =
        boundary(content_type).ok_or_else(|| malformed(ErrorKey::MultipartNoBoundary, &[]))?;
    let delimiter = format!("--{boundary}").into_bytes();
    let separator = [b"\r\n".as_slice(), &delimiter].concat();
    let mut position = find(body, &delimiter, 0)
        .ok_or_else(|| malformed(ErrorKey::MultipartMalformedDelimiter, &[]))?
        + delimiter.len();
    loop {
        let rest = &body[position..];
        if rest.starts_with(b"--") {
            return Ok(());
        }
        if !rest.starts_with(b"\r\n") {
            return Err(malformed(ErrorKey::MultipartMalformedDelimiter, &[]));
        }
        let head_start = position + 2;
        let head_end = find(body, b"\r\n\r\n", head_start)
            .ok_or_else(|| malformed(ErrorKey::MultipartTruncated, &[]))?;
        if head_end - head_start > MAX_FIELD_SIZE {
            return Err(too_large_part());
        }
        let content_start = head_end + 4;
        let content_end = find(body, &separator, content_start)
            .ok_or_else(|| malformed(ErrorKey::MultipartTruncated, &[]))?;
        let head = String::from_utf8_lossy(&body[head_start..head_end]).into_owned();
        store(&head, &body[content_start..content_end], limits, result)?;
        position = content_end + separator.len();
    }
}

fn too_large_part() -> MultipartError {
    malformed(
        ErrorKey::MultipartPartTooLarge,
        &[MAX_FIELD_SIZE.to_string().into()],
    )
}

fn store(
    head: &str,
    content: &[u8],
    limits: &Limits,
    result: &mut Multipart,
) -> Result<(), MultipartError> {
    let mut disposition = String::new();
    let mut part_type = String::new();
    for line in head.split("\r\n") {
        if let Some((name, value)) = line.split_once(':') {
            match strings::lower(name.trim()).as_str() {
                "content-disposition" => disposition = value.trim().to_owned(),
                "content-type" => part_type = value.trim().to_owned(),
                _ => {}
            }
        }
    }
    let Some(name) = parameter(&disposition, "name") else {
        return Err(malformed(ErrorKey::MultipartMalformedDelimiter, &[]));
    };
    match parameter(&disposition, "filename") {
        None => {
            if content.len() > MAX_FIELD_SIZE {
                return Err(too_large_part());
            }
            result
                .fields
                .push((name, String::from_utf8_lossy(content).into_owned()));
        }
        Some(filename) => {
            let kept = usize::try_from(limits.max_file_size)
                .unwrap_or(usize::MAX)
                .min(content.len());
            let path = limits
                .upload_dir
                .join(format!("upload-{}.tmp", strings::uuid()));
            write(&path, &content[..kept]).map_err(MultipartError::Io)?;
            result.files.push(UploadedFile {
                field: name,
                filename,
                content_type: part_type,
                path,
                size: content.len() as u64,
                too_large: content.len() as u64 > limits.max_file_size,
            });
        }
    }
    Ok(())
}

fn write(path: &Path, bytes: &[u8]) -> io::Result<()> {
    fs::write(path, bytes)
}

/// O parâmetro `name` de `Content-Disposition: form-data; name="x"; filename="y"`.
fn parameter(header: &str, name: &str) -> Option<String> {
    let mut rest = header;
    while let Some((_, after)) = rest.split_once(';') {
        rest = after;
        let (key, value) = rest.split_once('=')?;
        let value = value.trim_start();
        let (text, remainder) = if let Some(quoted) = value.strip_prefix('"') {
            let end = quoted.find('"')?;
            (&quoted[..end], &quoted[end + 1..])
        } else {
            let end = value.find(';').unwrap_or(value.len());
            (value[..end].trim(), &value[end..])
        };
        if strings::lower(key.trim()) == name {
            return Some(text.to_owned());
        }
        rest = remainder;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn limits(tag: &str, file: u64, request: u64) -> Limits {
        let dir = std::env::temp_dir().join(format!("br-multipart-{tag}-{}", strings::uuid()));
        fs::create_dir_all(&dir).unwrap();
        Limits {
            upload_dir: dir,
            max_file_size: file,
            max_request_size: request,
        }
    }

    fn body(parts: &[&str]) -> Vec<u8> {
        let mut text = String::new();
        for part in parts {
            text.push_str("--XX\r\n");
            text.push_str(part);
            text.push_str("\r\n");
        }
        text.push_str("--XX--\r\n");
        text.into_bytes()
    }

    const TYPE: &str = "multipart/form-data; boundary=XX";

    #[test]
    fn reads_fields_in_memory_and_files_to_disk() {
        let limits = limits("ok", 1000, 10_000);
        let body = body(&[
            "Content-Disposition: form-data; name=\"nome\"\r\n\r\nAna",
            "Content-Disposition: form-data; name=\"anexo\"; filename=\"a.txt\"\r\nContent-Type: text/plain\r\n\r\nconteudo",
        ]);
        let multipart = parse(TYPE, &body, &limits).unwrap();
        assert_eq!(multipart.field("nome"), Some("Ana"));
        let files = multipart.files("anexo");
        assert_eq!(files[0].filename, "a.txt");
        assert_eq!(files[0].size, 8);
        assert!(!files[0].too_large);
        assert_eq!(fs::read(&files[0].path).unwrap(), b"conteudo");
        multipart.delete().unwrap();
        assert!(!files[0].path.exists());
        multipart.delete().unwrap();
        let _ = fs::remove_dir_all(&limits.upload_dir);
    }

    #[test]
    fn cuts_a_file_at_its_limit_but_counts_every_byte() {
        let limits = limits("cut", 4, 10_000);
        let body =
            body(&["Content-Disposition: form-data; name=\"f\"; filename=\"x\"\r\n\r\n0123456789"]);
        let multipart = parse(TYPE, &body, &limits).unwrap();
        let file = &multipart.all_files()[0];
        assert!(file.too_large);
        assert_eq!(file.size, 10);
        assert_eq!(fs::read(&file.path).unwrap(), b"0123");
        multipart.delete().unwrap();
        let _ = fs::remove_dir_all(&limits.upload_dir);
    }

    #[test]
    fn stops_above_the_request_limit_and_leaves_no_file_behind() {
        let limits = limits("big", 1000, 50);
        let body =
            body(&["Content-Disposition: form-data; name=\"f\"; filename=\"x\"\r\n\r\n0123456789"]);
        assert!(matches!(
            parse(TYPE, &body, &limits),
            Err(MultipartError::TooLarge)
        ));
        assert_eq!(fs::read_dir(&limits.upload_dir).unwrap().count(), 0);
        let _ = fs::remove_dir_all(&limits.upload_dir);
    }

    #[test]
    fn rejects_malformed_bodies_and_reads_quoted_boundaries() {
        let limits = limits("bad", 1000, 10_000);
        assert!(matches!(
            parse("multipart/form-data", b"x", &limits),
            Err(MultipartError::Malformed(_))
        ));
        assert!(matches!(
            parse(
                TYPE,
                b"--XX\r\nContent-Disposition: form-data; name=\"a\"\r\n\r\nx",
                &limits
            ),
            Err(MultipartError::Malformed(_))
        ));
        assert_eq!(
            boundary("multipart/form-data; boundary=\"a b\""),
            Some("a b".to_owned())
        );
        assert!(accepts(Some("Multipart/Form-Data; boundary=x")));
        assert!(!accepts(Some("text/plain")));
        let _ = fs::remove_dir_all(&limits.upload_dir);
    }
}
