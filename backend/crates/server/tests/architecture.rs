//! The dependency rule of the constitution as a test. The crate boundary does
//! most of the work: `katalab-core` cannot use what its Cargo.toml does not
//! name. This test guards that list and the borders between modules. A
//! failing test means the code is in the wrong place. Widening the rule is a
//! change of the constitution, not a fix.

use std::fs;
use std::path::{Path, PathBuf};

/// What the core may depend on: nothing that does input or output.
const CORE_CRATES: &[&str] = &[
    "async-trait",
    "serde",
    "serde_json",
    "time",
    "tokio",
    "url",
    "uuid",
];

/// What the core gets from its service or from a port instead.
const NOT_IN_CORE: &[(&str, &str)] = &[
    ("now_utc", "use the service's `now`"),
    ("SystemTime", "use the service's `now`"),
    ("Instant", "use the service's `now`"),
    ("Uuid::now_v7", "use the service's `new_id`"),
    ("Uuid::new_v", "use the service's `new_id`"),
    ("std::fs", "put it behind a port"),
    ("std::net", "put it behind a port"),
    ("std::env", "put it behind a port"),
    ("std::process", "put it behind a port"),
];

fn crates() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// Every Rust file below `dir` with its path relative to it, without comments, without tests
/// and without the texts that lines begin with: a harness is code for somewhere else.
fn sources(dir: &Path) -> Vec<(String, String)> {
    let mut found = Vec::new();
    let mut open = vec![dir.to_path_buf()];
    while let Some(next) = open.pop() {
        for entry in fs::read_dir(&next).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                open.push(path);
            } else if path.extension().is_some_and(|e| e == "rs") {
                let text = fs::read_to_string(&path).unwrap();
                let code: Vec<&str> = text
                    .lines()
                    .take_while(|l| l.trim() != "#[cfg(test)]")
                    .filter(|l| !l.trim_start().starts_with("//"))
                    .map(|l| match l.trim_start().strip_prefix('"') {
                        Some(text) => text.rsplit_once('"').map_or("", |(_, code)| code),
                        None => l,
                    })
                    .collect();
                let name = path.strip_prefix(dir).unwrap().to_string_lossy();
                let name = name.replace('\\', "/");
                if name.ends_with("tests.rs") || name.contains("/tests/") {
                    continue;
                }
                found.push((name, code.join("\n")));
            }
        }
    }
    assert!(found.len() > 5, "the test looks in the wrong place");
    found
}

/// The modules: the folders below src/ of the core and of the server. Mails and
/// notifications have only the second one.
fn modules() -> Vec<String> {
    let mut list: Vec<String> = ["core/src", "server/src"]
        .iter()
        .flat_map(|src| fs::read_dir(crates().join(src)).unwrap())
        .map(|e| e.unwrap().path())
        .filter(|p| p.is_dir())
        .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    list.sort();
    list.dedup();
    list
}

/// Whether the code names `module` of `root`: `root::module`, or in a list in braces.
fn names(code: &str, root: &str, module: &str) -> bool {
    let word = |text: &str| {
        let end = text.find(|c: char| !c.is_alphanumeric() && c != '_');
        &text[..end.unwrap_or(text.len())] == module
    };
    code.split(&format!("{root}::")).skip(1).any(|rest| {
        let Some(list) = rest.strip_prefix('{') else {
            return word(rest);
        };
        let mut depth = 0;
        let end = list.find(|c| {
            depth += i32::from(c == '{') - i32::from(c == '}');
            depth < 0
        });
        let list = &list[..end.unwrap_or(list.len())];
        list.split([',', '{']).any(|one| word(one.trim_start()))
    })
}

/// The rules a file of the core breaks.
fn core_breaks(name: &str, code: &str, modules: &[String]) -> Vec<String> {
    let own = name.split('/').next().unwrap();
    let mut broken: Vec<String> = NOT_IN_CORE
        .iter()
        .filter(|(word, _)| code.contains(word))
        .map(|(word, instead)| format!("core/{name} uses {word}: {instead}"))
        .collect();
    for m in modules.iter().filter(|m| *m != own) {
        if names(code, "crate", m) && name != "lib.rs" {
            broken.push(format!(
                "core/{name} reaches into {m}: modules do not know each other"
            ));
        }
    }
    broken
}

/// The rules a file of the server breaks.
fn server_breaks(name: &str, code: &str, modules: &[String]) -> Vec<String> {
    let mut broken = Vec::new();
    let mut check = |bad: bool, why: &str| {
        if bad {
            broken.push(format!("server/{name}: {why}"));
        }
    };
    let protobuf = code.contains("katalab_api");
    let Some((own, rest)) = name.split_once('/') else {
        // Files beside the modules: platform code and the wiring.
        let may = ["lib.rs", "site.rs"].contains(&name);
        check(protobuf && !may, "protobuf types stay in rpc");
        return broken;
    };
    let adapter = rest.split(['/', '.']).next().unwrap();
    check(protobuf && adapter != "rpc", "protobuf types stay in rpc");
    check(code.contains("sqlx") && adapter != "pg", "SQL stays in pg");
    for m in modules.iter().filter(|m| *m != own) {
        check(
            names(code, "crate", m) || names(code, "katalab_core", m),
            &format!("a module does not reach into {m}"),
        );
    }
    let others = [
        "pg", "rpc", "provider", "postgate", "smtp", "google", "oidc", "line", "idp",
    ];
    for other in others.into_iter().filter(|o| *o != adapter) {
        // Inside of an adapter's folder `super` is the adapter.
        let beside = rest.contains('/') || adapter == "mod";
        check(
            (!beside && names(code, "super", other))
                || names(code, &format!("crate::{own}"), other),
            "adapters of a module do not know each other",
        );
    }
    broken
}

