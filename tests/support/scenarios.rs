//! The revision scenarios V01 to V13 of `decision-matrix.md` §5, run against the engine and
//! written down as what was observed. `policy_revisions.rs` holds the engine to the expected
//! text; `policy_matrix.rs` puts the same observations into the committed matrix file.

use sammy_core::{
    Decision, Engine, Outcome, PendingApproval, Permit, Policy, PolicyDraft, PolicyError,
    Replacement,
};

use super::{CallData, EXAMPLE, Spy, WORK, engine, named, policy, rule, search_arguments};

pub struct Scenario {
    pub id: &'static str,
    pub sequence: &'static str,
    /// One entry per observed step.
    pub observed: Vec<String>,
    /// Provider calls made in the whole scenario.
    pub calls: usize,
}

/// The example owner policy, content unchanged, at another revision.
pub fn example_at(revision: u64) -> Policy {
    let mut draft = sammy::policy_file::parse(EXAMPLE).expect("the example is a document");
    draft.revision = revision;
    Policy::new(draft).expect("the example is valid")
}

pub fn invalid() -> Result<Policy, PolicyError> {
    Policy::new(PolicyDraft {
        revision: 0,
        profile: "local".to_owned(),
        bindings: Vec::new(),
        rules: Vec::new(),
        remote_rules: Vec::new(),
        owner_scope: None,
    })
}

fn replaced(replacement: Replacement) -> String {
    match replacement {
        Replacement::Installed(revision) => format!("replace: installed {revision}"),
        Replacement::Unchanged => "replace: unchanged".to_owned(),
        Replacement::Locked => "replace: locked".to_owned(),
    }
}

fn replace(engine: &mut Engine, candidate: Result<Policy, PolicyError>) -> String {
    replaced(engine.replace(candidate))
}

fn dash<T: ToString>(value: Option<T>) -> String {
    value.map_or_else(|| "-".to_owned(), |v| v.to_string())
}

/// Decides the default search and hands back the permit, if one was given.
fn decide(engine: &Engine, observed: &mut Vec<String>) -> Option<Permit> {
    let (line, permit) = match engine.decide(CallData::search().call()) {
        Decision::Allow(permit) => (
            format!(
                "decide: allow by {} under revision {}",
                dash(permit.provenance().rule()),
                dash(permit.provenance().revision()),
            ),
            Some(permit),
        ),
        Decision::Ask(_) => ("decide: ask".to_owned(), None),
        Decision::Deny(denial) => (format!("decide: deny {}", denial.reason()), None),
    };
    observed.push(line);
    permit
}

fn execute(engine: &Engine, permit: Option<Permit>, spy: &Spy, observed: &mut Vec<String>) {
    let Some(permit) = permit else {
        observed.push("execute: no permit".to_owned());
        return;
    };
    observed.push(match engine.execute(permit, spy) {
        Outcome::Served(_) => "execute: served".to_owned(),
        Outcome::Read(_) | Outcome::Suppressed(_) => panic!("no scenario here reads"),
        Outcome::Refused(denial) => format!(
            "execute: refused {}, disclosure {}, revision {}",
            denial.reason(),
            denial.disclosure(),
            dash(denial.provenance().revision()),
        ),
        Outcome::Failed(error) => format!("execute: failed {error:?}"),
    });
}

fn pending(engine: &Engine, observed: &mut Vec<String>) -> Option<PendingApproval> {
    let mut data = CallData::search();
    data.arguments = search_arguments(WORK, 5.0);
    match engine.decide(data.call()) {
        Decision::Ask(pending) => {
            observed.push(format!(
                "decide: ask by {} under revision {}",
                dash(pending.provenance().rule()),
                dash(pending.provenance().revision()),
            ));
            Some(pending)
        }
        other => {
            observed.push(format!("decide: not an ask: {other:?}"));
            None
        }
    }
}

fn current(engine: &Engine, pending: Option<&PendingApproval>) -> String {
    format!(
        "is_current: {}",
        dash(pending.map(|p| engine.is_current(p)))
    )
}

fn run(
    id: &'static str,
    sequence: &'static str,
    steps: impl FnOnce(&mut Vec<String>, &Spy),
) -> Scenario {
    let spy = Spy::default();
    let mut observed = Vec::new();
    steps(&mut observed, &spy);
    Scenario {
        id,
        sequence,
        observed,
        calls: spy.calls(),
    }
}

