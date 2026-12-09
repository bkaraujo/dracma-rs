//! Destinos de log (`br.commons.logger.LogChannel` e `logger.channel.*`).
//!
//! Os canais de arquivo escrevem por uma thread própria, a cada 100 ms, e não gravam cores ANSI. Sem
//! `Runtime.addShutdownHook`: o fim do processo não roda código, então quem precisa das últimas linhas chama
//! `close` (ou deixa o canal sair de escopo: `Drop` fecha).

use crate::chrono::{Date, MILLIS_IN_DAY, time};
use std::collections::VecDeque;
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufWriter, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::Duration;

/// Para onde vai uma linha de log já formatada.
pub trait LogChannel: Send + Sync {
    /// Entrega uma linha (sem o fim de linha).
    fn write(&self, message: &str);
}

/// Qualquer função de `&str` é um canal.
impl<F: Fn(&str) + Send + Sync> LogChannel for F {
    fn write(&self, message: &str) {
        self(message);
    }
}

/// Escreve na saída padrão.
#[derive(Debug, Default, Clone, Copy)]
pub struct ConsoleChannel;

impl LogChannel for ConsoleChannel {
    fn write(&self, message: &str) {
        let mut out = io::stdout().lock();
        let _ = writeln!(out, "{message}");
    }
}

/// `message` sem as sequências CSI `ESC[...m`; um ESC solto fica.
pub fn strip_ansi(message: &str) -> String {
    let mut result = String::with_capacity(message.len());
    let mut chars = message.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' && chars.peek() == Some(&'[') {
            chars.next();
            for next in chars.by_ref() {
                if next == 'm' {
                    break;
                }
            }
        } else {
            result.push(c);
        }
    }
    result
}

/// Como o arquivo é aberto.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// Acrescenta ao que existe.
    Append,
    /// Começa vazio.
    Truncate,
}

enum Target {
    Fixed(PathBuf, Mode),
    Daily(PathBuf),
}

struct Worker {
    queue: Arc<Mutex<VecDeque<String>>>,
    running: Arc<AtomicBool>,
    finished: Mutex<Receiver<()>>,
    thread: JoinHandle<()>,
}

impl Worker {
    fn start(name: &str, target: Target) -> Self {
        let queue = Arc::new(Mutex::new(VecDeque::new()));
        let running = Arc::new(AtomicBool::new(true));
        let (done, finished) = mpsc::channel();
        let (q, r) = (Arc::clone(&queue), Arc::clone(&running));
        let spawned = thread::Builder::new().name(name.to_owned()).spawn(move || {
            run(&target, &q, &r);
            let _ = done.send(());
        });
        let thread = spawned.unwrap_or_else(|_| thread::spawn(|| {}));
        Self {
            queue,
            running,
            finished: Mutex::new(finished),
            thread,
        }
    }

    fn push(&self, message: &str) {
        self.queue
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push_back(message.to_owned());
    }

    /// Para o laço e espera até `timeout` pela fila escrita e pelo arquivo fechado.
    fn stop(&self, timeout: Duration) {
        self.running.store(false, Ordering::SeqCst);
        self.thread.thread().unpark();
        let finished = self.finished.lock().unwrap_or_else(PoisonError::into_inner);
        let _ = finished.recv_timeout(timeout);
    }
}

fn open(path: &Path, mode: Mode) -> io::Result<BufWriter<File>> {
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        fs::create_dir_all(parent)?;
    }
    let mut options = OpenOptions::new();
    options.create(true).write(true);
    match mode {
        Mode::Append => options.append(true),
        Mode::Truncate => options.truncate(true),
    };
    options.open(path).map(BufWriter::new)
}

fn day_file(directory: &Path, day: i64) -> (PathBuf, i64) {
    (directory.join(format!("{}.log", Date::from_days(day))), day)
}

fn drain(queue: &Mutex<VecDeque<String>>, writer: &mut BufWriter<File>) {
    loop {
        let message = queue
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .pop_front();
        match message {
            Some(message) => {
                let _ = writeln!(writer, "{}", strip_ansi(&message));
            }
            None => break,
        }
    }
    let _ = writer.flush();
}

