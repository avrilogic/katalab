//! The harnesses and the problems of spec 009 on a running runner. Long. `common` says
//! which runner.
//!
//! `KATALAB_TEST_PROBLEMS`, a list of ids separated by commas, checks only those, while
//! problems are written.

mod common;
#[path = "problems/programs.rs"]
mod programs;

use std::collections::BTreeMap;
use std::time::Duration;

use common::{Client, Wrong, env, in_places, program, runner};
use katalab_api::runner::{CheckRequest, CheckResponse};
use katalab_content::catalogue::run::{embedded, problem, problem_exercise};
use katalab_content::problems;
use katalab_core::run::harness::Writer;
use katalab_core::run::{
    Catalogue, Harness, Outcome, Problem, SOLVED, Step, TOO_SLOW, WRONG_ANSWER, judged,
};
use programs::{COMBINE, TRANSPOSE, TURN, Tried, WALK};

/// The app waits no longer for a runner.
const LONGEST: Duration = Duration::from_secs(120);

/// The answer as the app's own client hands it to the judge.
fn outcome(r: CheckResponse) -> Outcome {
    let steps = r.steps.into_iter().map(|s| Step {
        kind: s.kind,
        output: s.output,
        truncated: s.truncated,
        ..Default::default()
    });
    Outcome {
        verdict: r.verdict,
        limit: r.limit,
        steps: steps.collect(),
        ..Default::default()
    }
}

/// Composes, runs and judges a problem, without a line or a service: what the runner said,
/// the verdict, and the program that ran.
async fn judge(
    client: &Client,
    language: &str,
    p: &Problem,
    source: &str,
    submit: bool,
) -> Result<(Outcome, Outcome, String), String> {
    const MARKER: &str = "KATALAB-7f3a";
    let cases: Vec<usize> = (0..p.cases.len()).collect();
    let composed = Writer.compose(language, source, p, &cases, MARKER);
    let (whole, files): (String, BTreeMap<String, String>) = composed.map_err(|e| e.to_string())?;
    let job = CheckRequest {
        files: files.into_iter().collect(),
        ..program(language, &whole)
    };
    let said = client.check_within(job, LONGEST).await;
    let said = outcome(said.map_err(|e| e.to_string())?);
    let verdict = judged(p, language, &cases, said.clone(), MARKER, submit);
    Ok((said, verdict, whole))
}

fn output(res: &Outcome) -> String {
    res.steps.iter().map(|s| s.output.clone() + "\n").collect()
}

/// A small problem through the harness of every language.
#[tokio::test(flavor = "multi_thread")]
async fn harnesses() {
    let Some(r) = runner().await else { return };
    let mut wrong = Wrong::default();
    for Tried {
        problem: p,
        cases,
        solutions,
    } in [COMBINE, WALK, TURN, TRANSPOSE]
    {
        let mut p: problems::Problem = serde_json::from_str(p).expect("a problem");
        p.cases = serde_json::from_str(cases).expect("its cases");
        let p = problem(&p);
        for &(language, source) in solutions {
            let name = format!("{} in {language}", p.function);
            let (said, judged, whole) = match judge(&r.client, language, &p, source, false).await {
                Ok(outcome) => outcome,
                Err(e) => {
                    wrong.add(format!("{name}: {e}"));
                    continue;
                }
            };
            println!("{name}: {}", judged.verdict);
            if said.verdict != SOLVED {
                let out = said.steps.last().map_or("", |s| &s.output);
                wrong.add(format!("{name}: {}\n{out}\n{whole}", said.verdict));
                continue;
            }
            if judged.verdict != SOLVED || judged.passed != p.cases.len() {
                let (is, passed) = (&judged.verdict, judged.passed);
                wrong.add(format!("{name}: {is}, {passed} passed: {:?}", judged.cases));
            }
            let printed = judged.steps.last().map_or("", |s| &s.output);
            if name == "combine in python" && !printed.contains("debugging") {
                wrong.add(format!("{name}: printed: {printed:?}"));
            }
        }
    }
    wrong.nothing();
}

/// FR-004: for every problem and language, the reference solution passes every case and the
/// starter does not.
#[tokio::test(flavor = "multi_thread")]
async fn every_problem() {
    let Some(r) = runner().await else { return };
    let (course, all) = problems::load();
    let catalogue = embedded();
    let only = env("KATALAB_TEST_PROBLEMS", "");
    let chosen = |id: &&String| only.is_empty() || only.split(',').any(|o| o == *id);
    let mut jobs = vec![];
    for id in course
        .patterns
        .iter()
        .flat_map(|p| &p.problems)
        .filter(chosen)
    {
        let p = &all[id];
        for language in &p.langs {
            let e = catalogue.exercise(&problem_exercise(&course.id, id, language));
            let e = e.unwrap_or_else(|| panic!("{id} in {language} is not in the catalogue"));
            let checked = e.problem.expect("a problem");
            let mut kinds = vec![
                ("solution", &p.solution[language]),
                ("starter", &p.starter[language]),
            ];
            kinds.extend(p.naive.get(language).map(|n| ("naive", n)));
            for (which, source) in kinds {
                let (client, checked) = (r.client.clone(), checked.clone());
                jobs.push(async move {
                    let name = format!("{id} {which} in {language}");
                    let res = judge(&client, language, &checked, source, true).await;
                    let (_, res, _) = res.map_err(|e| format!("{name}: {e}"))?;
                    passes(which, &res).map_err(|what| format!("{name}: {what}"))?;
                    if which == "solution" {
                        // The time of the large cases, to set the limits (FR-010).
                        for c in res.cases.iter().filter(|c| !c.size.is_empty()) {
                            println!("measured {id} {language}: {} ms", c.ms);
                        }
                    }
                    Ok(())
                });
            }
        }
    }
    println!("{} runs", jobs.len());
    let mut wrong = Wrong::default();
    for outcome in in_places(4, jobs).await {
        wrong.note(outcome);
    }
    wrong.nothing();
}

/// Whether a solution, a starter or a naive solution ended as it has to.
fn passes(which: &str, res: &Outcome) -> Result<(), String> {
    let (is, passed, total) = (res.verdict.as_str(), res.passed, res.total);
    match which {
        "solution" if is != SOLVED || passed != total => {
            let out = output(res);
            Err(format!("{is}, {passed} of {total}\n{out}"))
        }
        // FR-004: a naive solution is right, but too slow.
        "naive" if is != TOO_SLOW => Err(format!("{is}, {passed} of {total}, want {TOO_SLOW}")),
        "starter" if is == SOLVED => Err("it passes".into()),
        "starter" if is != WRONG_ANSWER && is != "program_failed" => {
            let out = output(res);
            Err(format!("{is}, it should compile\n{out}"))
        }
        _ => Ok(()),
    }
}
