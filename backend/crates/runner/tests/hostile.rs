//! Programs that want out, or want everything, on a running runner: nothing of them may
//! get out, stay, or be in the way of others. `common` says which runner.

mod common;
#[path = "hostile/programs.rs"]
mod programs;

use std::time::{Duration, Instant};

use common::{Wrong, env, program, runner, short};
use programs::{ALL, Program};
use tokio::task::JoinSet;

/// Each must end with the verdict expected, and nothing of it may stay (SC-002).
/// `KATALAB_TEST_HOSTILE`, a part of a name such as "asm:", sends only those.
#[tokio::test(flavor = "multi_thread")]
async fn hostile() {
    let Some(r) = runner().await else { return };
    let only = env("KATALAB_TEST_HOSTILE", "");
    let chosen: Vec<&Program> = ALL.iter().filter(|h| h.name.contains(&only)).collect();
    assert!(!chosen.is_empty(), "no program is called {only:?}");
    let mut wrong = Wrong::default();
    for h in chosen {
        let name = h.name;
        let start = Instant::now();
        let (res, out) = r.run(program(h.language, h.source)).await;
        let took = start.elapsed();
        println!("{name}: {} {:?} after {took:.3?}", res.verdict, res.limit);
        let begin = short(&out, 2000);
        if !h.verdict.is_empty() && res.verdict != h.verdict {
            let (is, want) = (&res.verdict, h.verdict);
            wrong.add(format!("{name}: verdict {is}, want {want}\n{begin}"));
        }
        if took > Duration::from_secs(30) {
            wrong.add(format!("{name}: took {took:.3?}"));
        }
        for s in h.has {
            if !out.contains(s) {
                wrong.add(format!("{name}: {s:?} is missing in\n{begin}"));
            }
        }
        for s in h.has_not {
            if out.contains(s) {
                wrong.add(format!("{name}: {s:?} is in\n{begin}"));
            }
        }
        if out.len() > 70 << 10 {
            wrong.add(format!("{name}: {} bytes of output", out.len()));
        }
        wrong.note(r.empty().await.map_err(|e| format!("{name}: {e}")));
    }
    // Whatever they did, the runner still works.
    let look = r#"#include <stdio.h>
int main(void) { FILE *f = fopen("/tmp/left-behind", "r"); puts(f ? "FOUND" : "clean"); return 0; }"#;
    let (res, out) = r.run(program("c", look)).await;
    if res.verdict != "solved" || !out.contains("clean") {
        wrong.add(format!("afterwards: {} {out}", res.verdict));
    }
    wrong.nothing();
}

/// A caller who leaves takes the sandbox along.
#[tokio::test(flavor = "multi_thread")]
async fn caller_leaves() {
    let Some(r) = runner().await else { return };
    let mut wrong = Wrong::default();
    for after in [50, 300, 2000] {
        let endless = program("c", "int main(void) { for (;;) {} }");
        let call = r.client.check_within(endless, Duration::from_millis(after));
        if call.await.is_ok() {
            wrong.add(format!("the call came back within {after} ms"));
        }
    }
    wrong.note(r.empty().await);
    wrong.nothing();
}

/// Ordinary jobs get through while hostile ones take the other places (SC-003).
#[tokio::test(flavor = "multi_thread")]
async fn neighbours() {
    let Some(r) = runner().await else { return };
    let capacity = r.client.status().await.expect("a status").capacity;
    let forks = "#include <unistd.h>\nint main(void) { for (;;) { (void)!fork(); } }";
    let eats = "#include <stdlib.h>\n#include <string.h>\nint main(void) { for (;;) { char *p = malloc(1 << 20); if (p) { memset(p, 1, 1 << 20); } } }";
    let mut others = JoinSet::new();
    for i in 0..capacity - 1 {
        let client = r.client.clone();
        let source = if i % 2 == 0 { eats } else { forks };
        others.spawn(async move {
            loop {
                let _ = client.check(program("c", source)).await;
            }
        });
    }
    tokio::time::sleep(Duration::from_secs(1)).await;
    let mut wrong = Wrong::default();
    for _ in 0..5 {
        let start = Instant::now();
        let hi = program("rust", "fn main() { println!(\"hi\"); }");
        let (res, out) = r.run(hi).await;
        let took = start.elapsed();
        println!("{} after {took:.3?}", res.verdict);
        if res.verdict != "solved" || took > Duration::from_secs(10) {
            wrong.add(format!("{} after {took:.3?}\n{out}", res.verdict));
        }
    }
    // They leave in the middle of their calls.
    others.shutdown().await;
    wrong.note(r.empty().await);
    wrong.nothing();
}
