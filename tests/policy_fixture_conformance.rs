//! Every recorded case of the fixture contract (decision 02) sent through the engine.
//!
//! Two cases differ, on purpose (research F2): they expect `unknown_mailbox` for an alias the
//! owner never declared. No policy can allow an undeclared alias, so through the engine they
//! are policy denials and reach no provider. The fixtures are not changed: they describe a
//! provider.

mod support;

const DIFFERING: [&str; 2] = ["alias-not-bound", "alias-for-unbound-mailbox"];

#[test]
fn every_recorded_case_through_the_engine() {
    let tally = support::conformance::tally();
    assert_eq!(tally.cases, 23);
    assert_eq!((tally.served, tally.invalid), (12, 9));
    assert_eq!(tally.differing, DIFFERING);
}
