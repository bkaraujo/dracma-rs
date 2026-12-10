//! Uma conexão com o PostgreSQL: abertura (startup, senha em texto ou SCRAM-SHA-256), consulta simples e consulta
//! estendida (Parse/Bind/Execute) com parâmetros em texto.

use super::error::{SqlError, SqlResult};
use super::protocol::{self, Body, Fields};
use super::scram::{self, Scram};
use super::value::{Column, Row, Value};
use std::io::{BufReader, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Como abrir uma conexão.
#[derive(Debug, Clone)]
pub struct Config {
    /// Servidor.
    pub host: String,
    /// Porta TCP.
    pub port: u16,
    /// Usuário.
    pub user: String,
    /// Senha; vazia para `trust`.
    pub password: String,
    /// Banco.
    pub database: String,
    /// Limite para abrir o TCP.
    pub connect_timeout: Duration,
    /// Parâmetros de sessão enviados no startup (ex.: `search_path`), como um `SET` antes de tudo.
    pub parameters: Vec<(String, String)>,
}

impl Config {
    /// Configuração para `user`@`host`:`port`/`database`, com limite de 5 s.
    pub fn new(host: &str, port: u16, user: &str, password: &str, database: &str) -> Self {
        Self {
            host: host.to_owned(),
            port,
            user: user.to_owned(),
            password: password.to_owned(),
            database: database.to_owned(),
            connect_timeout: Duration::from_secs(5),
            parameters: Vec::new(),
        }
    }

    /// Acrescenta o parâmetro de sessão `name` = `value`, enviado no startup.
    #[must_use]
    pub fn with_parameter(mut self, name: &str, value: &str) -> Self {
        self.parameters.push((name.to_owned(), value.to_owned()));
        self
    }
}

/// Estado de transação informado pelo servidor em cada `ReadyForQuery`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TxStatus {
    /// Fora de transação.
    Idle,
    /// Em transação.
    InTransaction,
    /// Em transação que falhou (só `ROLLBACK` serve).
    Failed,
}

/// A conexão. Falha de E/S a deixa inutilizável ([`Connection::is_broken`]).
pub struct Connection {
    stream: BufReader<TcpStream>,
    status: TxStatus,
    broken: bool,
    created: Instant,
}

impl Connection {
    /// Abre e autentica.
    ///
    /// # Errors
    /// Rede, autenticação recusada ou método sem suporte (só senha em texto e SCRAM-SHA-256).
    pub fn connect(config: &Config) -> SqlResult<Self> {
        let address = (config.host.as_str(), config.port)
            .to_socket_addrs()?
            .next()
            .ok_or_else(|| SqlError::new(format!("cannot resolve {}", config.host)))?;
        let stream = TcpStream::connect_timeout(&address, config.connect_timeout)?;
        stream.set_nodelay(true)?;
        let mut connection = Self {
            stream: BufReader::new(stream),
            status: TxStatus::Idle,
            broken: false,
            created: Instant::now(),
        };
        connection
            .start(config)
            .inspect_err(|_| connection.broken = true)?;
        Ok(connection)
    }

    fn start(&mut self, config: &Config) -> SqlResult<()> {
        let mut params: Vec<(&str, &str)> = vec![
            ("user", &config.user),
            ("database", &config.database),
            ("client_encoding", "UTF8"),
            ("TimeZone", "UTC"),
        ];
        params.extend(
            config
                .parameters
                .iter()
                .map(|(name, value)| (name.as_str(), value.as_str())),
        );
        let hello = protocol::startup(&params);
        self.send(&hello)?;
        let mut scram: Option<Scram> = None;
        loop {
            let (tag, body) = self.read()?;
            match tag {
                b'R' => {
                    let mut fields = Fields::new(&body);
                    match fields.i32()? {
                        0 => {}
                        3 => self.password(&config.password)?,
                        10 => {
                            let mut offered = Vec::new();
                            while !fields.is_empty() && fields.rest()[0] != 0 {
                                offered.push(fields.cstr()?);
                            }
                            if !offered.contains(&scram::MECHANISM) {
                                return Err(SqlError::new("server offers no SCRAM-SHA-256"));
                            }
                            let exchange = Scram::new(&config.password)?;
                            let mut reply = Body::default();
                            let first = exchange.client_first();
                            reply
                                .cstr(scram::MECHANISM)
                                .i32(first.len() as i32)
                                .bytes(first.as_bytes());
                            self.message(b'p', &reply.finish())?;
                            scram = Some(exchange);
                        }
                        11 => {
                            let exchange = scram
                                .as_mut()
                                .ok_or_else(|| SqlError::new("unexpected SASL continue"))?;
                            let server_first = text(fields.rest())?;
                            let last = exchange.client_final(server_first)?;
                            self.message(b'p', last.as_bytes())?;
                        }
                        12 => scram
                            .as_ref()
                            .ok_or_else(|| SqlError::new("unexpected SASL final"))?
                            .verify(text(fields.rest())?)?,
                        other => {
                            return Err(SqlError::new(format!(
                                "unsupported authentication method {other}"
                            )));
                        }
                    }
                }
                b'E' => return Err(protocol::server_error(&body)),
                b'Z' => {
                    self.set_status(&body);
                    return Ok(());
                }
                _ => {} // ParameterStatus, BackendKeyData, NoticeResponse
            }
        }
    }

