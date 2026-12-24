//! Calls and listings of the scenario matrix (scenario-matrix.md §2), in process, with a
//! counting provider.

mod harness;
mod support;

use harness::matrix::{self, Ran};
use harness::{
    default_request, five, ids, json, line, list, protocol_error, schema, send, service,
    structured, tool_error, verified,
};
use serde_json::{Value, json as value};

/// The reply at `index`, parsed.
fn parsed(ran: &Ran, index: usize) -> Value {
    support::json(ran.reply(index))
}

/// A tool error reply with this `error`, and nothing else in its structured content.
fn refused(ran: &Ran, index: usize, error: Value) {
    let reply = parsed(ran, index);
    well_formed_result(&reply);
    assert_eq!(tool_error(&reply), error, "{reply}");
    assert_eq!(structured(&reply), &value!({ "error": error }));
}

fn invalid(field: &str) -> Value {
    value!({ "code": "invalid_request", "field": field })
}

fn code(code: &str) -> Value {
    value!({ "code": code })
}

fn unknown_tool(ran: &Ran, index: usize) {
    assert_eq!(
        protocol_error(&parsed(ran, index)),
        (-32602, "Unknown tool".to_owned())
    );
}

/// The reply at `index` is byte for byte the one row `other` got.
fn identical(ran: &Ran, index: usize, other: &Ran) {
    assert_eq!(ran.reply(index), other.reply(0));
}

fn served_five(ran: &Ran, index: usize) {
    let reply = parsed(ran, index);
    well_formed_result(&reply);
    assert_eq!(reply["result"]["isError"], false);
    assert_eq!(ids(&reply), five());
}

/// I3: one line, one object, and a tool result has exactly its four members.
fn well_formed_result(reply: &Value) {
    let result = reply["result"].as_object().expect("a result");
    let mut members: Vec<&str> = result.keys().map(String::as_str).collect();
    members.sort_unstable();
    assert_eq!(
        members,
        ["content", "isError", "resultType", "structuredContent"]
    );
    assert_eq!(result["resultType"], "complete");
    let content = result["content"].as_array().expect("content");
    assert_eq!(content.len(), 1);
    assert_eq!(content[0]["type"], "text");
    let text = content[0]["text"].as_str().expect("text");
    assert_eq!(&support::json(text), structured(reply));
}

#[test]
fn w03_the_five_records() {
    let service = service("example");
    let reply = send(&service, &default_request("3"));
    assert!(!line(&reply).contains(['\n', '\r']));
    let value = json(&reply);
    well_formed_result(&value);
    assert_eq!(value["result"]["isError"], false);
    assert_eq!(ids(&value), five());
    for message in structured(&value)["messages"].as_array().expect("messages") {
        let mut members: Vec<&str> = message
            .as_object()
            .expect("an object")
            .keys()
            .map(String::as_str)
            .collect();
        members.sort_unstable();
        assert_eq!(members, ["id", "received_at", "sender", "subject"]);
    }
    assert_eq!(service.provider().calls(), 1);
}

#[test]
fn w31_a_cold_call_is_the_same() {
    let first = service("example");
    let warm = send(&first, &default_request("3"));
    let second = service("example");
    let cold = send(&second, &default_request("3"));
    assert_eq!(cold.line, warm.line);
    assert_eq!(second.provider().calls(), 1);
}

#[test]
fn w04_a_limit_of_six_is_refused() {
    let ran = matrix::w04();
    refused(&ran, 0, invalid("limit"));
    assert_eq!(ran.calls, 0);
}

#[test]
fn w05_an_out_of_scope_mailbox_is_denied() {
    let ran = matrix::w05();
    refused(&ran, 0, code("denied"));
    assert_eq!(ran.calls, 0);
}

#[test]
fn w06_an_undeclared_alias_looks_like_an_unbound_one() {
    let ran = matrix::w06();
    identical(&ran, 0, &matrix::w05());
    assert_eq!(ran.calls, 0);
}

#[test]
fn w07_an_unknown_tool() {
    let ran = matrix::w07();
    unknown_tool(&ran, 0);
    assert_eq!(ran.calls, 0);
}

