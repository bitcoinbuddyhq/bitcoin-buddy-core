//! TCP dev hub on `127.0.0.1:8765`.

use std::io::{self, BufRead};
use std::net::SocketAddr;
use std::process::ExitCode;

use bitcoin_buddy::dev::hub::{Client, Hub};

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("{err}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> io::Result<()> {
    let mut args = std::env::args().skip(1);
    match args.next().as_deref() {
        None => serve(),
        Some("client") => {
            let Some(number) = args.next() else {
                return Err(io::Error::other("client needs a Signal number"));
            };
            if args.next().is_some() {
                return Err(io::Error::other("client takes one Signal number"));
            }
            talk(&number)
        }
        Some(_) => Err(io::Error::other(
            "usage: bitcoin-buddy [client <signal-number>]",
        )),
    }
}

fn serve() -> io::Result<()> {
    let mut hub = Hub::bind(SocketAddr::from(([127, 0, 0, 1], 8765)))?;
    println!("{}", hub.local_addr());
    hub.wait()
}

fn talk(number: &str) -> io::Result<()> {
    let mut client = Client::connect(SocketAddr::from(([127, 0, 0, 1], 8765)))?;
    client.register(number)?;
    let stdin = io::stdin();
    for line in stdin.lock().lines() {
        let line = line?;
        if line.is_empty() {
            continue;
        }
        if let Some(reply) = client.send(&line)? {
            println!("{reply}");
        }
    }
    Ok(())
}
