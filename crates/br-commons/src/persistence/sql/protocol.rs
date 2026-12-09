//! Mensagens do protocolo v3 do PostgreSQL: enquadramento (`tag`, tamanho, corpo), construção e leitura de campos.

use super::error::{SqlError, SqlResult};
use std::io::{self, Read, Write};

/// Versão 3.0 do protocolo.
const VERSION: i32 = 196_608;

/// Monta o corpo de uma mensagem.
#[derive(Default)]
pub(crate) struct Body(Vec<u8>);

impl Body {
    pub(crate) fn i16(&mut self, value: i16) -> &mut Self {
        self.0.extend_from_slice(&value.to_be_bytes());
        self
    }

    pub(crate) fn i32(&mut self, value: i32) -> &mut Self {
        self.0.extend_from_slice(&value.to_be_bytes());
        self
    }

    pub(crate) fn cstr(&mut self, text: &str) -> &mut Self {
        self.0.extend_from_slice(text.as_bytes());
        self.0.push(0);
        self
    }

    pub(crate) fn bytes(&mut self, bytes: &[u8]) -> &mut Self {
        self.0.extend_from_slice(bytes);
        self
    }

    pub(crate) fn finish(self) -> Vec<u8> {
        self.0
    }
}

/// Acrescenta a mensagem `tag` com `body` a `out`.
pub(crate) fn frame(out: &mut Vec<u8>, tag: u8, body: &[u8]) {
    out.push(tag);
    out.extend_from_slice(&((body.len() as i32 + 4).to_be_bytes()));
    out.extend_from_slice(body);
}

/// A mensagem de abertura (sem tag): versão e pares nome/valor.
pub(crate) fn startup(params: &[(&str, &str)]) -> Vec<u8> {
    let mut body = Body::default();
    body.i32(VERSION);
    for (name, value) in params {
        body.cstr(name).cstr(value);
    }
    body.bytes(&[0]);
    let body = body.finish();
    let mut out = Vec::with_capacity(body.len() + 4);
    out.extend_from_slice(&((body.len() as i32 + 4).to_be_bytes()));
    out.extend_from_slice(&body);
    out
}

/// Lê uma mensagem do servidor: a tag e o corpo.
pub(crate) fn read_message(reader: &mut impl Read) -> io::Result<(u8, Vec<u8>)> {
    let mut head = [0u8; 5];
    reader.read_exact(&mut head)?;
    let length = i32::from_be_bytes([head[1], head[2], head[3], head[4]]);
    let size = usize::try_from(length - 4)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "invalid message length"))?;
    let mut body = vec![0u8; size];
    reader.read_exact(&mut body)?;
    Ok((head[0], body))
}

/// Envia `bytes` e esvazia o buffer do destino.
pub(crate) fn send(writer: &mut impl Write, bytes: &[u8]) -> io::Result<()> {
    writer.write_all(bytes)?;
    writer.flush()
}

/// Leitor sequencial do corpo de uma mensagem.
pub(crate) struct Fields<'a> {
    data: &'a [u8],
}

impl<'a> Fields<'a> {
    pub(crate) fn new(data: &'a [u8]) -> Self {
        Self { data }
    }

    fn take(&mut self, count: usize) -> SqlResult<&'a [u8]> {
        if self.data.len() < count {
            return Err(SqlError::new("truncated protocol message"));
        }
        let (head, tail) = self.data.split_at(count);
        self.data = tail;
        Ok(head)
    }

    pub(crate) fn i16(&mut self) -> SqlResult<i16> {
        let bytes = self.take(2)?;
        Ok(i16::from_be_bytes([bytes[0], bytes[1]]))
    }

    pub(crate) fn i32(&mut self) -> SqlResult<i32> {
        let bytes = self.take(4)?;
        Ok(i32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
    }

    pub(crate) fn u32(&mut self) -> SqlResult<u32> {
        Ok(self.i32()? as u32)
    }

    pub(crate) fn cstr(&mut self) -> SqlResult<&'a str> {
        let end = self
            .data
            .iter()
            .position(|byte| *byte == 0)
            .ok_or_else(|| SqlError::new("unterminated string in protocol message"))?;
        let text = std::str::from_utf8(&self.data[..end])
            .map_err(|_| SqlError::new("invalid UTF-8 in protocol message"))?;
        self.data = &self.data[end + 1..];
        Ok(text)
    }

    /// Um valor de coluna: `None` para `NULL` (tamanho -1).
    pub(crate) fn value(&mut self) -> SqlResult<Option<&'a [u8]>> {
        let length = self.i32()?;
        if length < 0 {
            return Ok(None);
        }
        self.take(length as usize).map(Some)
    }

    pub(crate) fn rest(&self) -> &'a [u8] {
        self.data
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.data.is_empty()
    }
}

/// O `ErrorResponse`/`NoticeResponse` como erro: mensagem `M` (com detalhe `D`) e SQLSTATE `C`.
pub(crate) fn server_error(body: &[u8]) -> SqlError {
    let mut fields = Fields::new(body);
    let (mut message, mut detail, mut code) = (String::new(), None, String::new());
    while let Ok(tag) = fields.take(1) {
        if tag[0] == 0 {
            break;
        }
        let Ok(text) = fields.cstr() else { break };
        match tag[0] {
            b'M' => message = text.to_owned(),
            b'D' => detail = Some(text.to_owned()),
            b'C' => code = text.to_owned(),
            _ => {}
        }
    }
    if let Some(detail) = detail {
        message = format!("{message} ({detail})");
    }
    SqlError::with_code(message, code)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frames_and_reads_back() {
        let mut body = Body::default();
        body.i32(7).cstr("ab").i16(3);
        let mut out = Vec::new();
        frame(&mut out, b'X', &body.finish());
        let (tag, bytes) = read_message(&mut out.as_slice()).unwrap();
        assert_eq!(tag, b'X');
        let mut fields = Fields::new(&bytes);
        assert_eq!(fields.i32().unwrap(), 7);
        assert_eq!(fields.cstr().unwrap(), "ab");
        assert_eq!(fields.i16().unwrap(), 3);
        assert!(fields.is_empty());
        assert!(fields.i16().is_err());
    }

    #[test]
    fn startup_carries_the_version_and_parameters() {
        let bytes = startup(&[("user", "u")]);
        assert_eq!(
            i32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]) as usize,
            bytes.len()
        );
        assert_eq!(&bytes[4..8], &[0, 3, 0, 0]);
        assert!(bytes.ends_with(b"user\0u\0\0"));
    }

    #[test]
    fn parses_server_errors() {
        let error = server_error(b"SERROR\0C23505\0Mduplicate key\0DKey (id)=(1)\0\0");
        assert_eq!(error.code(), Some("23505"));
        assert_eq!(error.message(), "duplicate key (Key (id)=(1))");
        assert!(error.is_unique_violation());
    }
}
