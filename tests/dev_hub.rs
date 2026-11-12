use std::io::{self, BufRead, BufReader, Write};
use std::net::{SocketAddr, TcpStream};
use std::time::Duration;

use bitcoin_buddy::dev::hub::Hub;

const SENDER: &str = "+910000000001";
const REPLY_TIMEOUT: Duration = Duration::from_secs(2);

const MAIN_MENU: &str = "\
1. Buy
2. Check bitcoin price
3. Purchases
4. FAQ
5. More
0. Back to chat";

#[test]
fn trade_shows_the_p1_menu() -> io::Result<()> {
    let hub = Hub::bind(SocketAddr::from(([127, 0, 0, 1], 0)))?;
    let stream = TcpStream::connect(hub.local_addr())?;
    stream.set_read_timeout(Some(REPLY_TIMEOUT))?;
    stream.set_nodelay(true)?;
    let mut writer = stream.try_clone()?;
    let mut reader = BufReader::new(stream);

    writeln!(writer, "register {SENDER}")?;
    writer.flush()?;
    expect_line(&mut reader, "ok")?;

    writeln!(writer, "trade")?;
    writer.flush()?;
    let reply = read_reply(&mut reader)?;
    assert_eq!(reply.as_deref(), Some(MAIN_MENU));
    Ok(())
}

#[test]
fn a_register_line_without_a_leading_plus_answers_no() -> io::Result<()> {
    let hub = Hub::bind(SocketAddr::from(([127, 0, 0, 1], 0)))?;
    let stream = TcpStream::connect(hub.local_addr())?;
    stream.set_read_timeout(Some(REPLY_TIMEOUT))?;
    stream.set_nodelay(true)?;
    let mut writer = stream.try_clone()?;
    let mut reader = BufReader::new(stream);

    writeln!(writer, "register 910000000001")?;
    writer.flush()?;
    expect_line(&mut reader, "no")?;
    Ok(())
}

#[test]
fn text_with_no_reply_is_only_a_blank_line() -> io::Result<()> {
    let hub = Hub::bind(SocketAddr::from(([127, 0, 0, 1], 0)))?;
    let stream = TcpStream::connect(hub.local_addr())?;
    stream.set_read_timeout(Some(REPLY_TIMEOUT))?;
    stream.set_nodelay(true)?;
    let mut writer = stream.try_clone()?;
    let mut reader = BufReader::new(stream);

    writeln!(writer, "register {SENDER}")?;
    writer.flush()?;
    expect_line(&mut reader, "ok")?;

    writeln!(writer, "zzz")?;
    writer.flush()?;
    let reply = read_reply(&mut reader)?;
    assert_eq!(reply, None);
    Ok(())
}

fn expect_line(reader: &mut BufReader<TcpStream>, expected: &str) -> io::Result<()> {
    let mut line = String::new();
    reader.read_line(&mut line)?;
    if line.trim_end() == expected {
        Ok(())
    } else {
        Err(io::Error::other(format!("expected {expected}")))
    }
}

fn read_reply(reader: &mut BufReader<TcpStream>) -> io::Result<Option<String>> {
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