    fn password(&mut self, password: &str) -> SqlResult<()> {
        let mut body = Body::default();
        body.cstr(password);
        self.message(b'p', &body.finish())
    }

    fn send(&mut self, bytes: &[u8]) -> SqlResult<()> {
        protocol::send(self.stream.get_mut(), bytes).map_err(|error| {
            self.broken = true;
            SqlError::from(error)
        })
    }

    fn message(&mut self, tag: u8, body: &[u8]) -> SqlResult<()> {
        let mut out = Vec::with_capacity(body.len() + 5);
        protocol::frame(&mut out, tag, body);
        self.send(&out)
    }

    fn read(&mut self) -> SqlResult<(u8, Vec<u8>)> {
        protocol::read_message(&mut self.stream).map_err(|error| {
            self.broken = true;
            SqlError::from(error)
        })
    }

    fn set_status(&mut self, body: &[u8]) {
        self.status = match body.first() {
            Some(b'T') => TxStatus::InTransaction,
            Some(b'E') => TxStatus::Failed,
            _ => TxStatus::Idle,
        };
    }

    /// O estado de transação do servidor.
    pub fn status(&self) -> TxStatus {
        self.status
    }

    /// Se a conexão perdeu o sincronismo ou a rede e não deve mais ser usada.
    pub fn is_broken(&self) -> bool {
        self.broken
    }

    /// Há quanto tempo foi aberta.
    pub fn age(&self) -> Duration {
        self.created.elapsed()
    }

    /// Consulta com parâmetros (`$1`, `$2`...), devolvendo as linhas.
    ///
    /// # Errors
    /// Falha de SQL ou de rede.
    pub fn query(&mut self, sql: &str, params: &[Value]) -> SqlResult<Vec<Row>> {
        self.run(sql, params).map(|(rows, _)| rows)
    }

    /// Comando com parâmetros; devolve as linhas afetadas.
    ///
    /// # Errors
    /// Falha de SQL ou de rede.
    pub fn execute(&mut self, sql: &str, params: &[Value]) -> SqlResult<u64> {
        self.run(sql, params).map(|(_, count)| count)
    }

    /// Um ou mais comandos sem parâmetros (protocolo simples), úteis para DDL e scripts; devolve as linhas do último que as tem.
    ///
    /// # Errors
    /// Falha de SQL ou de rede.
    pub fn simple(&mut self, sql: &str) -> SqlResult<Vec<Row>> {
        let mut body = Body::default();
        body.cstr(sql);
        self.message(b'Q', &body.finish())?;
        self.collect().map(|(rows, _)| rows)
    }

    /// `BEGIN`.
    ///
    /// # Errors
    /// Falha de SQL ou de rede.
    pub fn begin(&mut self) -> SqlResult<()> {
        self.simple("BEGIN").map(drop)
    }

    /// `COMMIT`.
    ///
    /// # Errors
    /// Falha de SQL ou de rede.
    pub fn commit(&mut self) -> SqlResult<()> {
        self.simple("COMMIT").map(drop)
    }

    /// `ROLLBACK`.
    ///
    /// # Errors
    /// Falha de SQL ou de rede.
    pub fn rollback(&mut self) -> SqlResult<()> {
        self.simple("ROLLBACK").map(drop)
    }

    /// Se responde a `select 1`.
    pub fn is_valid(&mut self) -> bool {
        !self.broken && self.simple("select 1").is_ok()
    }

