//! `bitcoin-buddy` is the bot. `bitcoin-buddy restore` installs a backup as its database.
//! `bitcoin-buddy dev` runs the bot against a fake signal-cli, and `bitcoin-buddy client` is a terminal
//! on that fake.

use std::error::Error;
use std::fs::{File, TryLockError};
use std::io;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use bitcoin_buddy::adapters::clock::SystemClock;
use bitcoin_buddy::adapters::electrum_rpc::ElectrumDaemon;
use bitcoin_buddy::adapters::price_oracle::{HttpPriceOracle, NoSpot};
use bitcoin_buddy::adapters::signal_cli::{self, LoopbackUrl, SignalCli};
use bitcoin_buddy::application::{self, Bb, NotRestored};
use bitcoin_buddy::bot;
use bitcoin_buddy::dev::{FakeSignalCli, FixedSpot, FixtureDaemon, terminal};
use bitcoin_buddy::domain::NotAMainnetAddress;
use bitcoin_buddy::domain::money::FiatPerBitcoin;
use bitcoin_buddy::ports::{ElectrumRpc, PriceOracle};
use tokio::io::{BufReader, stdin, stdout};

const DEV_URL: &str = "tcp://127.0.0.1:8765";
const DATA_FOLDER: &str = ".bitcoin-buddy";
const DEV_DATA_FOLDER: &str = ".bitcoin-buddy-dev";
const DATABASE: &str = "bitcoin-buddy.db";
/// Electrum's default data directory.
const ELECTRUM_FOLDER: &str = ".electrum";
const P2: &str = "+910000000000";
const ALREADY_RUNNING: &str = "BB is already running for this data directory.";
const NO_ELECTRUM: &str = "The Electrum daemon did not answer. The Electrum plugin stays on.";
const USAGE: &str = "\
usage: bitcoin-buddy [--data <folder>] [--signal-cli <loopback-url>]
       bitcoin-buddy restore <backup-file> [--data <folder>]
       bitcoin-buddy dev [--spot <fiat-per-bitcoin>] [--deposit-address <address>]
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
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let data = take_data(&mut args)?;
    let args: Vec<_> = args.iter().map(String::as_str).collect();
    match (args.as_slice(), data) {
        ([], data) => run_bot(LoopbackUrl::default(), data).await,
        (["--signal-cli", url], data) => run_bot(url.parse()?, data).await,
        (["restore", backup], data) => {
            let file = std::fs::read(backup).map_err(|err| format!("{backup}: {err}"))?;
            let folder = data_folder(data)?;
            std::fs::create_dir_all(&folder)?;
            // Restore enters the folder and names its files from there, so it still installs
            // into that folder once the folder is moved aside.
            std::env::set_current_dir(&folder)?;
            let _lock = lock(Path::new("."))?.ok_or(NotRestored::DatabaseThere)?;
            application::restore(Path::new(DATABASE), &file, io::stdin().lock())?;
            Ok(())
        }
        (["dev"], None) => dev(NoSpot, None).await,
        (["dev", "--spot", spot], None) => dev(fixed_spot(spot)?, None).await,
        (["dev", "--deposit-address", address], None) => {
            dev(NoSpot, Some(fixture_daemon(address)?)).await
        }
        (["dev", "--spot", spot, "--deposit-address", address], None) => {
            dev(fixed_spot(spot)?, Some(fixture_daemon(address)?)).await
        }
        (["client", number], None) => {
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

async fn run_bot(url: LoopbackUrl, data: Option<PathBuf>) -> Result<(), Box<dyn Error>> {
    let electrum = ElectrumDaemon::new(in_home(ELECTRUM_FOLDER)?);
    let (_lock, bb) = open_bb(&data_folder(data)?)?;
    serve(url, bb.with_electrum(electrum), HttpPriceOracle::default()).await
}

fn take_data(args: &mut Vec<String>) -> Result<Option<PathBuf>, &'static str> {
    let Some(at) = args.iter().position(|arg| arg == "--data") else {
        return Ok(None);
    };
    let folder = args.drain(at..(at + 2).min(args.len())).nth(1);
    match folder {
        Some(folder) if !args.iter().any(|arg| arg == "--data") => Ok(Some(folder.into())),
        _ => Err(USAGE),
    }
}

fn data_folder(data: Option<PathBuf>) -> Result<PathBuf, Box<dyn Error>> {
    data.map_or_else(|| in_home(DATA_FOLDER), Ok)
}

fn in_home(folder: &str) -> Result<PathBuf, Box<dyn Error>> {
    let home = std::env::var_os("HOME").ok_or("HOME is not set")?;
    Ok(Path::new(&home).join(folder))
}

/// The returned file holds the folder's lock until it is dropped.
fn open_bb(folder: &Path) -> Result<(File, Bb), Box<dyn Error>> {
    let lock = lock(folder)?.ok_or(ALREADY_RUNNING)?;
    Ok((lock, Bb::open(&folder.join(DATABASE))?))
}

/// Makes `folder` when it is missing and takes its lock, which the returned file holds until it
/// is dropped. `None` means another process holds that lock.
fn lock(folder: &Path) -> io::Result<Option<File>> {
    std::fs::create_dir_all(folder)?;
    let lock = File::create(folder.join("bitcoin-buddy.lock"))?;
    match lock.try_lock() {
        Ok(()) => Ok(Some(lock)),
        Err(TryLockError::WouldBlock) => Ok(None),
        Err(TryLockError::Error(err)) => Err(err),
    }
}

fn fixed_spot(spot: &str) -> Result<FixedSpot, Box<dyn Error>> {
    let spot = FiatPerBitcoin::per_bitcoin(spot.parse::<u64>()?.into())?;
    Ok(FixedSpot::new(Some(spot)))
}

/// A daemon that gives `address` as each deposit address, and signs each payout with an on-chain
/// fee of 2,000 sats.
fn fixture_daemon(address: &str) -> Result<FixtureDaemon, String> {
    let address = address
        .parse()
        .map_err(|NotAMainnetAddress| format!("{address} is not a mainnet address"))?;
    let daemon = FixtureDaemon::new(Some(address));
    daemon.signs_each_with(2_000.into());
    Ok(daemon)
}

/// `daemon` turns the Electrum plugin on. Without one, the plugin stays as P2 set it, and no daemon
/// answers.
async fn dev(
    oracle: impl PriceOracle,
    daemon: Option<FixtureDaemon>,
) -> Result<(), Box<dyn Error>> {
    let (_lock, bb) = open_bb(&in_home(DEV_DATA_FOLDER)?)?;
    let fake = match FakeSignalCli::bind(DEV_URL.parse()?, P2.parse()?).await {
        Err(err) if err.kind() == io::ErrorKind::AddrInUse => {
            return Err(
                format!("{DEV_URL} is in use: another `bitcoin-buddy dev` may be running").into(),
            );
        }
        bound => bound?,
    };
    println!("{}", fake.url());
    match daemon {
        None => serve(fake.url(), bb, oracle).await,
        Some(daemon) => {
            let mut bb = bb.with_electrum(daemon);
            bb.turn_on_electrum()?;
            serve(fake.url(), bb, oracle).await
        }
    }
}

async fn serve(
    url: LoopbackUrl,
    bb: Bb<impl ElectrumRpc>,
    oracle: impl PriceOracle,
) -> Result<(), Box<dyn Error>> {
    let signal = SignalCli::connect(url).await?;
    if bb.electrum_is_on_with_no_answer()? {
        eprintln!("{NO_ELECTRUM}");
    }
    let Err(err) = bot::serve(signal, bb, SystemClock, oracle).await;
    Err(err.into())
}