/// A permit under revision 1, then a replacement that is refused.
fn refused_replacement(candidate: Result<Policy, PolicyError>, o: &mut Vec<String>, spy: &Spy) {
    let mut engine = engine("example");
    let permit = decide(&engine, o);
    o.push(replace(&mut engine, candidate));
    o.push(format!("revision: {}", dash(engine.revision())));
    o.push(format!("bindings: {}", engine.bindings().len()));
    execute(&engine, permit, spy, o);
    decide(&engine, o);
}

pub fn all() -> Vec<Scenario> {
    vec![
        run(
            "V01",
            "permit under r1; replace with the same rules at r2; execute",
            |o, spy| {
                let mut engine = engine("example");
                let permit = decide(&engine, o);
                o.push(replace(&mut engine, Ok(example_at(2))));
                execute(&engine, permit, spy, o);
            },
        ),
        run(
            "V02",
            "after V01, the same call again; execute",
            |o, spy| {
                let mut engine = engine("example");
                let old = decide(&engine, o);
                o.push(replace(&mut engine, Ok(example_at(2))));
                drop(old);
                let new = decide(&engine, o);
                execute(&engine, new, spy, o);
            },
        ),
        run(
            "V03",
            "permit under r1; replace with r2 without the search rule; execute; call",
            |o, spy| {
                let mut engine = engine("example");
                let permit = decide(&engine, o);
                let without = policy(
                    2,
                    vec![],
                    vec![rule("never-send", "mail.send", "deny", &[])],
                );
                o.push(replace(&mut engine, Ok(without)));
                execute(&engine, permit, spy, o);
                decide(&engine, o);
            },
        ),
        run(
            "V04",
            "permit under r1; replace with an error; execute; call",
            |o, spy| {
                refused_replacement(invalid(), o, spy);
            },
        ),
        run(
            "V05",
            "permit under r1; replace with other content at r1; execute; call",
            |o, spy| {
                refused_replacement(Ok(named("work-bound").expect("a policy")), o, spy);
            },
        ),
        run(
            "V06",
            "engine at r2; replace with a valid r1; execute; call",
            |o, spy| {
                let mut engine = Engine::new(super::device(), example_at(2));
                let permit = decide(&engine, o);
                o.push(replace(&mut engine, Ok(example_at(1))));
                execute(&engine, permit, spy, o);
                decide(&engine, o);
            },
        ),
        run(
            "V07",
            "permit under r1; replace with an identical policy; execute",
            |o, spy| {
                let mut engine = engine("example");
                let permit = decide(&engine, o);
                o.push(replace(&mut engine, Ok(example_at(1))));
                execute(&engine, permit, spy, o);
            },
        ),
        run(
            "V08",
            "after V04, restore the last policy; execute the old permit; call",
            |o, spy| {
                let mut engine = engine("example");
                let old = decide(&engine, o);
                o.push(replace(&mut engine, invalid()));
                o.push(replace(&mut engine, Ok(example_at(1))));
                execute(&engine, old, spy, o);
                let new = decide(&engine, o);
                execute(&engine, new, spy, o);
            },
        ),
        run(
            "V09",
            "after V04, replace with a valid r2; call",
            |o, spy| {
                let mut engine = engine("example");
                o.push(replace(&mut engine, invalid()));
                o.push(replace(&mut engine, Ok(example_at(2))));
                let new = decide(&engine, o);
                execute(&engine, new, spy, o);
            },
        ),
        run(
            "V10",
            "pending under ask-work r1; replace with r2",
            |o, _| {
                let mut engine = engine("ask-work");
                let pending = pending(&engine, o);
                o.push(current(&engine, pending.as_ref()));
                o.push(replace(&mut engine, Ok(policy(2, vec![], vec![]))));
                o.push(current(&engine, pending.as_ref()));
            },
        ),
        run(
            "V11",
            "permit and pending of one engine given to another with an equal policy",
            |o, spy| {
                let first = engine("example");
                let second = engine("example");
                let permit = decide(&first, o);
                execute(&second, permit, spy, o);
                let asking = engine("ask-work");
                let other = engine("ask-work");
                let pending = pending(&asking, o);
                o.push(current(&other, pending.as_ref()));
            },
        ),
        run("V12", "one permit, one execute", |o, spy| {
            let engine = engine("example");
            let permit = decide(&engine, o);
            execute(&engine, permit, spy, o);
        }),
        run(
            "V13",
            "Engine::locked; call; replace with the example; call",
            |o, spy| {
                let mut engine = Engine::locked(super::device());
                decide(&engine, o);
                o.push(replace(&mut engine, Ok(example_at(1))));
                let permit = decide(&engine, o);
                execute(&engine, permit, spy, o);
            },
        ),
    ]
}