    fn run(&mut self, sql: &str, params: &[Value]) -> SqlResult<(Vec<Row>, u64)> {
        let mut out = Vec::new();
        let mut parse = Body::default();
        parse.cstr("").cstr(sql).i16(0);
        protocol::frame(&mut out, b'P', &parse.finish());

        let mut bind = Body::default();
        bind.cstr("").cstr("").i16(0).i16(params.len() as i16);
        for param in params {
            match param.encode() {
                Some(text) => bind.i32(text.len() as i32).bytes(text.as_bytes()),
                None => bind.i32(-1),
            };
        }
        bind.i16(0);
        protocol::frame(&mut out, b'B', &bind.finish());

        let mut describe = Body::default();
        describe.bytes(b"P").cstr("");
        protocol::frame(&mut out, b'D', &describe.finish());

        let mut execute = Body::default();
        execute.cstr("").i32(0);
        protocol::frame(&mut out, b'E', &execute.finish());
        protocol::frame(&mut out, b'S', &[]);
        self.send(&out)?;
        self.collect()
    }

    /// Lê até `ReadyForQuery`; o primeiro erro do servidor é devolvido depois de sincronizar.
    fn collect(&mut self) -> SqlResult<(Vec<Row>, u64)> {
        let mut columns: Arc<Vec<Column>> = Arc::new(Vec::new());
        let mut rows = Vec::new();
        let mut count = 0;
        let mut failure = None;
        loop {
            let (tag, body) = self.read()?;
            match tag {
                b'T' => {
                    columns = Arc::new(describe(&body)?);
                    rows.clear();
                }
                b'D' => rows.push(data_row(&columns, &body)?),
                b'C' => {
                    let tag = Fields::new(&body).cstr()?;
                    count = tag
                        .rsplit(' ')
                        .next()
                        .and_then(|number| number.parse().ok())
                        .unwrap_or(0);
                }
                b'E' => failure = failure.or_else(|| Some(protocol::server_error(&body))),
                b'Z' => {
                    self.set_status(&body);
                    return match failure {
                        Some(error) => Err(error),
                        None => Ok((rows, count)),
                    };
                }
                _ => {}
            }
        }
    }

    /// Encerra a sessão.
    pub fn close(mut self) {
        let _ = self.message(b'X', &[]);
        let _ = self.stream.get_mut().flush();
    }
}

fn text(bytes: &[u8]) -> SqlResult<&str> {
    std::str::from_utf8(bytes).map_err(|_| SqlError::new("invalid UTF-8 in protocol message"))
}

fn describe(body: &[u8]) -> SqlResult<Vec<Column>> {
    let mut fields = Fields::new(body);
    let count = fields.i16()?;
    let mut columns = Vec::with_capacity(usize::try_from(count).unwrap_or(0));
    for _ in 0..count {
        let name = fields.cstr()?.to_owned();
        fields.i32()?; // tabela
        fields.i16()?; // atributo
        let oid = fields.u32()?;
        fields.i16()?; // tamanho
        fields.i32()?; // modificador
        fields.i16()?; // formato
        columns.push(Column { name, oid });
    }
    Ok(columns)
}

fn data_row(columns: &Arc<Vec<Column>>, body: &[u8]) -> SqlResult<Row> {
    let mut fields = Fields::new(body);
    let count = fields.i16()?;
    let mut values = Vec::with_capacity(usize::try_from(count).unwrap_or(0));
    for index in 0..usize::try_from(count).unwrap_or(0) {
        let oid = columns.get(index).map_or(0, |column| column.oid);
        values.push(match fields.value()? {
            Some(bytes) => Value::decode(oid, bytes)?,
            None => Value::Null,
        });
    }
    Ok(Row::new(Arc::clone(columns), values))
}

#[cfg(test)]
mod tests {
    use super::super::testing::{FakeServer, database_or_skip, error as error_reply, text_rows};
    use super::*;
    use crate::chrono::{Date, DateTime};

    #[test]
    fn talks_to_a_scripted_server() {
        let server = FakeServer::serving(vec![text_rows("greeting", &["hello", "world"])]);
        let mut connection = Connection::connect(&server.config()).unwrap();
        let rows = connection.simple("select greeting").unwrap();
        let texts: Vec<String> = rows
            .iter()
            .map(|row| row.get("greeting").unwrap())
            .collect();
        assert_eq!(texts, ["hello", "world"]);
        assert_eq!(connection.status(), TxStatus::Idle);
        // Sem outra resposta pronta o servidor derruba a conexão.
        assert!(connection.simple("select 1").is_err());
        assert!(connection.is_broken());
        server.join();
    }

