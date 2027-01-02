//! Runs the service.
//!
//! ```text
//! katalab serve                                migrate the database and serve
//! katalab migrate                              only migrate
//! katalab create-admin --email E --name N      print the first password
//!                      [--for 24h]             and let the account end by itself
//! katalab take-accounts-back                   keep all accounts here again
//! katalab healthcheck                          for the container, which has no curl
//! ```

use std::io::IsTerminal;
use std::process::ExitCode;
use std::time::Duration;

use connectrpc::server::ConnectionConfig;
use katalab_core::kernel::{Kind, Result, fault, refusal};
use katalab_server::config::{self, Config};
use katalab_server::{accounts, app, db, webui};
use time::format_description::well_known::Rfc3339;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::watch;

const USAGE: &str = "usage:
  katalab serve
  katalab migrate
  katalab create-admin --email <e-mail> --name <name> [--for <24h>]
  katalab take-accounts-back
  katalab healthcheck

Settings come from KATALAB_* environment variables (docu/configuration.md).";

/// The image tag; the Dockerfile sets it.
const VERSION: &str = match option_env!("VERSION") {
    Some(v) => v,
    None => "dev",
};

/// How long requests may go on after the signal to stop: long enough for a delivery that is
/// under way.
const PATIENCE: Duration = Duration::from_secs(15);

/// How long a connection may wait for its next request. A proxy in front gives one up after
/// 90 seconds; if we were faster, a request that it has just sent would be lost. hyper has one
/// time for this and for the head of a request.
const IDLE: Duration = Duration::from_secs(2 * 60);

#[tokio::main]
async fn main() -> ExitCode {
    let filter = tracing_subscriber::EnvFilter::try_from_default_env()
        // PostgreSQL's "already exists, skipping" at every start is no news.
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info,sqlx::postgres::notice=warn"));
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_writer(std::io::stderr)
        .with_ansi(std::io::stderr().is_terminal())
        .init();

    let args = std::env::args_os().skip(1);
    let args: Vec<String> = args.map(|a| a.to_string_lossy().into_owned()).collect();
    let (stop, stopping) = watch::channel(false);
    tokio::spawn(async move {
        stop_signal().await;
        stop.send_replace(true);
        stop.closed().await;
    });
    match run(&args, stopping).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("katalab: {e}");
            ExitCode::FAILURE
        }
    }
}

async fn run(args: &[String], stopping: watch::Receiver<bool>) -> Result<()> {
    let command = args.first().map_or("", String::as_str);
    let work = async {
        match command {
            "migrate" => {
                db::open(Config::from_env()?.database_url.reveal()).await?;
                println!("the database is up to date");
                Ok(())
            }
            "create-admin" => create_admin(&args[1..]).await,
            "healthcheck" => healthcheck().await,
            _ => Err(refusal(Kind::Invalid, USAGE)),
        }
    };
    match command {
        "serve" => serve(stopping).await,
        // To its end, for nobody sees these passwords again.
        "take-accounts-back" => take_accounts_back().await,
        _ => unless(stopping, work).await,
    }
}

/// Resolves when the program shall stop.
async fn stopped(mut stopping: watch::Receiver<bool>) {
    let _ = stopping.wait_for(|stop| *stop).await;
}

/// Gives up what has begun if the program shall stop.
async fn unless<T>(
    stopping: watch::Receiver<bool>,
    work: impl Future<Output = Result<T>>,
) -> Result<T> {
    tokio::select! {
        done = work => done,
        () = stopped(stopping) => Err(fault("interrupted")),
    }
}

/// The values of options such as `--email E`, `-email E` and `--email=E`, in the order of
/// `names`; empty: it is not there. What comes after them does not count.
fn options<const N: usize>(args: &[String], names: [&str; N]) -> Result<[String; N]> {
    let wrong = |msg: String| refusal(Kind::Invalid, format!("{msg}\n{USAGE}"));
    let mut values = names.map(|_| String::new());
    let mut args = args.iter();
    while let Some(option) = args.next().and_then(|a| a.strip_prefix('-')) {
        let option = option.strip_prefix('-').unwrap_or(option);
        if option.is_empty() {
            break;
        }
        let (name, value) = match option.split_once('=') {
            Some((name, value)) => (name, Some(value)),
            None => (option, None),
        };
        let Some(at) = names.iter().position(|n| *n == name) else {
            return Err(wrong(match name {
                "h" | "help" => "flag: help requested".into(),
                _ => format!("flag provided but not defined: -{name}"),
            }));
        };
        let value = value.or_else(|| args.next().map(String::as_str));
        let value = value.ok_or_else(|| wrong(format!("flag needs an argument: -{name}")))?;
        values[at] = value.to_owned();
    }
    Ok(values)
}

async fn create_admin(args: &[String]) -> Result<()> {
    let [email, name, lasts] = options(args, ["email", "name", "for"])?;
    let pool = db::open(Config::from_env()?.database_url.reveal()).await?;
    let service = accounts(&pool).await?;
    let (a, password) = service.create(&email, &name, true, &lasts).await?;
    println!(
        "admin {} created; password (shown once): {password}",
        a.email
    );
    if let Some(end) = a.ends_at {
        let end = end.replace_nanosecond(0)?.format(&Rfc3339)?;
        println!("the account ends at {end}");
    }
    Ok(())
}

