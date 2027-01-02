//! Checks source texts in sandboxes. The backend calls it; docu/runner.md describes it.
//!
//! ```text
//! katalab-runner serve
//! katalab-runner healthcheck      for the container, which has no curl
//! ```

use std::convert::Infallible;
use std::io::IsTerminal;
use std::process::ExitCode;
use std::sync::Arc;
use std::time::Duration;

use connectrpc::server::ConnectionConfig;
use katalab_core::check::{self, Service};
use katalab_core::kernel::{Result, fault};
use katalab_runner::config::{self, Config};
use katalab_runner::docker::{self, Sandboxes};
use katalab_runner::rpc::{self, Handler};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::watch;
use tokio::time::{Instant, sleep, timeout_at};

const USAGE: &str = "usage: katalab-runner serve | healthcheck

Settings come from KATALAB_RUNNER_* environment variables (docu/configuration.md).";

/// The image tag; the Dockerfile sets it.
const VERSION: &str = match option_env!("VERSION") {
    Some(v) => v,
    None => "dev",
};

#[tokio::main]
async fn main() -> ExitCode {
    let filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info"));
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_writer(std::io::stderr)
        .with_ansi(std::io::stderr().is_terminal())
        .init();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let done = match args[..] {
        ["serve"] => serve().await,
        ["healthcheck"] => healthcheck().await,
        _ => Err(fault(USAGE)),
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("katalab-runner: {e}");
            ExitCode::FAILURE
        }
    }
}

async fn serve() -> Result<()> {
    let cfg = Config::from_env()?;
    let memory = i64::from(cfg.memory_mb) << 20;
    let sandbox = docker::Limits {
        memory,
        disk: i64::from(cfg.disk_mb) << 20,
        cpus: cfg.cpus,
        processes: cfg.processes.into(),
    };
    let sandboxes = Arc::new(Sandboxes::new(&cfg.docker_host, &cfg.name, sandbox)?);
    let limits = check::Limits {
        build_time: cfg.build_time,
        run_time: cfg.run_time,
        output: cfg.output_kb << 10,
        memory,
    };
    let oldest = cfg.build_time + cfg.run_time + Duration::from_secs(60);
    let service = Service::new(sandboxes.clone(), limits, cfg.capacity);
    let handler = Arc::new(Handler::new(service));
    let router = rpc::router(handler.clone(), &cfg.token);
    let listener = TcpListener::bind(&cfg.addr).await?;
    tracing::info!(addr = %cfg.addr, capacity = cfg.capacity, version = VERSION, "katalab-runner is listening");

    let (stop, stopping) = watch::channel(false);
    // The backend gives a quiet connection up after 90 seconds. Whoever closes first must not
    // be the runner, or a job now and then meets a closed door. hyper has one time for this and
    // for the head of a request.
    let idle = Duration::from_secs(120);
    let connections = ConnectionConfig::new()
        .with_header_read_timeout(idle)
        .with_max_connection_idle(idle);
    let server = connectrpc::axum::serve(listener, router)
        .with_connection_config(connections)
        .with_graceful_shutdown(async move {
            stop_signal().await;
            let _ = stop.send(true);
        });
    // Jobs under way may finish, and no sandbox of theirs stays.
    let served = async {
        server.await?;
        handler.service.idle().await;
        Ok(())
    };
    let stopped = async |patience| {
        let _ = stopping.clone().wait_for(|s| *s).await;
        sleep(patience).await;
    };
    // Here and not in a task of its own, so that nothing runs if it ever breaks.
    let watching = async {
        tokio::select! {
            () = stopped(Duration::ZERO) => std::future::pending().await,
            never = watch(&sandboxes, &handler, oldest) => never,
        }
    };
    tokio::select! {
        done = served => done,
        () = stopped(Duration::from_secs(25)) => Err(fault("context deadline exceeded")),
        never = watching => match never {},
    }
}

/// Proves once a minute that sandboxes run under gVisor, every two seconds while they do
/// not. It also removes sandboxes that should be gone.
async fn watch(sandboxes: &Sandboxes, handler: &Handler, oldest: Duration) -> Infallible {
    // At the start every sandbox is a leftover.
    let (mut age, mut last) = (Duration::ZERO, "?".to_owned());
    loop {
        let until = Instant::now() + Duration::from_secs(20);
        let proof = async {
            sandboxes.clean(until, age).await?;
            age = oldest;
            let proof = timeout_at(until, sandboxes.prove()).await;
            proof.unwrap_or_else(|_| Err(fault("context deadline exceeded")))
        };
        let proof = proof.await;
        handler.set_ready(&proof);
        let now = handler.ready();
        if now != last {
            tracing::info!(ready = proof.is_ok(), problem = %now, "isolation");
            last = now;
        }
        sleep(Duration::from_secs(if proof.is_ok() { 60 } else { 2 })).await;
    }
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
    let addr = config::addr(|name| std::env::var(name).ok()).replace("0.0.0.0:", "127.0.0.1:");
    let until = Instant::now() + Duration::from_secs(4);
    let ask = async {
        let mut c = TcpStream::connect(&addr).await?;
        c.write_all(b"GET /readyz HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")
            .await?;
        let mut answer = String::new();
        c.read_to_string(&mut answer).await?;
        std::io::Result::Ok(answer)
    };
    let answer = timeout_at(until, ask).await;
    let answer = answer.map_err(|_| fault("context deadline exceeded"))??;
    match answer.split(' ').nth(1) {
        Some("200") => Ok(()),
        status => {
            let status = status.unwrap_or("nothing");
            Err(fault(format!("readyz answered {status}")))
        }
    }
}