    #[test]
    fn surfaces_a_server_error_with_its_sqlstate() {
        let server = FakeServer::rejecting("28P01", "password authentication failed");
        let error = Connection::connect(&server.config()).err().unwrap();
        assert_eq!(error.code(), Some("28P01"));
        assert!(error.message().contains("password"));
        server.join();
        assert!(!error.is_unique_violation());

        let server = FakeServer::serving(vec![
            [error_reply("23505", "duplicate key"), text_rows("x", &[])].concat(),
        ]);
        let mut connection = Connection::connect(&server.config()).unwrap();
        let failure = connection.simple("insert").unwrap_err();
        assert!(failure.is_unique_violation());
    }

    #[test]
    fn refuses_an_unreachable_server() {
        let config = Config::new("127.0.0.1", 1, "u", "p", "d");
        assert!(Connection::connect(&config).is_err());
    }

    #[test]
    fn authenticates_with_scram_and_maps_the_types() {
        let config = database_or_skip!();
        let mut connection = Connection::connect(&config).unwrap();
        let rows = connection
            .query(
                "select $1::int8 as n, $2::varchar as v, $3::char(4) as c, $4::numeric(10,2) as d, \
                 $5::date as day, $6::timestamp as at, $7::bool as b, $8::text as nothing",
                &[
                    Value::Int(-5),
                    "olá".into(),
                    "ab".into(),
                    Value::Numeric("12.5".into()),
                    Date::new(2024, 2, 29).unwrap().into(),
                    DateTime::new(Date::new(2024, 12, 31).unwrap(), 23, 59, 58, 500_000_000)
                        .unwrap()
                        .into(),
                    true.into(),
                    Value::Null,
                ],
            )
            .unwrap();
        let row = &rows[0];
        assert_eq!(row.get::<i64>("n").unwrap(), -5);
        assert_eq!(row.get::<String>("v").unwrap(), "olá");
        assert_eq!(row.get::<String>("c").unwrap(), "ab  ");
        assert_eq!(row.get::<String>("d").unwrap(), "12.50");
        assert_eq!(
            row.get::<Date>("day").unwrap(),
            Date::new(2024, 2, 29).unwrap()
        );
        let at: DateTime = row.get("at").unwrap();
        assert_eq!(
            (at.hour(), at.minute(), at.second(), at.nanos()),
            (23, 59, 58, 500_000_000)
        );
        assert!(row.get::<bool>("b").unwrap());
        assert_eq!(row.get::<Option<String>>("nothing").unwrap(), None);
        connection.close();
    }

    #[test]
    fn reports_sql_errors_and_stays_usable() {
        let config = database_or_skip!();
        let mut connection = Connection::connect(&config).unwrap();
        connection
            .simple("create table t (id int primary key)")
            .unwrap();
        assert_eq!(
            connection
                .execute("insert into t values ($1)", &[1.into()])
                .unwrap(),
            1
        );
        let error = connection
            .execute("insert into t values ($1)", &[1.into()])
            .unwrap_err();
        assert!(error.is_unique_violation(), "{error}");
        assert!(connection.query("select * from nowhere", &[]).is_err());
        assert!(connection.is_valid());

        connection.begin().unwrap();
        assert_eq!(connection.status(), TxStatus::InTransaction);
        assert!(connection.simple("select boom").is_err());
        assert_eq!(connection.status(), TxStatus::Failed);
        connection.rollback().unwrap();
        assert_eq!(connection.status(), TxStatus::Idle);
        let wrong = Config {
            password: "wrong".into(),
            ..config
        };
        assert!(Connection::connect(&wrong).is_err());
    }

    #[test]
    fn sends_the_session_parameters_at_startup() {
        let config = database_or_skip!().with_parameter("search_path", "\"com-hífen\", public");
        let mut connection = Connection::connect(&config).unwrap();
        let rows = connection.simple("show search_path").unwrap();
        assert_eq!(
            rows[0].get_at::<String>(0).unwrap(),
            "\"com-hífen\", public"
        );
    }
}