/// The rules a file with the embedded texts breaks.
fn content_breaks(name: &str, code: &str, modules: &[String]) -> Vec<String> {
    let Some(catalogue) = name.strip_prefix("catalogue/") else {
        return Vec::new();
    };
    let own = catalogue.trim_end_matches(".rs");
    let others = modules.iter().filter(|m| *m != own && own != "mod");
    others
        .filter(|m| names(code, "katalab_core", m))
        .map(|m| format!("content/{name}: the catalogue of a module does not reach into {m}"))
        .collect()
}

#[test]
fn the_core_depends_on_nothing_that_does_input_or_output() {
    let manifest = fs::read_to_string(crates().join("core/Cargo.toml")).unwrap();
    let (_, rest) = manifest.split_once("[dependencies]").unwrap();
    let section = rest.split("\n[").next().unwrap();
    let named: Vec<&str> = section
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .map(|l| l.split(['.', ' ', '=']).next().unwrap())
        .collect();
    assert!(!named.is_empty());
    for name in named {
        assert!(
            CORE_CRATES.contains(&name),
            "katalab-core depends on {name}: put it behind a port"
        );
    }
}

/// The runner executes the code of strangers: it has no database, no protobuf of the app and
/// nothing of its core but the checks.
#[test]
fn the_runner_knows_only_its_checks() {
    let manifest = fs::read_to_string(crates().join("runner/Cargo.toml")).unwrap();
    assert!(!manifest.contains("sqlx") && !manifest.contains("katalab-server"));
    for (name, code) in sources(&crates().join("runner/src")) {
        for m in modules().iter().filter(|m| *m != "check") {
            assert!(!names(&code, "katalab_core", m), "runner/{name} uses {m}");
        }
    }
}

#[test]
fn every_file_keeps_to_its_place() {
    let modules = modules();
    let mut broken = Vec::new();
    for (name, code) in sources(&crates().join("core/src")) {
        broken.extend(core_breaks(&name, &code, &modules));
    }
    for (name, code) in sources(&crates().join("server/src")) {
        broken.extend(server_breaks(&name, &code, &modules));
    }
    for (name, code) in sources(&crates().join("content/src")) {
        broken.extend(content_breaks(&name, &code, &modules));
    }
    assert!(broken.is_empty(), "\n{}", broken.join("\n"));
}

/// Those that must be found, wherever their core is.
fn known() -> [String; 5] {
    ["account", "course", "mail", "run", "tutor"].map(str::to_owned)
}

/// The rules themselves, so that nobody loosens them by accident.
#[test]
fn rules() {
    assert!(known().iter().all(|m| modules().contains(m)));
    let modules = known();
    let core = |name, code| core_breaks(name, code, &modules).is_empty();
    assert!(core("course/service.rs", "use crate::kernel::Actor;"));
    assert!(!core("course/service.rs", "use crate::account::Account;"));
    assert!(!core(
        "course/service.rs",
        "use crate::{kernel, account::Account};"
    ));
    assert!(core(
        "course/service.rs",
        "use crate::{kernel::{Actor}, running};"
    ));
    assert!(!core("course/model.rs", "let now = Time::now_utc();"));
    assert!(!core("account/model.rs", "std::env::var(name)"));

    let server = |name, code| server_breaks(name, code, &modules).is_empty();
    assert!(server("course/pg.rs", "use sqlx::PgPool;"));
    assert!(server("account/pg/rows.rs", "use sqlx::PgPool;"));
    assert!(!server("course/rpc.rs", "use sqlx::PgPool;"));
    assert!(server("course/rpc.rs", "use katalab_api::v1 as pb;"));
    assert!(server("account/rpc/way.rs", "use katalab_api::v1 as pb;"));
    assert!(!server("course/pg.rs", "use katalab_api::v1 as pb;"));
    assert!(!server("course/pg.rs", "use crate::account::pg::Store;"));
    assert!(!server(
        "course/pg.rs",
        "use katalab_core::account::Account;"
    ));
    assert!(!server(
        "course/pg.rs",
        "use katalab_core::{account, course};"
    ));
    assert!(!server("course/rpc.rs", "use super::pg::Store;"));
    assert!(server("account/rpc/way.rs", "use super::idp::Way;"));
    assert!(!server("config.rs", "use katalab_api::v1 as pb;"));
    assert!(server("lib.rs", "use katalab_api::v1::CourseServiceExt;"));

    let content = |name, code| content_breaks(name, code, &modules).is_empty();
    assert!(content(
        "catalogue/run.rs",
        "use katalab_core::run::Exercise;"
    ));
    assert!(!content(
        "catalogue/run.rs",
        "use katalab_core::course::Exercise;"
    ));
}
