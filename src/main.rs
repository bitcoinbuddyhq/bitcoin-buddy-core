//! `bitcoin-buddy` is the bot. `bitcoin-buddy dev` runs it against a fake signal-cli, and
//! `bitcoin-buddy client` is a terminal on that fake.

use std::error::Error;
use std::fs::{File, TryLockError};
use std::io;
use std::path::Path;
use std::process::ExitCode;

use bitcoin_buddy::adapters::clock::SystemClock;
use bitcoin_buddy::adapters::price_oracle::NoSpot;
use bitcoin_buddy::adapters::signal_cli::{self, LoopbackUrl, SignalCli};
use bitcoin_buddy::application::Bb;
use bitcoin_buddy::bot;
use bitcoin_buddy::dev::{FakeSignalCli, FixedSpot, terminal};
use bitcoin_buddy::domain::money::FiatPerBitcoin;
use bitcoin_buddy::ports::PriceOracle;
use tokio::io::{BufReader, stdin, stdout};

const DEV_URL: &str = "tcp://127.0.0.1:8765";
const DATA_FOLDER: &str = ".bitcoin-buddy";
const DEV_DATA_FOLDER: &str = ".bitcoin-buddy-dev";
const P2: &str = "+910000000000";
const ALREADY_RUNNING: &str = "BB is already running for this data directory.";
const USAGE: &str = "\
usage: bitcoin-buddy [--signal-cli <loopback-url>]
       bitcoin-buddy dev [--spot <fiat-per-bitcoin>]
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
        [] => {
            let (_lock, bb) = open_bb(DATA_FOLDER)?;
            serve(LoopbackUrl::default(), bb, NoSpot).await
        }
        ["--signal-cli", url] => {
            let url = url.parse()?;
            let (_lock, bb) = open_bb(DATA_FOLDER)?;
            serve(url, bb, NoSpot).await
        }
        ["dev"] => dev(NoSpot).await,
        ["dev", "--spot", spot] => {
            let spot = FiatPerBitcoin::per_bitcoin(spot.parse::<u64>()?.into())?;
            dev(FixedSpot::new(Some(spot))).await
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

/// The returned file holds the folder's lock until it is dropped.
fn open_bb(folder: &str) -> Result<(File, Bb), Box<dyn Error>> {
    let home = std::env::var_os("HOME").ok_or("HOME is not set")?;
    let folder = Path::new(&home).join(folder);
    std::fs::create_dir_all(&folder)?;
    let lock = File::create(folder.join("bitcoin-buddy.lock"))?;
    match lock.try_lock() {
        Ok(()) => Ok((lock, Bb::open(&folder.join("bitcoin-buddy.db"))?)),
        Err(TryLockError::WouldBlock) => Err(ALREADY_RUNNING.into()),
        Err(TryLockError::Error(err)) => Err(err.into()),
    }
}

async fn dev(oracle: impl PriceOracle) -> Result<(), Box<dyn Error>> {
    let (_lock, bb) = open_bb(DEV_DATA_FOLDER)?;
    let fake = match FakeSignalCli::bind(DEV_URL.parse()?, P2.parse()?).await {
        Err(err) if err.kind() == io::ErrorKind::AddrInUse => {
            return Err(
                format!("{DEV_URL} is in use: another `bitcoin-buddy dev` may be running").into(),
            );
        }
        bound => bound?,
    };
    println!("{}", fake.url());
    serve(fake.url(), bb, oracle).await
}

async fn serve(url: LoopbackUrl, bb: Bb, oracle: impl PriceOracle) -> Result<(), Box<dyn Error>> {
    let Err(err) = bot::serve(SignalCli::connect(url).await?, bb, SystemClock, oracle).await;
    Err(err.into())
}
