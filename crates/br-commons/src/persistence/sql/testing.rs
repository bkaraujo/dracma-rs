//! Apoio aos testes: um PostgreSQL descartável em contêiner (`docker`, ou `podman` se não houver) iniciado por
//! `std::process` (o que o Testcontainers fazia) e um servidor falso de protocolo (o que o Mockito fazia).
//!
//! Sem runtime de contêiner (ou com `BR_TEST_DB=off`) os testes de banco são pulados com um aviso em `stderr`.
//! O contêiner é único por processo de teste, numa porta livre de `127.0.0.1`, com `--rm`; um vigia de `sh` o remove
//! quando o processo de teste termina. Cada teste usa o próprio banco (`create database`).
//!
//! Fora da biblioteca (feature `testing`), só [`new_database`] é pública: os testes de outros crates sobem o mesmo
//! contêiner.

use super::connection::{Config, Connection};
#[cfg(test)]
use super::protocol::{self, Body};
#[cfg(test)]
use std::io::{Read, Write};
use std::net::TcpListener;
#[cfg(test)]
use std::net::TcpStream;
use std::process::{Command, Stdio};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU32, Ordering};
use std::thread;
#[cfg(test)]
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

const IMAGE: &str = "docker.io/library/postgres:18";
const PASSWORD: &str = "br-commons-test";

struct Server {
    port: u16,
}

fn runtime() -> Option<&'static str> {
    ["docker", "podman"].into_iter().find(|name| {
        Command::new(name)
            .arg("--version")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|status| status.success())
    })
}

fn free_port() -> Option<u16> {
    let listener = TcpListener::bind("127.0.0.1:0").ok()?;
    listener.local_addr().ok().map(|address| address.port())
}

fn start() -> Result<Server, String> {
    if std::env::var("BR_TEST_DB").is_ok_and(|value| value == "off") {
        return Err("BR_TEST_DB=off".to_owned());
    }
    let runtime = runtime().ok_or("neither docker nor podman is available")?;
    let port = free_port().ok_or("no free port")?;
    let pid = std::process::id();
    let name = format!("br-commons-test-{pid}");
    let output = Command::new(runtime)
        .args(["run", "-d", "--rm", "--name", &name])
        .args(["-e", &format!("POSTGRES_PASSWORD={PASSWORD}")])
        .args(["-p", &format!("127.0.0.1:{port}:5432"), IMAGE])
        .output()
        .map_err(|error| error.to_string())?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).into_owned());
    }
    // Vigia: remove o contêiner quando este processo de teste terminar.
    let _ = Command::new("sh")
        .args([
            "-c",
            &format!("while kill -0 {pid} 2>/dev/null; do sleep 1; done; {runtime} rm -f {name}"),
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();

    let config = admin(port);
    let deadline = Instant::now() + Duration::from_secs(90);
    loop {
        match Connection::connect(&config) {
            Ok(connection) => {
                connection.close();
                return Ok(Server { port });
            }
            Err(error) if Instant::now() > deadline => return Err(error.to_string()),
            Err(_) => thread::sleep(Duration::from_millis(250)),
        }
    }
}

fn admin(port: u16) -> Config {
    Config::new("127.0.0.1", port, "postgres", PASSWORD, "postgres")
}

fn server() -> Option<&'static Server> {
    static SERVER: OnceLock<Option<Server>> = OnceLock::new();
    SERVER
        .get_or_init(|| match start() {
            Ok(server) => Some(server),
            Err(reason) => {
                eprintln!("database tests skipped: {reason}");
                None
            }
        })
        .as_ref()
}

/// A configuração de um banco novo e vazio, ou `None` (teste pulado) sem contêiner.
pub fn new_database() -> Option<Config> {
    static COUNTER: AtomicU32 = AtomicU32::new(0);
    let server = server()?;
    let name = format!("t{}", COUNTER.fetch_add(1, Ordering::Relaxed));
    let mut admin = Connection::connect(&admin(server.port)).ok()?;
    admin.simple(&format!("create database {name}")).ok()?;
    admin.close();
    Some(Config::new(
        "127.0.0.1",
        server.port,
        "postgres",
        PASSWORD,
        &name,
    ))
}

/// Devolve a configuração de um banco novo, ou sai do teste (pulado) quando não há contêiner.
#[cfg(test)]
macro_rules! database_or_skip {
    () => {
        match $crate::persistence::sql::testing::new_database() {
            Some(config) => config,
            None => return,
        }
    };
}
#[cfg(test)]
pub(crate) use database_or_skip;

