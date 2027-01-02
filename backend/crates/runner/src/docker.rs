//! Makes sandboxes: containers under gVisor, in a Docker daemon that exists for nothing else
//! (docker/sandbox-host).

mod config;
mod engine;
mod stream;

use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use http::StatusCode;
use katalab_core::check::{self, Command, Outcome, Place, Sandbox};
use katalab_core::kernel::{Result, async_trait, fault};
use serde::Deserialize;
use serde::de::IgnoredAny;
use serde_json::json;
use tokio::runtime::Handle;
use tokio::task::JoinHandle;
use tokio::time::{Instant, sleep, timeout, timeout_at};
use uuid::Uuid;

use config::config;
use engine::{Engine, Problem};
use stream::{Limited, talk, with_files};

/// Names the runner that a sandbox belongs to.
const LABEL: &str = "katalab.runner";

/// What is said of time that is over.
const TOO_LATE: &str = "context deadline exceeded";

/// Of one sandbox.
#[derive(Clone, Debug)]
pub struct Limits {
    /// In bytes.
    pub memory: i64,
    pub cpus: f64,
    pub processes: i64,
    /// In bytes, of /tmp; counts as memory too.
    pub disk: i64,
}

/// Implements [`check::Sandboxes`].
pub struct Sandboxes {
    engine: Arc<Engine>,
    limits: Limits,
    runner: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Listed {
    id: String,
    created: i64,
}

impl Sandboxes {
    /// Uses the daemon at `host` (unix:///…). `runner` names this runner, so that it only
    /// cleans up after itself.
    pub fn new(host: &str, runner: &str, limits: Limits) -> Result<Sandboxes> {
        Ok(Sandboxes {
            engine: Arc::new(Engine::new(host)?),
            limits,
            runner: runner.to_owned(),
        })
    }

    async fn mine(&self) -> Result<Vec<Listed>, Problem> {
        let label = format!("{LABEL}={}", self.runner);
        let filters = json!({"label": {label: true}}).to_string();
        let query = [("all", "1"), ("filters", filters.as_str())];
        let list: Option<Vec<Listed>> = self.engine.get("/containers/json", &query).await?;
        Ok(list.unwrap_or_default())
    }

    /// Removes sandboxes that are older than any job can be: what an earlier life of this
    /// runner left behind, or a failed removal. Only finding them has to end in time.
    pub async fn clean(&self, until: Instant, age: Duration) -> Result<()> {
        let list = timeout_at(until, self.mine()).await;
        let list = list.map_err(|_| fault(TOO_LATE))??;
        let now = SystemTime::now().duration_since(UNIX_EPOCH)?;
        let mut stay = Vec::new();
        for c in list {
            let created = Duration::from_secs(c.created.try_into().unwrap_or(0));
            if now.saturating_sub(created) < age {
                continue;
            }
            if let Err(e) = self.container(c.id, None).end().await? {
                stay.push(e.to_string());
            }
        }
        if stay.is_empty() {
            Ok(())
        } else {
            Err(fault(stay.join("\n")))
        }
    }

    /// Starts a sandbox and returns the kernel it sees, which must be gVisor's.
    pub async fn prove(&self) -> Result<String> {
        let sandbox = self.launch(None).await?;
        let look = Command {
            args: ["cat", "/proc/version"].map(str::to_owned).to_vec(),
            files: Vec::new(),
            max_output: 1 << 10,
            within: Duration::from_secs(20),
        };
        let out = sandbox.run(look).await;
        Box::new(sandbox).remove().await?;
        let out = out?;
        if out.timeout {
            return Err(fault(TOO_LATE));
        }
        let kernel = String::from_utf8_lossy(&out.output).trim().to_owned();
        if out.exit_code != 0 || !kernel.contains("gvisor") {
            return Err(fault(format!(
                "the sandbox does not run under gVisor but under {kernel:?}"
            )));
        }
        Ok(kernel)
    }

    fn container(&self, id: String, place: Option<Place>) -> Container {
        Container {
            engine: self.engine.clone(),
            tasks: Handle::current(),
            left: Some((id, place)),
        }
    }

    async fn launch(&self, place: Option<Place>) -> Result<Container> {
        let name = format!("kl-{}", Uuid::new_v4().simple());
        let config = config(&self.runner, &self.limits);
        // From here on it is removed, whatever happens.
        let sandbox = self.container(name, place);
        // In a task of its own, which does not end together with the caller: the daemon
        // would go on, and the container would appear after it was removed. If nobody takes
        // the sandbox any more, it is dropped, and so removed.
        let started = tokio::spawn(async move {
            let id = sandbox.id();
            let start = async {
                let query = [("name", id)];
                let path = "/containers/create";
                let _: IgnoredAny = sandbox.engine.make(path, &query, &config).await?;
                sandbox
                    .engine
                    .post(&format!("/containers/{id}/start"))
                    .await
            };
            let why = match timeout(Duration::from_secs(30), start).await {
                Ok(Ok(())) => return Ok(sandbox),
                Ok(Err(e)) => format!("start sandbox: {e}"),
                Err(_) => format!("start sandbox: {TOO_LATE}"),
            };
            Err(fault(match Box::new(sandbox).remove().await {
                Ok(()) => why,
                Err(e) => format!("{why}\n{e}"),
            }))
        });
        started.await?
    }
}

#[async_trait]
impl check::Sandboxes for Sandboxes {
    async fn start(&self, place: Place) -> Result<Box<dyn Sandbox>> {
        Ok(Box::new(self.launch(Some(place)).await?))
    }

