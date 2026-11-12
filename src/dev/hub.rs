//! One TCP connection is one Signal number.

use std::io::{self, BufRead, BufReader, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use crate::application::menu::{Menu, dispatch};

#[derive(Debug)]
#[must_use]
pub struct Hub {
    addr: SocketAddr,
    shutdown: Arc<AtomicBool>,
    join: Option<JoinHandle<io::Result<()>>>,
}

impl Hub {
    /// Listen on `addr`. Port `0` asks the OS for an ephemeral port.
    ///
    /// # Errors
    ///
    /// Returns an error when the address is already in use.
    pub fn bind(addr: SocketAddr) -> io::Result<Self> {
        let listener = TcpListener::bind(addr)?;
        let addr = listener.local_addr()?;
        // A blocking listener can only be woken by a connection, which needs a
        // free descriptor. Polling keeps shutdown independent of the file table.
        listener.set_nonblocking(true)?;
        let shutdown = Arc::new(AtomicBool::new(false));
        let flag = Arc::clone(&shutdown);
        let menu = Arc::new(Mutex::new(Menu::new()));
        let join = thread::Builder::new()
            .name("dev-hub".to_owned())
            .spawn(move || accept_loop(&listener, &menu, &flag, spawn_session))?;
        Ok(Self {
            addr,
            shutdown,
            join: Some(join),
        })
    }

    #[must_use]
    pub const fn local_addr(&self) -> SocketAddr {
        self.addr
    }

    /// Block until the hub stops.
    ///
    /// # Errors
    ///
    /// Returns the accept error that stopped the hub.
    pub fn wait(&mut self) -> io::Result<()> {
        let Some(join) = self.join.take() else {
            return Ok(());
        };
        match join.join() {
            Ok(result) => result,
            Err(_) => Err(io::Error::other("dev hub thread panicked")),
        }
    }
}

impl Drop for Hub {
    fn drop(&mut self) {
        self.shutdown.store(true, Ordering::SeqCst);
        if let Some(join) = self.join.take() {
            let _ = join.join();
        }
    }
}

/// A terminal connected to a [`Hub`].
#[derive(Debug)]
#[must_use]
pub struct Client {
    writer: TcpStream,
    reader: BufReader<TcpStream>,
}

impl Client {
    /// # Errors
    ///
    /// Returns an error when the hub is not listening.
    pub fn connect(addr: SocketAddr) -> io::Result<Self> {
        let stream = TcpStream::connect(addr)?;
        stream.set_nodelay(true)?;
        stream.set_read_timeout(Some(REPLY_TIMEOUT))?;
        let writer = stream.try_clone()?;
        Ok(Self {
            writer,
            reader: BufReader::new(stream),
        })
    }

    /// # Errors
    ///
    /// Returns an error when the hub does not answer `ok`.
    pub fn register(&mut self, signal_number: &str) -> io::Result<()> {
        writeln!(self.writer, "register {signal_number}")?;
        self.writer.flush()?;
        let mut line = String::new();
        self.reader.read_line(&mut line)?;
        if line.trim_end() == "ok" {
            Ok(())
        } else {
            Err(io::Error::other("hub did not accept the Signal number"))
        }
    }

    /// # Errors
    ///
    /// Returns an error when the hub closes the connection.
    pub fn send(&mut self, text: &str) -> io::Result<Option<String>> {
        writeln!(self.writer, "{text}")?;
        self.writer.flush()?;
        read_reply(&mut self.reader)
    }
}

fn accept_loop<S>(
    listener: &TcpListener,
    menu: &Arc<Mutex<Menu>>,
    shutdown: &AtomicBool,
    spawn: S,
) -> io::Result<()>
where
    S: Fn(TcpStream, Arc<Mutex<Menu>>) -> io::Result<()>,
{
    loop {
        if shutdown.load(Ordering::SeqCst) {
            return Ok(());
        }
        let stream = match listener.accept() {
            Ok((stream, _)) => stream,
            Err(err) => match accept_disposition(&err) {
                AcceptDisposition::Retry => continue,
                AcceptDisposition::Pause => {
                    thread::sleep(ACCEPT_PAUSE);
                    continue;
                }
                AcceptDisposition::Idle => {
                    thread::sleep(IDLE_POLL);
                    continue;
                }
                AcceptDisposition::Stop => return Err(err),
            },
        };
        if shutdown.load(Ordering::SeqCst) {
            return Ok(());
        }
        // A session that cannot start drops its connection. Like a full file
        // table, that pauses the hub instead of stopping it.
        if spawn(stream, Arc::clone(menu)).is_err() {
            thread::sleep(ACCEPT_PAUSE);
        }
    }
}

fn spawn_session(stream: TcpStream, menu: Arc<Mutex<Menu>>) -> io::Result<()> {
    thread::Builder::new()
        .name("dev-hub-session".to_owned())
        .spawn(move || {
            let _ = session(stream, &menu);
        })
        .map(drop)
}

const ACCEPT_PAUSE: Duration = Duration::from_millis(50);
const IDLE_POLL: Duration = Duration::from_millis(10);
const REPLY_TIMEOUT: Duration = Duration::from_secs(2);

enum AcceptDisposition {
    Retry,
    Pause,
    Idle,
    Stop,
}

fn accept_disposition(err: &io::Error) -> AcceptDisposition {
    // `ErrorKind::TooManyOpenFiles` is unstable. 23 is ENFILE, 24 is EMFILE.
    let too_many_open_files = matches!(err.raw_os_error(), Some(23 | 24));
    if too_many_open_files {
        return AcceptDisposition::Pause;
    }
    match err.kind() {
        // A non-blocking listener reports an empty queue this way. That is the
        // idle case, not a retry: it must not spin without yielding.
        io::ErrorKind::WouldBlock => AcceptDisposition::Idle,
        io::ErrorKind::Interrupted
        | io::ErrorKind::ConnectionAborted
        | io::ErrorKind::ConnectionReset => AcceptDisposition::Retry,
        io::ErrorKind::OutOfMemory => AcceptDisposition::Pause,
        _ => AcceptDisposition::Stop,
    }
}

fn session(stream: TcpStream, menu: &Mutex<Menu>) -> io::Result<()> {
    stream.set_nonblocking(false)?;
    stream.set_nodelay(true)?;
    let mut writer = stream.try_clone()?;
    let mut reader = BufReader::new(stream);
    let mut sender = None;
    let mut line = String::new();
    loop {
        line.clear();
        if reader.read_line(&mut line)? == 0 {
            return Ok(());
        }
        let text = line.trim_end_matches(['\r', '\n']);
        if let Some(sender) = sender.as_deref() {
            let reply = {
                let mut menu = menu.lock().expect("menu lock");
                dispatch(&mut menu, sender, text).map(str::to_owned)
            };
            write_reply(&mut writer, reply.as_deref())?;
            writer.flush()?;
            continue;
        }
        if let Some(number) = signal_number(text) {
            sender = Some(number.to_owned());
            writeln!(writer, "ok")?;
        } else {
            writeln!(writer, "no")?;
        }
        writer.flush()?;
    }
}

fn signal_number(line: &str) -> Option<&str> {
    let number = line.strip_prefix("register ")?.trim();
    let digits = number.strip_prefix('+')?;
    (!digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit())).then_some(number)
}

