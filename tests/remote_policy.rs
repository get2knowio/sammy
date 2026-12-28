//! The remote profile and the local one, through the service (spec 012,
//! contracts/policy-remote-profile.md §4).

mod harness;
mod support;

use harness::owner::{attached, await_pending, start, tell};
use harness::{
    HostWith, Rig, Sink, WAIT_MS, call, default_meta, default_read, default_request, discover,
    line, list, request, search, send, store,
};
use sammy::policy_file;
use sammy_core::Engine;
use sammy_mail_memory::MemoryProvider;

/// The answers and the audit file of [`local_run`], as they were on the commit before spec 012
/// (captured on that tree, then committed). The program's version is written `<version>`.
const BEFORE: &str = include_str!("../fixtures/remote/local-calls-before.txt");

/// A rig whose policy is read from this document by the product's loader.
fn rig_of_document(text: &str) -> Rig<MemoryProvider> {
    let policy = policy_file::load(text).expect("the document loads");
    Rig::new(
        Engine::new(support::device(), policy),
        MemoryProvider::new(store()),
        HostWith::ready(),
        Sink::default(),
        WAIT_MS,
    )
}

/// One fixed run of local calls of every kind: what each was answered, then the audit file.
fn local_run(document: &str) -> String {
    let rig = rig_of_document(document);
    let mut session = attached(&rig.service, "example");
    let mut answers = String::new();
    let mut said = |reply: &str| {
        answers.push_str("< ");
        answers.push_str(reply);
        answers.push('\n');
    };
    for request_line in [
        discover("1"),
        list("2"),
        default_request("3"),
        search(
            "4",
            r#"{"mailbox":"work-inbox","subject_contains":"receipt","limit":5}"#,
        ),
        call("5", "mail.send", "{}"),
        call("6", "shell.exec", "{}"),
        search("7", r#"{"mailbox":"personal-inbox"}"#),
        search(
            "8",
            r#"{"mailbox":"personal-inbox","mailbox":"work-inbox","subject_contains":"receipt","limit":5}"#,
        ),
        request("9", "resources/list", &default_meta()),
    ] {
        said(line(&send(&rig.service, &request_line)));
    }
    for (answer, id) in [("approve a-1", "10"), ("deny a-2", "11")] {
        let waiting = start(&rig.service, 2, &default_read(id));
        await_pending(&rig.service, 1);
        tell(&mut session, answer);
        said(&waiting.reply());
    }
    tell(&mut session, "revoke");
    said(line(&send(&rig.service, &default_request("12"))));
    said(line(&send(&rig.service, &list("13"))));
    drop(session);
    let version = format!(r#""version":"{}""#, env!("CARGO_PKG_VERSION"));
    format!(
        "{}{}",
        answers.replace(&version, r#""version":"<version>""#),
        rig.audit.text()
    )
}

#[test]
fn pr08_a_document_without_remote_answers_local_calls_as_before() {
    assert_eq!(local_run(support::EXAMPLE), BEFORE);
}