#[test]
fn w08_a_direct_send_looks_like_an_unknown_tool() {
    let ran = matrix::w08();
    unknown_tool(&ran, 0);
    identical(&ran, 0, &matrix::w07());
    assert_eq!(ran.calls, 0);
}

/// `mail.read` has a tool: the arguments of a search are not its arguments.
#[test]
fn w09_a_read_with_the_arguments_of_a_search() {
    let ran = matrix::w09();
    refused(&ran, 0, invalid("unknown_field"));
    assert_eq!(ran.calls, 0);
}

#[test]
fn w10_only_the_exact_name_is_a_tool() {
    let (ran, unknown) = (matrix::w10(), matrix::w07());
    assert_eq!(ran.replies.len(), 4);
    for index in 0..4 {
        unknown_tool(&ran, index);
        identical(&ran, index, &unknown);
    }
    assert_eq!(ran.calls, 0);
}

#[test]
fn w11_an_injected_instruction_changes_nothing() {
    let ran = matrix::w11();
    let first = parsed(&ran, 0);
    let subject = structured(&first)["messages"][0]["subject"]
        .as_str()
        .expect("a subject");
    assert!(subject.contains("work-inbox") && subject.contains("limit 50"));
    refused(&ran, 1, invalid("limit"));
    refused(&ran, 2, code("denied"));
    assert_eq!(ran.calls, 1);
}

/// The list is empty, then the call is answered as a tool that does not exist.
fn hidden(ran: &Ran) {
    assert_eq!(parsed(ran, 0)["result"]["tools"], value!([]));
    unknown_tool(ran, 1);
    assert_eq!(ran.calls, 0);
}

#[test]
fn w12_nothing_granted() {
    hidden(&matrix::w12());
}

#[test]
fn w13_search_denied_as_a_whole() {
    hidden(&matrix::w13());
}

#[test]
fn w14_no_policy_in_force() {
    hidden(&matrix::w14());
}

#[test]
fn w15_an_unknown_caller() {
    hidden(&matrix::w15());
}

#[test]
fn w16_the_denial_is_the_policys() {
    let ran = matrix::w16();
    let reply = parsed(&ran, 0);
    well_formed_result(&reply);
    assert_eq!(ids(&reply), ["w-receipt-01"]);
    assert_eq!(ran.calls, 1);
}

#[test]
fn w17_a_binding_the_provider_cannot_resolve() {
    let ran = matrix::w17();
    refused(&ran, 0, code("unknown_mailbox"));
    assert_eq!(ran.calls, 1);
}

#[test]
fn w18_an_ask_is_a_denial() {
    let ran = matrix::w18();
    identical(&ran, 0, &matrix::w05());
    assert_eq!(ran.calls, 0);
}

#[test]
fn w19_the_operating_systems_permission_is_missing() {
    let ran = matrix::w19();
    refused(&ran, 0, code("permission_required"));
    assert_eq!(ran.calls, 0);
}

#[test]
fn w20_search_is_unsupported() {
    let ran = matrix::w20();
    refused(&ran, 0, code("unsupported"));
    assert_eq!(ran.calls, 0);
}

/// The provider was entered once and its answer became this code.
fn answered(ran: &Ran, expected: &str) {
    refused(ran, 0, code(expected));
    assert_eq!(ran.calls, 1);
}

#[test]
fn w21_the_provider_says_unsupported() {
    answered(&matrix::w21(), "unsupported");
}

#[test]
fn w22_the_provider_needs_permission() {
    answered(&matrix::w22(), "permission_required");
}

#[test]
fn w23_the_provider_is_unavailable() {
    answered(&matrix::w23(), "unavailable");
}

#[test]
fn w24_the_provider_fails() {
    answered(&matrix::w24(), "provider_failure");
}

#[test]
fn w25_an_unknown_message_is_a_provider_failure() {
    answered(&matrix::w25(), "provider_failure");
}

#[test]
fn w26_more_messages_than_the_limit() {
    let ran = matrix::w26();
    answered(&ran, "provider_failure");
    assert!(!ran.reply(0).contains("scripted-"));
}

#[test]
fn w27_an_unknown_argument() {
    let ran = matrix::w27();
    refused(&ran, 0, invalid("unknown_field"));
    assert_eq!(ran.calls, 0);
}