    async fn count(&self) -> Result<usize> {
        Ok(self.mine().await?.len())
    }
}

/// Of a container that is there, or is about to be. It is removed when this is dropped, by a
/// task that needs nobody to wait for it.
struct Container {
    engine: Arc<Engine>,
    tasks: Handle,
    /// Its id or name, and the place it takes. None once the removal has begun.
    left: Option<(String, Option<Place>)>,
}

impl Drop for Container {
    fn drop(&mut self) {
        if self.left.is_some() {
            let gone = self.end();
            self.tasks.spawn(async move {
                if let Ok(Err(e)) = gone.await {
                    tracing::error!(error = %e, "remove sandbox");
                }
            });
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Inspected {
    state: Option<State>,
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct State {
    running: bool,
    #[serde(rename = "OOMKilled")]
    oom_killed: bool,
}

#[derive(Deserialize)]
struct Made {
    #[serde(rename = "Id")]
    id: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Execution {
    running: bool,
    exit_code: Option<i32>,
}

impl Container {
    fn id(&self) -> &str {
        self.left.as_ref().map_or("", |(id, _)| id)
    }

    /// Begins to remove it. The place is free once it is gone.
    fn end(&mut self) -> JoinHandle<Result<(), Problem>> {
        let engine = self.engine.clone();
        let left = self.left.take();
        self.tasks.spawn(async move {
            let Some((id, place)) = left else {
                return Ok(());
            };
            let path = format!("/containers/{id}");
            let query = [("force", "1"), ("v", "1")];
            let gone = timeout(Duration::from_secs(20), engine.delete(&path, &query)).await;
            drop(place);
            match gone {
                Ok(Err(p)) if p.status == Some(StatusCode::NOT_FOUND) => Ok(()),
                Ok(done) => done,
                Err(_) => Err(Problem::new(TOO_LATE)),
            }
        })
    }

    async fn state(&self) -> Result<State, Problem> {
        let path = format!("/containers/{}/json", self.id());
        let c: Inspected = self.engine.get(&path, &[]).await?;
        Ok(c.state.unwrap_or_default())
    }

    /// Returns the exit code. What the command writes is in `out`, whatever happens.
    async fn exec(&self, c: &Command, out: &mut Limited) -> Result<i32> {
        let (args, stdin) = with_files(&c.args, &c.files)?;
        let request = json!({
            "User": "", "Privileged": false, "Tty": false, "DetachKeys": "", "Env": null, "WorkingDir": "",
            "AttachStdin": stdin.is_some(), "AttachStdout": true, "AttachStderr": true, "Cmd": args,
        });
        let path = format!("/containers/{}/exec", self.id());
        let Made { id } = self.engine.make(&path, &[], &request).await?;
        let begin = json!({"Detach": false, "Tty": false});
        let stream = self
            .engine
            .attach(&format!("/exec/{id}/start"), &begin)
            .await?;
        talk(stream, stdin, out).await?;
        // The output ends a moment before the exit code is known.
        loop {
            let e: Execution = self.engine.get(&format!("/exec/{id}/json"), &[]).await?;
            if !e.running {
                return Ok(e.exit_code.unwrap_or(0));
            }
            sleep(Duration::from_millis(5)).await;
        }
    }
}

#[async_trait]
impl Sandbox for Container {
    /// Giving up a command does not end it; the removal does.
    async fn run(&self, c: Command) -> Result<Outcome> {
        let start = Instant::now();
        let until = start + c.within;
        let mut out = Limited::new(c.max_output);
        let ended = timeout_at(until, self.exec(&c, &mut out)).await;
        let mut res = Outcome {
            exit_code: -1,
            output: out.kept,
            overflow: out.over,
            timeout: ended.is_err(),
            duration: start.elapsed(),
        };
        match ended {
            Ok(Ok(code)) => res.exit_code = code,
            Ok(Err(e)) if !res.overflow => {
                // A program can bring down its own sandbox, by memory or processes. That is
                // its failure, not ours.
                match timeout_at(until, self.state()).await {
                    Ok(Ok(state)) if !state.running => {}
                    Ok(_) => return Err(e),
                    Err(_) => res.timeout = true,
                }
            }
            _ => {}
        }
        Ok(res)
    }

    /// Docker notes a kill for memory a little after the process has died; measured on
    /// 2026-12-17, one in six checks came too early. So a killed command gets up to a second.
    async fn out_of_memory(&self, killed: bool) -> Result<bool> {
        for _ in 0..20 {
            let oom = self.state().await?.oom_killed;
            if oom || !killed {
                return Ok(oom);
            }
            sleep(Duration::from_millis(50)).await;
        }
        Ok(self.state().await?.oom_killed)
    }

    async fn remove(mut self: Box<Self>) -> Result<()> {
        Ok(self.end().await??)
    }
}
