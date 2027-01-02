//! Every setting of katalab-runner; docu/configuration.md describes them.

use std::time::Duration;

use katalab_core::kernel::{Result, fault};

/// What comes from `KATALAB_RUNNER_*` environment variables.
#[derive(Clone, Debug)]
pub struct Config {
    pub addr: String,
    pub token: String,
    pub docker_host: String,
    pub name: String,
    pub capacity: usize,
    pub memory_mb: u32,
    pub disk_mb: u32,
    pub output_kb: usize,
    pub processes: u32,
    pub cpus: f64,
    pub build_time: Duration,
    pub run_time: Duration,
}

/// Where the service listens, also for `healthcheck`, which needs no more.
pub fn addr(get: impl Fn(&str) -> Option<String>) -> String {
    let addr = get("KATALAB_RUNNER_ADDR").filter(|v| !v.is_empty());
    let addr = addr.unwrap_or_else(|| ":8821".into());
    match addr.strip_prefix(':') {
        Some(port) => format!("0.0.0.0:{port}"),
        None => addr,
    }
}

impl Config {
    /// Reads the process environment.
    pub fn from_env() -> Result<Config> {
        Config::load(|name| std::env::var(name).ok())
    }

    /// Reads `KATALAB_RUNNER_*` variables through `get`.
    pub fn load(get: impl Fn(&str) -> Option<String>) -> Result<Config> {
        let text = |name: &str, default: &str| {
            let set = get(&format!("KATALAB_RUNNER_{name}")).filter(|v| !v.is_empty());
            set.unwrap_or_else(|| default.to_owned())
        };
        let mut wrong = Vec::new();
        let mut number = |name: &str, default: &str, low: f64, high: f64| match text(name, default)
            .parse::<f64>()
        {
            Ok(v) if (low..=high).contains(&v) => v,
            _ => {
                wrong.push(format!(
                    "KATALAB_RUNNER_{name} must be a number from {low} to {high}"
                ));
                low
            }
        };
        let config = Config {
            addr: addr(&get),
            token: text("TOKEN", ""),
            name: text("NAME", "runner"),
            docker_host: text("DOCKER_HOST", "unix:///run/sandbox/docker.sock"),
            // What is behind the point does not count, as ever.
            capacity: number("CAPACITY", "8", 1.0, 256.0) as usize,
            memory_mb: number("MEMORY_MB", "512", 128.0, 8192.0) as u32,
            disk_mb: number("DISK_MB", "64", 16.0, 4096.0) as u32,
            output_kb: number("OUTPUT_KB", "64", 1.0, 1024.0) as usize,
            processes: number("PROCESSES", "128", 32.0, 4096.0) as u32,
            cpus: number("CPUS", "1", 0.1, 16.0),
            build_time: Duration::from_secs_f64(number("BUILD_SECONDS", "20", 1.0, 120.0)),
            run_time: Duration::from_secs_f64(number("RUN_SECONDS", "10", 1.0, 120.0)),
        };
        if config.token.len() < 32 {
            wrong.push(
                "KATALAB_RUNNER_TOKEN must have at least 32 characters; runner and backend share it"
                    .into(),
            );
        }
        if wrong.is_empty() {
            Ok(config)
        } else {
            Err(fault(wrong.join("\n")))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TOKEN: &str = "development-only-runner-token-0000";

    fn load(set: &[(&str, &str)]) -> Result<Config> {
        Config::load(|name| {
            let found = set.iter().find(|(n, _)| *n == name);
            found.map(|(_, v)| (*v).to_owned())
        })
    }

    #[test]
    fn defaults() {
        let c = load(&[("KATALAB_RUNNER_TOKEN", TOKEN)]).unwrap();
        assert_eq!(c.addr, "0.0.0.0:8821");
        assert_eq!(c.docker_host, "unix:///run/sandbox/docker.sock");
        assert_eq!((c.name.as_str(), c.token.as_str()), ("runner", TOKEN));
        assert_eq!((c.capacity, c.memory_mb, c.disk_mb), (8, 512, 64));
        assert_eq!((c.output_kb, c.processes, c.cpus), (64, 128, 1.0));
        assert_eq!(c.build_time, Duration::from_secs(20));
        assert_eq!(c.run_time, Duration::from_secs(10));
    }

    #[test]
    fn what_is_set_counts() {
        let c = load(&[
            ("KATALAB_RUNNER_TOKEN", TOKEN),
            ("KATALAB_RUNNER_ADDR", "127.0.0.1:1"),
            ("KATALAB_RUNNER_NAME", "two"),
            ("KATALAB_RUNNER_CAPACITY", "2"),
            ("KATALAB_RUNNER_CPUS", "0.5"),
            ("KATALAB_RUNNER_RUN_SECONDS", "1.5"),
            ("KATALAB_RUNNER_DISK_MB", ""),
        ]);
        let c = c.unwrap();
        assert_eq!((c.addr.as_str(), c.name.as_str()), ("127.0.0.1:1", "two"));
        assert_eq!((c.capacity, c.cpus, c.disk_mb), (2, 0.5, 64));
        assert_eq!(c.run_time, Duration::from_millis(1500));
    }

    #[test]
    fn every_mistake_is_named() {
        let no = load(&[
            ("KATALAB_RUNNER_MEMORY_MB", "64"),
            ("KATALAB_RUNNER_CPUS", "many"),
            ("KATALAB_RUNNER_DISK_MB", "nan"),
            ("KATALAB_RUNNER_TOKEN", "short"),
        ]);
        let want = "KATALAB_RUNNER_MEMORY_MB must be a number from 128 to 8192
KATALAB_RUNNER_DISK_MB must be a number from 16 to 4096
KATALAB_RUNNER_CPUS must be a number from 0.1 to 16
KATALAB_RUNNER_TOKEN must have at least 32 characters; runner and backend share it";
        assert_eq!(no.unwrap_err().to_string(), want);
    }
}
