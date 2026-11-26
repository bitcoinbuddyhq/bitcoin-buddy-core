//! `bitcoin-buddy` is the bot. `bitcoin-buddy dev` runs it against a fake signal-cli, and
//! `bitcoin-buddy client` is a terminal on that fake.

use std::error::Error;
use std::io;
use std::path::Path;
use std::process::ExitCode;

use bitcoin_buddy::adapters::signal_cli::{self, LoopbackUrl, SignalCli};
use bitcoin_buddy::application::Bb;
use bitcoin_buddy::bot;
use bitcoin_buddy::dev::{FakeSignalCli, terminal};
use tokio::io::{BufReader, stdin, stdout};

const DEV_URL: &str = "tcp://127.0.0.1:8765";
const DATA_FOLDER: &str = ".bitcoin-buddy";
const DEV_DATA_FOLDER: &str = ".bitcoin-buddy-dev";
const P2: &str = "+910000000000";
const USAGE: &str = "\
usage: bitcoin-buddy [--signal-cli <loopback-url>]
       bitcoin-buddy dev
       bitcoin-buddy client <signal-number>";

#[tokio::main]
async fn main() -> ExitCode {
    match run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("{err}");
            ExitCode::FAILURE
        }
    }
}

async fn run() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>()
        .as_slice()
    {
        [] => serve(LoopbackUrl::default(), open_bb(DATA_FOLDER)?).await,
        ["--signal-cli", url] => serve(url.parse()?, open_bb(DATA_FOLDER)?).await,
        ["dev"] => {
            let bb = open_bb(DEV_DATA_FOLDER)?;
            let fake = match FakeSignalCli::bind(DEV_URL.parse()?, P2.parse()?).await {
                Err(err) if err.kind() == io::ErrorKind::AddrInUse => {
                    return Err(format!(
                        "{DEV_URL} is in use: another `bitcoin-buddy dev` may be running"
                    )
                    .into());
                }
                bound => bound?,
            };
            println!("{}", fake.url());
            serve(fake.url(), bb).await
        }
        ["client", number] => {
            let signal = match SignalCli::connect_as(DEV_URL.parse()?, number.parse()?).await {
                Err(signal_cli::Error::Io(err))
                    if err.kind() == io::ErrorKind::ConnectionRefused =>
                {
                    return Err(format!(
                        "nothing listens at {DEV_URL}: start `bitcoin-buddy dev` first"
                    )
                    .into());
                }
                connected => connected?,
            };
            terminal::run(signal, P2.parse()?, BufReader::new(stdin()), stdout()).await?;
            Ok(())
        }
        _ => Err(USAGE.into()),
    }
}

fn open_bb(folder: &str) -> Result<Bb, Box<dyn Error>> {
    let home = std::env::var_os("HOME").ok_or("HOME is not set")?;
    let folder = Path::new(&home).join(folder);
    std::fs::create_dir_all(&folder)?;
    Ok(Bb::open(&folder.join("bitcoin-buddy.db"))?)
}

async fn serve(url: LoopbackUrl, bb: Bb) -> Result<(), Box<dyn Error>> {
    let Err(err) = bot::serve(SignalCli::connect(url).await?, bb).await;
    Err(err.into())
}
