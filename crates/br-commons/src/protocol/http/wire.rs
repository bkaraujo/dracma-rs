//! O formato de fio do HTTP/1.1, compartilhado por servidor e cliente: cabeçalhos, corpo (com `Content-Length` ou
//! `chunked`) e escrita em pedaços.

use std::io::{self, BufRead, Read, Write};

/// Limite do início da mensagem (linha inicial mais cabeçalhos).
pub const MAX_HEAD_SIZE: usize = 64 * 1024;

/// Linha inicial e cabeçalhos (na caixa original).
#[derive(Debug)]
pub struct Head {
    pub start: String,
    pub headers: Vec<(String, String)>,
}

impl Head {
    pub fn header(&self, name: &str) -> Option<&str> {
        header(&self.headers, name)
    }
}

pub fn header<'a>(headers: &'a [(String, String)], name: &str) -> Option<&'a str> {
    headers
        .iter()
        .find(|(existing, _)| existing.eq_ignore_ascii_case(name))
        .map(|(_, value)| value.as_str())
}

#[derive(Debug)]
pub enum WireError {
    TooLarge,
    Malformed,
    Io(io::Error),
}

impl From<io::Error> for WireError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

fn read_line(reader: &mut impl BufRead, budget: &mut usize) -> Result<Option<String>, WireError> {
    let mut line = Vec::new();
    let read = reader
        .take(*budget as u64 + 1)
        .read_until(b'\n', &mut line)?;
    if read == 0 {
        return Ok(None);
    }
    if read > *budget {
        return Err(WireError::TooLarge);
    }
    *budget -= read;
    if line.last() != Some(&b'\n') {
        return Err(WireError::Malformed);
    }
    while matches!(line.last(), Some(b'\n' | b'\r')) {
        line.pop();
    }
    String::from_utf8(line)
        .map(Some)
        .map_err(|_| WireError::Malformed)
}

/// Lê a linha inicial e os cabeçalhos; `None` se a conexão fechou antes de qualquer byte.
pub fn read_head(reader: &mut impl BufRead) -> Result<Option<Head>, WireError> {
    let mut budget = MAX_HEAD_SIZE;
    let Some(start) = read_line(reader, &mut budget)? else {
        return Ok(None);
    };
    let mut headers = Vec::new();
    loop {
        let line = read_line(reader, &mut budget)?.ok_or(WireError::Malformed)?;
        if line.is_empty() {
            return Ok(Some(Head { start, headers }));
        }
        let (name, value) = line.split_once(':').ok_or(WireError::Malformed)?;
        if name.is_empty() || name.contains(char::is_whitespace) {
            return Err(WireError::Malformed);
        }
        headers.push((name.to_owned(), value.trim().to_owned()));
    }
}

/// Lê o corpo: `chunked`, `Content-Length` ou (com `to_eof`) até o fim da conexão. Acima de `limit`: [`WireError::TooLarge`].
pub fn read_body(
    reader: &mut impl BufRead,
    headers: &[(String, String)],
    limit: u64,
    to_eof: bool,
) -> Result<Vec<u8>, WireError> {
    let chunked = header(headers, "Transfer-Encoding")
        .is_some_and(|value| value.to_ascii_lowercase().contains("chunked"));
    if chunked {
        return read_chunked(reader, limit);
    }
    if let Some(length) = header(headers, "Content-Length") {
        let length: u64 = length.trim().parse().map_err(|_| WireError::Malformed)?;
        if length > limit {
            return Err(WireError::TooLarge);
        }
        let mut body = Vec::new();
        reader.take(length).read_to_end(&mut body)?;
        if body.len() as u64 != length {
            return Err(WireError::Malformed);
        }
        return Ok(body);
    }
    if to_eof {
        let mut body = Vec::new();
        reader
            .take(limit.saturating_add(1))
            .read_to_end(&mut body)?;
        return if body.len() as u64 > limit {
            Err(WireError::TooLarge)
        } else {
            Ok(body)
        };
    }
    Ok(Vec::new())
}

fn read_chunked(reader: &mut impl BufRead, limit: u64) -> Result<Vec<u8>, WireError> {
    let mut body = Vec::new();
    let mut budget = MAX_HEAD_SIZE;
    loop {
        let line = read_line(reader, &mut budget)?.ok_or(WireError::Malformed)?;
        let size = line.split(';').next().unwrap_or_default().trim();
        let size = u64::from_str_radix(size, 16).map_err(|_| WireError::Malformed)?;
        if size == 0 {
            // trailers até a linha vazia
            while !read_line(reader, &mut budget)?
                .ok_or(WireError::Malformed)?
                .is_empty()
            {}
            return Ok(body);
        }
        if body.len() as u64 + size > limit {
            return Err(WireError::TooLarge);
        }
        let before = body.len();
        reader.take(size).read_to_end(&mut body)?;
        if (body.len() - before) as u64 != size {
            return Err(WireError::Malformed);
        }
        if !read_line(reader, &mut budget)?
            .ok_or(WireError::Malformed)?
            .is_empty()
        {
            return Err(WireError::Malformed);
        }
    }
}

/// Escreve a linha inicial e os cabeçalhos, com a linha em branco final.
pub fn write_head(
    out: &mut impl Write,
    start: &str,
    headers: &[(String, String)],
) -> io::Result<()> {
    let mut text = String::with_capacity(256);
    text.push_str(start);
    text.push_str("\r\n");
    for (name, value) in headers {
        text.push_str(name);
        text.push_str(": ");
        text.push_str(value);
        text.push_str("\r\n");
    }
    text.push_str("\r\n");
    out.write_all(text.as_bytes())
}

/// Escreve cada `write` como um pedaço (`chunked`) e o envia na hora.
pub struct ChunkedWriter<W: Write> {
    out: W,
}

impl<W: Write> ChunkedWriter<W> {
    pub fn new(out: W) -> Self {
        Self { out }
    }

    /// O pedaço final.
    pub fn finish(mut self) -> io::Result<()> {
        self.out.write_all(b"0\r\n\r\n")?;
        self.out.flush()
    }
}

impl<W: Write> Write for ChunkedWriter<W> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        if buf.is_empty() {
            return Ok(0);
        }
        write!(self.out, "{:x}\r\n", buf.len())?;
        self.out.write_all(buf)?;
        self.out.write_all(b"\r\n")?;
        self.out.flush()?;
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        self.out.flush()
    }
}