/// For the day on which idp is given up, or gone.
async fn take_accounts_back() -> Result<()> {
    let pool = db::open(Config::from_env()?.database_url.reveal()).await?;
    // Also if it stopped in between: nobody sees these passwords again.
    let (accounts, done) = accounts(&pool).await?.take_all_back().await;
    let mut back = 0;
    for a in accounts {
        if a.password.is_empty() {
            println!(
                "{}: left alone, for another account here has this address",
                a.email
            );
            continue;
        }
        back += 1;
        println!("{}: {}", a.email, a.password);
    }
    println!("{back} accounts are kept here again; their new passwords are shown once");
    if done.is_ok() {
        println!(
            "the connection with idp is gone: take KATALAB_IDP out, if it is set, and start \
             KataLab again"
        );
    }
    done
}

async fn serve(stopping: watch::Receiver<bool>) -> Result<()> {
    let mut cfg = Config::from_env()?;
    cfg.version = VERSION.into();
    let begin = async {
        let pool = db::open(cfg.database_url.reveal()).await?;
        let web = webui::embedded();
        if web.is_none() {
            tracing::warn!("no web app built in; serving the API only");
        }
        let app = app(&cfg, pool.clone(), web, stopping.clone()).await?;
        Ok((pool, app, listen(&cfg.addr).await?))
    };
    let (pool, app, listener) = unless(stopping.clone(), begin).await?;
    tracing::info!(addr = %cfg.addr, version = VERSION, "katalab is listening");

    let work = tokio::spawn(app.work(stopping.clone()));
    // It puts a `connectrpc::PeerAddr` into each request.
    let server = connectrpc::axum::serve(listener, app.router)
        .with_connection_config(
            ConnectionConfig::new()
                .with_header_read_timeout(IDLE)
                .with_max_connection_idle(IDLE),
        )
        .with_graceful_shutdown(stopped(stopping.clone()));
    let patience = async {
        stopped(stopping.clone()).await;
        tokio::time::sleep(PATIENCE).await;
    };
    let served = tokio::select! {
        done = server => done.map_err(Into::into),
        () = patience => Err(fault("stopped with requests still open")),
    };
    if *stopping.borrow() {
        // It ends after what is under way.
        if let Err(e) = work.await {
            tracing::error!(error = %e, "the work that nobody asks for broke off");
        }
        pool.close().await;
    }
    served
}

/// A port alone means every address of the machine, IPv6 where there is one.
async fn listen(addr: &str) -> std::io::Result<TcpListener> {
    let Some(port) = addr.strip_prefix(':') else {
        return TcpListener::bind(addr).await;
    };
    // Windows would take IPv6 alone.
    if !cfg!(windows)
        && let Ok(both) = TcpListener::bind(format!("[::]:{port}")).await
    {
        return Ok(both);
    }
    TcpListener::bind(format!("0.0.0.0:{port}")).await
}

async fn stop_signal() {
    let interrupt = tokio::signal::ctrl_c();
    #[cfg(unix)]
    {
        let mut terminate =
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
                .expect("listen for SIGTERM");
        tokio::select! {
            _ = interrupt => {}
            _ = terminate.recv() => {}
        }
    }
    #[cfg(not(unix))]
    let _ = interrupt.await;
}

/// Asks the local service's /readyz.
async fn healthcheck() -> Result<()> {
    let addr = config::addr(|name| std::env::var(name).ok());
    let addr = match addr.strip_prefix(':') {
        Some(port) => format!("127.0.0.1:{port}"),
        None => addr,
    };
    let ask = async {
        let mut service = TcpStream::connect(&addr).await?;
        let request = format!("GET /readyz HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\n\r\n");
        service.write_all(request.as_bytes()).await?;
        let mut answer = Vec::new();
        service.read_to_end(&mut answer).await?;
        std::io::Result::Ok(String::from_utf8_lossy(&answer).into_owned())
    };
    let answer = tokio::time::timeout(Duration::from_secs(4), ask).await??;
    match answer.split(' ').nth(1).unwrap_or_default() {
        "200" => Ok(()),
        other => Err(refusal(
            Kind::Unavailable,
            format!("readyz answered {other}"),
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flags() {
        let options = |args: &str| {
            let args: Vec<String> = args.split(' ').map(str::to_owned).collect();
            options(&args, ["email", "name"]).map_err(|e| e.to_string())
        };
        let want = ["a@b.test".to_owned(), "Ada".to_owned()];
        for args in [
            "--email a@b.test --name Ada",
            "-name=Ada -email a@b.test",
            "--name x --name Ada --email=a@b.test more --x",
            "--name Ada --email a@b.test -- --x",
        ] {
            assert_eq!(options(args).as_ref(), Ok(&want), "{args}");
        }
        assert_eq!(options("more"), Ok([const { String::new() }; 2]));
        for (args, says) in [
            ("--mail a@b.test", "flag provided but not defined: -mail\n"),
            ("--email a@b.test --name", "flag needs an argument: -name\n"),
            ("--help", "flag: help requested\n"),
        ] {
            let e = options(args).unwrap_err();
            assert!(e.starts_with(says) && e.ends_with(USAGE), "{args}: {e}");
        }
    }
}
