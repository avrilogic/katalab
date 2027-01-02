//! Serves CourseService. It translates between protobuf and the core and decides nothing.

use std::collections::HashMap;
use std::sync::Arc;

use buffa::EnumValue;
use connectrpc::{RequestContext, Response, ServiceRequest, ServiceResult};
use katalab_api::v1 as pb;
use katalab_core::course::{
    Answer, Check, Course, DesignLesson, DesignTask, Exercise, Overview, Problem, Service, State,
    Work,
};

use crate::rpcx::{actor, guest, time, to_connect};

pub struct Handler {
    pub service: Arc<Service>,
}

fn to_state(s: State) -> EnumValue<pb::WorkState> {
    match s {
        State::Untouched => pb::WorkState::WORK_STATE_UNTOUCHED,
        State::Started => pb::WorkState::WORK_STATE_STARTED,
        State::Solved => pb::WorkState::WORK_STATE_SOLVED,
    }
    .into()
}

fn to_work(w: &Work) -> pb::Work {
    let d = w.data();
    pb::Work {
        source: d.source.clone(),
        version: d.version,
        state: to_state(w.state()),
        changed_at: d.changed_at.map(time).into(),
        ..Default::default()
    }
}

/// In the system design course.
fn item(e: &Exercise) -> &'static str {
    match (&e.lesson, &e.task) {
        (Some(_), _) => "lesson",
        (_, Some(_)) => "task",
        _ => "",
    }
}

fn to_summary(o: &Overview, e: &Exercise) -> pb::ExerciseSummary {
    let state = o.states.get(e.id.as_str()).copied().unwrap_or_default();
    let difficulty = e.problem.as_ref().map(|p| p.difficulty.clone());
    pb::ExerciseSummary {
        id: e.id.clone(),
        name: e.name.clone(),
        description: e.description.clone(),
        state: to_state(state),
        concepts: e.concepts.clone(),
        difficulty: difficulty.unwrap_or_default(),
        item: item(e).into(),
        ..Default::default()
    }
}

fn to_course(o: &Overview, c: &Course) -> pb::Course {
    let id = c.id.as_str();
    let introduced = c.kind == "problems" || c.kind == "design";
    let lessons = c.lessons.iter().map(|l| pb::Lesson {
        id: l.id.clone(),
        name: l.name.clone(),
        requires: l.requires.clone(),
        intro: if introduced {
            l.intro.clone()
        } else {
            String::new()
        },
        exercises: l.exercises.iter().map(|e| to_summary(o, e)).collect(),
        ..Default::default()
    });
    pb::Course {
        id: c.id.clone(),
        name: c.name.clone(),
        description: c.description.clone(),
        language: c.language.clone(),
        origin: c.origin.clone(),
        license: c.license.clone(),
        credits: c.credits.clone(),
        lessons: lessons.collect(),
        continue_exercise_id: o.proceed.get(id).copied().unwrap_or_default().into(),
        kind: c.kind.clone(),
        languages: o.languages.get(id).cloned().unwrap_or_default(),
        ..Default::default()
    }
}

fn to_overview(o: &Overview) -> pb::ListCoursesResponse {
    let areas = o.areas.iter().map(|a| pb::Area {
        id: a.id.clone(),
        name: a.name.clone(),
        about: a.about.clone(),
        ..Default::default()
    });
    let concepts = o.concepts.iter().map(|k| pb::Concept {
        id: k.id.clone(),
        name: k.name.clone(),
        area_id: k.area.clone(),
        explanation: k.explanation.clone(),
        ..Default::default()
    });
    let explainers = o.explainers.iter().map(|x| pb::ExplainerTags {
        id: x.id.clone(),
        concepts: x.concepts.clone(),
        ..Default::default()
    });
    pb::ListCoursesResponse {
        courses: o.courses.iter().map(|c| to_course(o, c)).collect(),
        latest_course_id: o.latest.into(),
        areas: areas.collect(),
        concepts: concepts.collect(),
        explainers: explainers.collect(),
        ..Default::default()
    }
}

fn to_problem(p: Problem, solved_in: Vec<String>) -> pb::ProblemInfo {
    let examples = p.examples.into_iter().map(|x| pb::ProblemExample {
        input: x.input,
        expected: x.expected,
        explanation: x.explanation,
        ..Default::default()
    });
    pb::ProblemInfo {
        id: p.id,
        difficulty: p.difficulty,
        classic: p.classic,
        limits: p.limits,
        languages: p.languages,
        examples: examples.collect(),
        solved_in,
        ..Default::default()
    }
}

fn to_check(c: Check) -> pb::DesignCheck {
    let options = c.options.into_iter().map(|o| pb::DesignOption {
        text: o.text,
        why: o.why,
        ..Default::default()
    });
    pb::DesignCheck {
        id: c.id,
        kind: c.kind.as_str().into(),
        question: c.question,
        options: options.collect(),
        correct: count(c.correct),
        items: c.items,
        value: c.value,
        factor: c.factor,
        unit: c.unit,
        worked: c.worked,
        why: c.why,
        ..Default::default()
    }
}

fn to_lesson(l: DesignLesson) -> pb::DesignLesson {
    pb::DesignLesson {
        question: l.question,
        summary: l.summary,
        rule: l.rule,
        checks: l.checks.into_iter().map(to_check).collect(),
        ..Default::default()
    }
}