/// A blank line ends a reply. A reply line that is empty or starts with `.`
/// gets one more `.` in front, so no reply line is ever blank on the wire.
fn write_reply(writer: &mut impl Write, reply: Option<&str>) -> io::Result<()> {
    if let Some(text) = reply {
        for line in text.split('\n') {
            if line.is_empty() || line.starts_with('.') {
                writeln!(writer, ".{line}")?;
            } else {
                writeln!(writer, "{line}")?;
            }
        }
    }
    writeln!(writer)
}

fn read_reply(reader: &mut impl BufRead) -> io::Result<Option<String>> {
    let mut lines = Vec::new();
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line)? == 0 {
            return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "hub closed"));
        }
        if line == "\n" || line == "\r\n" {
            break;
        }
        if line.ends_with('\n') {
            line.pop();
            if line.ends_with('\r') {
                line.pop();
            }
        }
        if line.starts_with('.') {
            line.remove(0);
        }
        lines.push(line);
    }
    if lines.is_empty() {
        Ok(None)
    } else {
        Ok(Some(lines.join("\n")))
    }
}

#[cfg(test)]
mod tests {
    use std::io::{self, BufReader, Error, ErrorKind};
    use std::net::{TcpListener, TcpStream};
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex};
    use std::thread;
    use std::time::{Duration, Instant};

    use super::{
        AcceptDisposition, IDLE_POLL, Menu, accept_disposition, accept_loop, read_reply,
        write_reply,
    };

    fn round_trip(reply: Option<&str>) -> io::Result<Option<String>> {
        let mut wire = Vec::new();
        write_reply(&mut wire, reply)?;
        read_reply(&mut BufReader::new(wire.as_slice()))
    }

    #[test]
    fn a_blank_line_inside_a_reply_does_not_end_it() -> io::Result<()> {
        let reply = "first\n\n.dot\n..two\nlast";
        assert_eq!(round_trip(Some(reply))?.as_deref(), Some(reply));
        Ok(())
    }

    #[test]
    fn no_reply_is_only_the_blank_line() -> io::Result<()> {
        let mut wire = Vec::new();
        write_reply(&mut wire, None)?;
        assert_eq!(wire, b"\n");
        assert_eq!(round_trip(None)?, None);
        Ok(())
    }

    #[test]
    fn a_session_that_cannot_start_pauses_and_the_hub_keeps_accepting() -> io::Result<()> {
        let listener = TcpListener::bind(("127.0.0.1", 0))?;
        listener.set_nonblocking(true)?;
        let addr = listener.local_addr()?;
        let shutdown = Arc::new(AtomicBool::new(false));
        let attempts = Arc::new(AtomicUsize::new(0));
        let flag = Arc::clone(&shutdown);
        let count = Arc::clone(&attempts);
        let menu = Arc::new(Mutex::new(Menu::new()));
        let join = thread::spawn(move || {
            accept_loop(&listener, &menu, &flag, move |_stream, _menu| {
                if count.fetch_add(1, Ordering::SeqCst) == 0 {
                    Err(Error::other("no thread"))
                } else {
                    Ok(())
                }
            })
        });

        let _first = TcpStream::connect(addr)?;
        let _second = TcpStream::connect(addr)?;
        let deadline = Instant::now() + Duration::from_secs(2);
        while attempts.load(Ordering::SeqCst) < 2 && Instant::now() < deadline {
            thread::sleep(IDLE_POLL);
        }
        shutdown.store(true, Ordering::SeqCst);

        assert_eq!(attempts.load(Ordering::SeqCst), 2);
        join.join().expect("accept thread")
    }

    #[test]
    fn an_abort_a_reset_or_an_interrupt_does_not_stop_the_hub() {
        for kind in [
            ErrorKind::ConnectionAborted,
            ErrorKind::ConnectionReset,
            ErrorKind::Interrupted,
        ] {
            assert!(
                matches!(
                    accept_disposition(&Error::new(kind, "retry")),
                    AcceptDisposition::Retry
                ),
                "{kind:?}"
            );
        }
    }

    #[test]
    fn an_empty_non_blocking_accept_is_idle_not_a_retry() {
        assert!(matches!(
            accept_disposition(&Error::new(ErrorKind::WouldBlock, "idle")),
            AcceptDisposition::Idle
        ));
    }

    #[test]
    fn too_many_open_files_or_out_of_memory_pauses() {
        assert!(matches!(
            accept_disposition(&Error::from_raw_os_error(23)),
            AcceptDisposition::Pause
        ));
        assert!(matches!(
            accept_disposition(&Error::from_raw_os_error(24)),
            AcceptDisposition::Pause
        ));
        assert!(matches!(
            accept_disposition(&Error::new(ErrorKind::OutOfMemory, "memory")),
            AcceptDisposition::Pause
        ));
    }

    #[test]
    fn any_other_accept_failure_stops_the_hub() {
        assert!(matches!(
            accept_disposition(&Error::new(ErrorKind::InvalidInput, "bad")),
            AcceptDisposition::Stop
        ));
    }
}
