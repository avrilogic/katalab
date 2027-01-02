//! What a sandbox is: the request that makes its container.

use serde_json::{Value, json};

use super::{LABEL, Limits};

/// What the sandbox host imports at its start.
const IMAGE: &str = "katalab-sandbox:current";

/// Named in every start. Without it the start fails; it never falls back to a container on
/// the host's kernel.
const RUNTIME: &str = "runsc";

/// What isolates a sandbox. Fields without a comment have the value that means "nothing
/// special", as Docker's own client sends them; tests/requests.rs compares it.
pub fn config(runner: &str, limits: &Limits) -> Value {
    let tmpfs = format!("rw,exec,nosuid,nodev,mode=1777,size={}", limits.disk);
    json!({
        "Image": IMAGE,
        // Nobody.
        "User": "65534:65534",
        "WorkingDir": "/tmp",
        // Ends by itself, should the runner die for good.
        "Entrypoint": ["sleep", "600"],
        "Labels": {LABEL: runner},
        "Env": [
            "HOME=/tmp", "TMPDIR=/tmp", "LANG=C.UTF-8",
            // As clings.py sets them; leaks are found by its own header.
            "ASAN_OPTIONS=abort_on_error=1:halt_on_error=1:detect_leaks=0:print_summary=1:verbosity=0",
            "UBSAN_OPTIONS=halt_on_error=1:print_summary=1:verbosity=0",
        ],
        "Hostname": "",
        "Domainname": "",
        "AttachStdin": false,
        "AttachStdout": false,
        "AttachStderr": false,
        "Tty": false,
        "OpenStdin": false,
        "StdinOnce": false,
        "Cmd": null,
        "Volumes": null,
        "HostConfig": {
            "Runtime": RUNTIME,
            "NetworkMode": "none",
            "IpcMode": "none",
            "ReadonlyRootfs": true,
            "CapDrop": ["ALL"],
            "SecurityOpt": ["no-new-privileges"],
            "Tmpfs": {"/tmp": tmpfs},
            "Memory": limits.memory,
            // No swap.
            "MemorySwap": limits.memory,
            "NanoCpus": (limits.cpus * 1e9) as i64,
            "PidsLimit": limits.processes,
            "Binds": null,
            "ContainerIDFile": "",
            "LogConfig": {"Type": "", "Config": null},
            "PortBindings": null,
            "RestartPolicy": {"Name": "", "MaximumRetryCount": 0},
            "AutoRemove": false,
            "VolumeDriver": "",
            "VolumesFrom": null,
            "ConsoleSize": [0, 0],
            "CapAdd": null,
            "CgroupnsMode": "",
            "Dns": null,
            "DnsOptions": null,
            "DnsSearch": null,
            "ExtraHosts": null,
            "GroupAdd": null,
            "Cgroup": "",
            "Links": null,
            "OomScoreAdj": 0,
            "PidMode": "",
            "Privileged": false,
            "PublishAllPorts": false,
            "UTSMode": "",
            "UsernsMode": "",
            "ShmSize": 0,
            "Isolation": "",
            "CpuShares": 0,
            "CgroupParent": "",
            "BlkioWeight": 0,
            "BlkioWeightDevice": null,
            "BlkioDeviceReadBps": null,
            "BlkioDeviceWriteBps": null,
            "BlkioDeviceReadIOps": null,
            "BlkioDeviceWriteIOps": null,
            "CpuPeriod": 0,
            "CpuQuota": 0,
            "CpuRealtimePeriod": 0,
            "CpuRealtimeRuntime": 0,
            "CpusetCpus": "",
            "CpusetMems": "",
            "Devices": null,
            "DeviceCgroupRules": null,
            "DeviceRequests": null,
            "MemoryReservation": 0,
            "MemorySwappiness": null,
            "OomKillDisable": null,
            "Ulimits": null,
            "CpuCount": 0,
            "CpuPercent": 0,
            "IOMaximumIOps": 0,
            "IOMaximumBandwidth": 0,
            "MaskedPaths": null,
            "ReadonlyPaths": null,
        },
    })
}
