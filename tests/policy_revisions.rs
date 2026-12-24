//! The revision scenarios V01 to V13 of
//! `specs/004-policy-engine/contracts/decision-matrix.md` §5: what a change of policy does to a
//! decision that has not yet executed. The scenarios themselves are in `support/scenarios.rs`.

mod support;

use sammy_core::{Engine, PolicyError, Replacement};
use support::scenarios::{self, example_at, invalid};

const ALLOW_1: &str = "decide: allow by search-personal-inbox under revision 1";
const ALLOW_2: &str = "decide: allow by search-personal-inbox under revision 2";
const STALE: &str = "execute: refused policy_changed, disclosure denied, revision 1";
const UNAVAILABLE: &str = "decide: deny policy_unavailable";
const SERVED: &str = "execute: served";
const LOCKED: &str = "replace: locked";

/// The expected steps and the provider calls of each scenario.
fn expected() -> Vec<(&'static str, Vec<&'static str>, usize)> {
    let locked = || {
        vec![
            ALLOW_1,
            LOCKED,
            "revision: -",
            "bindings: 0",
            STALE,
            UNAVAILABLE,
        ]
    };
    vec![
        ("V01", vec![ALLOW_1, "replace: installed 2", STALE], 0),
        (
            "V02",
            vec![ALLOW_1, "replace: installed 2", ALLOW_2, SERVED],
            1,
        ),
        (
            "V03",
            vec![
                ALLOW_1,
                "replace: installed 2",
                STALE,
                "decide: deny operation_not_granted",
            ],
            0,
        ),
        ("V04", locked(), 0),
        ("V05", locked(), 0),
        (
            "V06",
            vec![
                ALLOW_2,
                LOCKED,
                "execute: refused policy_changed, disclosure denied, revision 2",
                UNAVAILABLE,
            ],
            0,
        ),
        ("V07", vec![ALLOW_1, "replace: unchanged", SERVED], 1),
        (
            "V08",
            vec![
                ALLOW_1,
                LOCKED,
                "replace: installed 1",
                STALE,
                ALLOW_1,
                SERVED,
            ],
            1,
        ),
        (
            "V09",
            vec![LOCKED, "replace: installed 2", ALLOW_2, SERVED],
            1,
        ),
        (
            "V10",
            vec![
                "decide: ask by ask-work under revision 1",
                "is_current: true",
                "replace: installed 2",
                "is_current: false",
            ],
            0,
        ),
        (
            "V11",
            vec![
                ALLOW_1,
                STALE,
                "decide: ask by ask-work under revision 1",
                "is_current: false",
            ],
            0,
        ),
        ("V12", vec![ALLOW_1, SERVED], 1),
        (
            "V13",
            vec![UNAVAILABLE, "replace: installed 1", ALLOW_1, SERVED],
            1,
        ),
    ]
}

#[test]
fn every_revision_scenario_is_observed_as_specified() {
    let observed: Vec<_> = scenarios::all()
        .into_iter()
        .map(|s| (s.id, s.observed, s.calls))
        .collect();
    let expected: Vec<_> = expected()
        .into_iter()
        .map(|(id, steps, calls)| {
            let steps: Vec<String> = steps.into_iter().map(str::to_owned).collect();
            (id, steps, calls)
        })
        .collect();
    assert_eq!(observed.len(), 13);
    let differing: Vec<String> = observed
        .iter()
        .zip(&expected)
        .filter(|(observed, expected)| observed != expected)
        .map(|(observed, expected)| {
            format!(
                "{}: expected {expected:?}, observed {observed:?}",
                expected.0
            )
        })
        .collect();
    assert!(differing.is_empty(), "{}", differing.join("\n"));
}

/// While locked, the last policy that was in force still bounds what may replace it.
#[test]
fn a_lock_does_not_forget_the_last_revision() {
    let mut engine = Engine::new(support::device(), example_at(2));
    assert_eq!(engine.replace(invalid()), Replacement::Locked);
    assert_eq!(
        engine.replace::<PolicyError>(Ok(example_at(1))),
        Replacement::Locked
    );
    assert_eq!(
        engine.replace::<PolicyError>(Ok(support::policy(2, vec![], vec![]))),
        Replacement::Locked
    );
    assert!(matches!(
        engine.replace::<PolicyError>(Ok(example_at(2))),
        Replacement::Installed(_)
    ));
}