/// Without the rubric and the example: they have a call of their own.
fn to_task(t: DesignTask) -> pb::DesignTask {
    let steps = t.steps.into_iter().map(|s| pb::DesignStep {
        id: s.id,
        title: s.title,
        prompt: s.prompt,
        ..Default::default()
    });
    pb::DesignTask {
        product: t.product,
        functional: t.functional,
        non_functional: t.non_functional,
        steps: steps.collect(),
        max_boxes: count(t.max_boxes),
        max_arrows: count(t.max_arrows),
        ..Default::default()
    }
}

fn count(n: usize) -> i32 {
    n.try_into().unwrap_or(i32::MAX)
}

/// An index below zero is as wrong as one that is too large.
fn index(n: i32) -> usize {
    n.try_into().unwrap_or(usize::MAX)
}

impl pb::CourseService for Handler {
    async fn list_courses(
        &self,
        ctx: RequestContext,
        _: ServiceRequest<'_, pb::ListCoursesRequest>,
    ) -> ServiceResult<pb::ListCoursesResponse> {
        let o = self.service.overview(&actor(&ctx)?).await;
        Response::ok(to_overview(&o.map_err(to_connect)?))
    }

    async fn get_exercise(
        &self,
        ctx: RequestContext,
        r: ServiceRequest<'_, pb::GetExerciseRequest>,
    ) -> ServiceResult<pb::GetExerciseResponse> {
        let actor = actor(&ctx)?;
        let opened = self.service.open(&actor, r.id).await;
        let (e, w) = opened.map_err(to_connect)?;
        let solved_in = self.service.solved_in(&actor, r.id).await;
        let solved_in = solved_in.map_err(to_connect)?;
        let exercise = pb::Exercise {
            id: e.id,
            name: e.name,
            language: e.language,
            description: e.description,
            hint: e.hint,
            intro: e.intro,
            source: e.source,
            concepts: e.concepts,
            problem: e.problem.map(|p| to_problem(p, solved_in)).into(),
            lesson: e.lesson.map(to_lesson).into(),
            task: e.task.map(to_task).into(),
            ..Default::default()
        };
        Response::ok(pb::GetExerciseResponse {
            exercise: exercise.into(),
            work: to_work(&w).into(),
            ..Default::default()
        })
    }

    async fn save_work(
        &self,
        ctx: RequestContext,
        r: ServiceRequest<'_, pb::SaveWorkRequest>,
    ) -> ServiceResult<pb::SaveWorkResponse> {
        let actor = actor(&ctx)?;
        let w = self
            .service
            .save(&actor, r.exercise_id, r.source, r.version);
        Response::ok(pb::SaveWorkResponse {
            work: to_work(&w.await.map_err(to_connect)?).into(),
            ..Default::default()
        })
    }

    async fn adopt_guest(
        &self,
        ctx: RequestContext,
        _: ServiceRequest<'_, pb::AdoptGuestRequest>,
    ) -> ServiceResult<pb::AdoptGuestResponse> {
        let n = self.service.adopt(&actor(&ctx)?, &guest(&ctx)).await;
        Response::ok(pb::AdoptGuestResponse {
            solved: count(n.map_err(to_connect)?),
            ..Default::default()
        })
    }

    async fn get_solution(
        &self,
        ctx: RequestContext,
        r: ServiceRequest<'_, pb::GetSolutionRequest>,
    ) -> ServiceResult<pb::GetSolutionResponse> {
        let found = self.service.solution(&actor(&ctx)?, r.exercise_id).await;
        let (source, explanation) = found.map_err(to_connect)?;
        Response::ok(pb::GetSolutionResponse {
            source,
            explanation,
            ..Default::default()
        })
    }

    async fn complete_lesson(
        &self,
        ctx: RequestContext,
        r: ServiceRequest<'_, pb::CompleteLessonRequest>,
    ) -> ServiceResult<pb::CompleteLessonResponse> {
        let answers = r.answers.iter().map(|a| {
            let answer = Answer {
                choice: index(a.choice),
                order: a.order.iter().copied().map(index).collect(),
                number: a.number,
            };
            (a.check_id.to_owned(), answer)
        });
        let (actor, answers) = (actor(&ctx)?, answers.collect::<HashMap<_, _>>());
        let w = self
            .service
            .complete_lesson(&actor, r.exercise_id, &answers);
        Response::ok(pb::CompleteLessonResponse {
            work: to_work(&w.await.map_err(to_connect)?).into(),
            ..Default::default()
        })
    }

    async fn tick_design(
        &self,
        ctx: RequestContext,
        r: ServiceRequest<'_, pb::TickDesignRequest>,
    ) -> ServiceResult<pb::TickDesignResponse> {
        let w = self.service.tick_design(&actor(&ctx)?, r.exercise_id).await;
        Response::ok(pb::TickDesignResponse {
            work: to_work(&w.map_err(to_connect)?).into(),
            ..Default::default()
        })
    }

    async fn get_design_example(
        &self,
        ctx: RequestContext,
        r: ServiceRequest<'_, pb::GetDesignExampleRequest>,
    ) -> ServiceResult<pb::GetDesignExampleResponse> {
        let actor = actor(&ctx)?;
        let found = self.service.design_example(&actor, r.exercise_id, r.source);
        let (example, rubric) = found.await.map_err(to_connect)?;
        let rubric = rubric.into_iter().map(|p| pb::RubricPoint {
            id: p.id,
            text: p.text,
            must: p.must,
            lesson: p.lesson,
            ..Default::default()
        });
        Response::ok(pb::GetDesignExampleResponse {
            example,
            rubric: rubric.collect(),
            ..Default::default()
        })
    }
}