/// Servidor PostgreSQL falso: aceita uma conexão, responde ao startup e depois entrega uma resposta pronta a cada
/// `Query` (`Q`) ou `Sync` (`S`) recebido. Dublê de teste para o que não precisa de banco real.
#[cfg(test)]
pub(crate) struct FakeServer {
    port: u16,
    handle: JoinHandle<()>,
}

#[cfg(test)]
impl FakeServer {
    /// Responde ao startup com `AuthenticationOk` e `ReadyForQuery`, depois uma entrada de `replies` por pedido.
    pub(crate) fn serving(replies: Vec<Vec<u8>>) -> Self {
        Self::spawn(None, replies)
    }

    /// Recusa o startup com um `ErrorResponse` (SQLSTATE e mensagem).
    pub(crate) fn rejecting(code: &str, message: &str) -> Self {
        Self::spawn(Some(error(code, message)), Vec::new())
    }

    fn spawn(startup_reply: Option<Vec<u8>>, replies: Vec<Vec<u8>>) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
        let port = listener.local_addr().expect("address").port();
        let handle = thread::spawn(move || {
            if let Ok((stream, _)) = listener.accept() {
                let _ = serve(stream, startup_reply, replies);
            }
        });
        Self { port, handle }
    }

    /// A configuração que aponta para este servidor.
    pub(crate) fn config(&self) -> Config {
        Config::new("127.0.0.1", self.port, "fake", "", "fake")
    }

    /// Espera o servidor terminar (cliente desconectou).
    pub(crate) fn join(self) {
        let _ = self.handle.join();
    }
}

#[cfg(test)]
fn serve(
    mut stream: TcpStream,
    startup_reply: Option<Vec<u8>>,
    replies: Vec<Vec<u8>>,
) -> std::io::Result<()> {
    let mut length = [0u8; 4];
    stream.read_exact(&mut length)?;
    let mut rest = vec![0u8; usize::try_from(i32::from_be_bytes(length) - 4).unwrap_or(0)];
    stream.read_exact(&mut rest)?;
    match startup_reply {
        Some(reply) => return stream.write_all(&reply),
        None => {
            let mut out = Vec::new();
            protocol::frame(&mut out, b'R', &0i32.to_be_bytes());
            protocol::frame(&mut out, b'Z', b"I");
            stream.write_all(&out)?;
        }
    }
    let mut replies = replies.into_iter();
    loop {
        let (tag, _) = protocol::read_message(&mut stream)?;
        match tag {
            b'Q' | b'S' => match replies.next() {
                Some(reply) => stream.write_all(&reply)?,
                None => return Ok(()), // sem resposta pronta: derruba a conexão
            },
            b'X' => return Ok(()),
            _ => {}
        }
    }
}

/// Um `ErrorResponse` (`S`everidade, `C`ódigo, `M`ensagem).
#[cfg(test)]
pub(crate) fn error(code: &str, message: &str) -> Vec<u8> {
    let mut body = Body::default();
    body.bytes(b"SERROR")
        .bytes(&[0])
        .bytes(b"C")
        .cstr(code)
        .bytes(b"M")
        .cstr(message)
        .bytes(&[0]);
    let mut out = Vec::new();
    protocol::frame(&mut out, b'E', &body.finish());
    out
}

/// Resposta pronta de um resultado de uma coluna `text` com as `values` (e `CommandComplete`/`ReadyForQuery`).
#[cfg(test)]
pub(crate) fn text_rows(column: &str, values: &[&str]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut head = Body::default();
    head.i16(1)
        .cstr(column)
        .i32(0)
        .i16(0)
        .i32(25)
        .i16(-1)
        .i32(-1)
        .i16(0);
    protocol::frame(&mut out, b'T', &head.finish());
    for value in values {
        let mut row = Body::default();
        row.i16(1).i32(value.len() as i32).bytes(value.as_bytes());
        protocol::frame(&mut out, b'D', &row.finish());
    }
    let mut done = Body::default();
    done.cstr(&format!("SELECT {}", values.len()));
    protocol::frame(&mut out, b'C', &done.finish());
    protocol::frame(&mut out, b'Z', b"I");
    out
}

/// Um `DataSource` de `min`..`max` conexões no banco de `config`.
#[cfg(test)]
pub(crate) fn datasource(config: &Config, min: usize, max: usize) -> super::datasource::DataSource {
    super::datasource::DataSource::new(
        config.clone(),
        super::pool::PoolConfig::new("test", min, max),
    )
    .expect("datasource")
}