fn run(target: &Target, queue: &Mutex<VecDeque<String>>, running: &AtomicBool) {
    let today = || time::millis().div_euclid(MILLIS_IN_DAY);
    let (path, mode, mut day) = match target {
        Target::Fixed(path, mode) => (path.clone(), *mode, None),
        Target::Daily(directory) => {
            let (path, day) = day_file(directory, today());
            (path, Mode::Append, Some(day))
        }
    };
    let mut writer = match open(&path, mode) {
        Ok(writer) => writer,
        Err(error) => {
            eprintln!("[FileChannel] Falha ao abrir {}: {error}", path.display());
            return;
        }
    };
    while running.load(Ordering::SeqCst) {
        if let (Target::Daily(directory), Some(current)) = (target, day)
            && today() != current
        {
            let _ = writer.flush();
            let (path, next) = day_file(directory, today());
            match open(&path, Mode::Append) {
                Ok(next_writer) => writer = next_writer,
                Err(error) => eprintln!("[FileChannel] Falha ao abrir {}: {error}", path.display()),
            }
            day = Some(next);
        }
        drain(queue, &mut writer);
        thread::park_timeout(Duration::from_millis(100));
    }
    drain(queue, &mut writer);
}

/// Log em um arquivo. Acrescenta por padrão ([`Mode::Truncate`] começa vazio).
pub struct FileChannel(Worker);

impl FileChannel {
    /// Canal em `path`, em modo [`Mode::Append`].
    pub fn new(path: impl AsRef<Path>) -> Self {
        Self::with_mode(path, Mode::Append)
    }

    /// Canal em `path` no modo dado.
    pub fn with_mode(path: impl AsRef<Path>, mode: Mode) -> Self {
        let path = path.as_ref().to_path_buf();
        let name = format!(
            "FileChannel[{}]",
            path.file_name().unwrap_or_default().to_string_lossy()
        );
        Self(Worker::start(&name, Target::Fixed(path, mode)))
    }

    /// Escreve o que está na fila e fecha o arquivo (espera até 2 s); depois disso nada mais é escrito.
    pub fn close(&self) {
        self.0.stop(Duration::from_secs(2));
    }
}

impl LogChannel for FileChannel {
    fn write(&self, message: &str) {
        self.0.push(message);
    }
}

impl Drop for FileChannel {
    fn drop(&mut self) {
        self.close();
    }
}

/// Um arquivo por dia (`yyyy-MM-dd.log`, dia UTC) em um diretório.
pub struct RollingFileChannel(Worker);

impl RollingFileChannel {
    /// Canal que escreve em `directory`.
    pub fn new(directory: impl AsRef<Path>) -> Self {
        Self(Worker::start(
            "RollingFileChannel",
            Target::Daily(directory.as_ref().to_path_buf()),
        ))
    }

    /// Escreve o que está na fila e fecha o arquivo; depois disso nada mais é escrito.
    pub fn close(&self) {
        self.0.stop(Duration::from_secs(2));
    }
}

impl LogChannel for RollingFileChannel {
    fn write(&self, message: &str) {
        self.0.push(message);
    }
}

impl Drop for RollingFileChannel {
    fn drop(&mut self) {
        self.close();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "br-commons-{name}-{}-{}",
            std::process::id(),
            time::millis()
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn strips_csi_sequences_only() {
        assert_eq!(strip_ansi("\x1b[1;32mINFO   \x1b[0m ok"), "INFO    ok");
        assert_eq!(strip_ansi("a\u{1b}b"), "a\u{1b}b");
        assert_eq!(strip_ansi("sem cor"), "sem cor");
    }

    /// Regressão (C13): o arquivo era truncado ao abrir e as últimas mensagens se perdiam no fim.
    #[test]
    fn file_channel_appends_and_drains_on_close() {
        let dir = temp_dir("append");
        let file = dir.join("app.log");
        fs::write(&file, "previous run\n").unwrap();

        let channel = FileChannel::new(&file);
        channel.write("last words");
        channel.close();

        let content = fs::read_to_string(&file).unwrap();
        assert!(content.starts_with("previous run\n"), "{content}");
        assert!(content.contains("last words"), "{content}");
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn file_channel_can_still_truncate_and_strips_colors() {
        let dir = temp_dir("truncate");
        let file = dir.join("fresh.log");
        fs::write(&file, "previous run\n").unwrap();

        let channel = FileChannel::with_mode(&file, Mode::Truncate);
        channel.write("\x1b[1;31monly this\x1b[0m");
        channel.close();

        assert_eq!(fs::read_to_string(&file).unwrap().trim(), "only this");
        fs::remove_dir_all(dir).unwrap();
    }

    /// Regressão (C12): o laço dependia de `RT.running`; criado antes do runtime, nunca escrevia.
    #[test]
    fn rolling_channel_writes_without_a_runtime_and_drains_on_close() {
        let dir = temp_dir("rolling");
        let channel = RollingFileChannel::new(&dir);
        channel.write("rolled");
        channel.close();

        let day = Date::from_days(time::millis().div_euclid(MILLIS_IN_DAY));
        let file = dir.join(format!("{day}.log"));
        assert!(fs::read_to_string(file).unwrap().contains("rolled"));
        fs::remove_dir_all(dir).unwrap();
    }
}
