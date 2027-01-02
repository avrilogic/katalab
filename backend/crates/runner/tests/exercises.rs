//! Every exercise of the courses on a running runner: what is offered can be solved, and is
//! not solved already. Long. `common` says which runner.
//!
//! `KATALAB_TEST_EXERCISES`, a list of ids such as `rustlings/if1,clings/11_pointers/deref`,
//! checks only those.

mod common;

use std::sync::Arc;
use std::time::{Duration, Instant};

use common::{Runner, Wrong, env, in_places, program, runner, short};
use katalab_api::runner::CheckRequest;
use katalab_content::exercises::Exercise;
use katalab_content::{asm, exercises};

/// Whether an exercise is asked for.
fn chosen(id: &str) -> bool {
    let only = env("KATALAB_TEST_EXERCISES", "");
    only.is_empty() || only.split(',').any(|o| o == id)
}

fn job(e: &Exercise, source: &str) -> CheckRequest {
    CheckRequest {
        files: e.files.clone().into_iter().collect(),
        relax: e.relax.clone(),
        ..program(&e.language, source)
    }
}

fn all_right(outcomes: Vec<Result<(), String>>) -> Wrong {
    println!("{} runs", outcomes.len());
    let mut wrong = Wrong::default();
    outcomes.into_iter().for_each(|o| wrong.note(o));
    wrong
}

/// Every solution is solved, every original is not (SC-004).
#[tokio::test(flavor = "multi_thread")]
async fn every_exercise() {
    let Some(r) = runner().await else { return };
    let all = exercises::all().filter(|e| chosen(&e.id));
    let jobs = all.flat_map(|e| [false, true].map(|solved| (e, solved)));
    let jobs = jobs.map(|(e, solved)| {
        let client = r.client.clone();
        async move {
            let source = if solved { &e.solution } else { &e.source };
            let asked = CheckRequest {
                has_tests: e.has_tests,
                strict_lints: e.strict_lints,
                ..job(e, source)
            };
            let res = client.check(asked).await;
            let res = res.map_err(|err| format!("{}: {err}", e.id))?;
            if (res.verdict == "solved") != (solved || e.solved_as_is) {
                let out = short(&res.steps.last().expect("a step").output, 1500);
                let (id, is) = (&e.id, &res.verdict);
                return Err(format!("{id}, solution {solved}: {is}\n{out}"));
            }
            Ok(())
        }
    });
    let mut wrong = all_right(in_places(4, jobs).await);
    wrong.note(r.empty().await);
    wrong.nothing();
}

/// Spec 011, FR-003: every exercise of the assembly course passes with its model solution
/// and fails with its starter, in the real sandbox.
#[tokio::test(flavor = "multi_thread")]
async fn every_assembly_exercise() {
    let Some(r) = runner().await else { return };
    let (course, all) = asm::load();
    let ids = course.lessons.iter().flat_map(|l| &l.exercises);
    let ids = ids.filter(|id| chosen(&format!("{}/{id}", course.id)));
    let jobs = ids.flat_map(|id| ["solution", "starter"].map(|which| (id, which)));
    let jobs = jobs.map(|(id, which)| {
        let (client, e) = (r.client.clone(), &all[id]);
        async move {
            let solution = which == "solution";
            let source = if solution { &e.solution } else { &e.starter };
            let asked = CheckRequest {
                files: e.files().into_iter().collect(),
                ..program("asm", source)
            };
            let res = client.check(asked).await;
            let res = res.map_err(|err| format!("{id} {which}: {err}"))?;
            if (res.verdict == "solved") != solution {
                let out: String = res.steps.iter().map(|s| s.output.as_str()).collect();
                return Err(format!("{id} {which}: {}\n{out}", res.verdict));
            }
            Ok(())
        }
    });
    all_right(in_places(4, jobs).await).nothing();
}

/// Spec 011, story 3 and SC-003: the assembly of every exercise of Clings and Rustlings,
/// from its solution, at every level, within 2 seconds, never run.
#[tokio::test(flavor = "multi_thread")]
async fn show_assembly() {
    let Some(r) = runner().await else { return };
    let all = exercises::all().filter(|e| chosen(&e.id));
    let jobs = all.flat_map(|e| ["0", "2"].map(|level| (e, level)));
    let jobs = jobs.map(|(e, level)| {
        let client = r.client.clone();
        async move {
            let name = format!("{} -O{level}", e.id);
            let asked = CheckRequest {
                assembly: level.into(),
                ..job(e, &e.solution)
            };
            let start = Instant::now();
            let res = client.check(asked).await;
            let took = start.elapsed();
            let res = res.map_err(|err| (format!("{name}: {err}"), None))?;
            let built = res.steps.len() == 1 && res.steps[0].kind == "build";
            if res.verdict != "solved" || !res.assembly.contains(".loc") || !built {
                let out = res.steps.first().map_or("", |s| short(&s.output, 1000));
                let (is, bytes, cut) = (&res.verdict, res.assembly.len(), res.cut);
                let what = format!("{name}: {is}, {bytes} bytes, cut {cut}\n{out}");
                return Err((what, Some((took, name))));
            }
            Ok((took, name))
        }
    });
    let mut wrong = Wrong::default();
    let mut times = vec![];
    for outcome in in_places(2, jobs).await {
        match outcome {
            Ok(took) => times.push(took),
            Err((what, took)) => {
                wrong.add(what);
                times.extend(took);
            }
        }
    }
    println!("{} runs", times.len());
    times.sort_by(|a, b| b.cmp(a));
    for (took, name) in times.iter().take(5) {
        println!("slowest: {name} {took:.3?}");
        if *took > Duration::from_secs(2) {
            wrong.add(format!("{name} took {took:.3?} (SC-003: 2 s)"));
        }
    }
    wrong.nothing();
}

/// How long an exercise takes, alone and with every place taken. It only measures
/// (docu/runner.md): `cargo test -p katalab-runner --test exercises speed -- --ignored --nocapture`
#[tokio::test(flavor = "multi_thread")]
#[ignore = "only measures"]
async fn speed() {
    let Some(r) = runner().await else { return };
    let capacity = r.client.status().await.expect("a status").capacity;
    let capacity = usize::try_from(capacity).expect("a number of places");
    let r = Arc::new(r);
    for (name, id) in [
        ("Rust with tests", "rustlings/if1"),
        ("Rust without tests", "rustlings/variables1"),
        ("C", "clings/11_pointers/deref"),
    ] {
        let e = exercises::all().find(|e| e.id == id).expect("the exercise");
        for at in [1, capacity] {
            let each = (0..at).map(|_| measure(r.clone(), e));
            let mut times = in_places(at, each).await.concat();
            times.sort_unstable();
            let (median, most) = (times[times.len() / 2], times[times.len() * 95 / 100]);
            println!("{name:<20} {at} at once: median {median:.3?}, 95 % within {most:.3?}");
        }
    }
}

async fn measure(r: Arc<Runner>, e: &'static Exercise) -> Vec<Duration> {
    let mut times = vec![];
    for _ in 0..10 {
        let asked = CheckRequest {
            has_tests: e.has_tests,
            ..program(&e.language, &e.solution)
        };
        let start = Instant::now();
        r.client.check(asked).await.expect("an answer");
        times.push(start.elapsed());
    }
    times
}