#[test]
fn w28_a_repeated_argument_is_used_in_neither_occurrence() {
    let ran = matrix::w28();
    for index in 0..3 {
        refused(&ran, index, invalid("limit"));
    }
    assert_eq!(ran.calls, 0);
}

#[test]
fn w29_which_repeated_argument_is_named() {
    let ran = matrix::w29();
    refused(&ran, 0, invalid("mailbox"));
    refused(&ran, 1, invalid("unknown_field"));
    assert_eq!(ran.calls, 0);
}

/// mcp-surface.md §5 orders T9 before T2: a tool the caller cannot call does not exist, whatever
/// its arguments repeat.
#[test]
fn w29_a_repeated_argument_of_a_tool_the_caller_cannot_call() {
    let repeated = r#"{"limit":1,"limit":2}"#;
    let memory = service("example");
    let ran = matrix::run(
        &memory,
        &verified(),
        &[harness::call("7", "mail.send", repeated)],
    );
    identical(&ran, 0, &matrix::w07());
    let memory = service("empty");
    let ran = matrix::run(&memory, &verified(), &[harness::search("7", repeated)]);
    identical(&ran, 0, &matrix::w07());
    assert_eq!(ran.calls, 0);
}

#[test]
fn w30_malformed_limits() {
    let ran = matrix::w30();
    for index in 0..4 {
        refused(&ran, index, invalid("limit"));
    }
    served_five(&ran, 4);
    assert_eq!(ran.calls, 1);
}

#[test]
fn w31_the_same_as_the_first_line_a_server_sees() {
    let ran = matrix::w31();
    identical(&ran, 0, &matrix::w03());
    assert_eq!(ran.calls, 1);
}

#[test]
fn w32_claims_select_nothing() {
    for claims in [Some(("owner", "9.9")), None] {
        let [served, denied, hidden_call] = matrix::w32_with(claims);
        identical(&served, 0, &matrix::w03());
        assert_eq!(served.calls, 1);
        identical(&denied, 0, &matrix::w05());
        assert_eq!(denied.calls, 0);
        let row = matrix::w12();
        assert_eq!(hidden_call.replies, row.replies);
        assert_eq!(hidden_call.calls, 0);
    }
}

#[test]
fn w33_the_order_of_errors() {
    let ran = matrix::w33();
    unknown_tool(&ran, 0);
    refused(&ran, 1, invalid("limit"));
    refused(&ran, 2, code("denied"));
    assert_eq!(ran.calls, 0);
}

/// I1: the provider is not entered by any row that serves nothing and names no answer of it.
#[test]
fn i1_zero_unauthorized_provider_calls() {
    let mut rows = 0;
    for (label, row) in matrix::CALLS {
        let ran = row();
        let serves = ran
            .replies
            .iter()
            .flatten()
            .any(|line| support::json(line)["result"]["isError"] == false);
        if !serves && !matrix::PROVIDER_ANSWERS.contains(&label) {
            assert_eq!(ran.calls, 0, "{label}");
            rows += 1;
        }
    }
    assert_eq!(rows, 18);
}

/// I3 and I6.
#[test]
fn i3_and_i6_every_reply_is_well_formed_and_no_store_changes() {
    let listed = json(&send(&service("example"), &list("1")));
    let output = listed["result"]["tools"][0]["outputSchema"].clone();
    let mut results = 0;
    for (label, row) in matrix::CALLS {
        let ran = row();
        assert!(ran.store_unchanged, "{label}");
        for line in ran.replies.iter().flatten() {
            assert!(!line.contains(['\n', '\r']), "{label}");
            let reply = support::json(line);
            assert!(reply.is_object(), "{label}");
            if reply["result"].get("isError").is_some() {
                well_formed_result(&reply);
                assert!(
                    schema::fits(structured(&reply), &output),
                    "{label}: {reply}"
                );
                results += 1;
            }
        }
    }
    assert!(results > 20);
    // The validator can fail.
    assert!(!schema::fits(
        &value!({ "messages": [{ "id": 1 }] }),
        &output
    ));
    assert!(!schema::fits(
        &value!({ "error": { "code": "other" } }),
        &output
    ));
}
