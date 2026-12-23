//! Every recorded case of the mail contract, sent through `tools/call` under the grant `all`.

mod common;

use common::{TestResult, ask, cases, meta, search, start};
use sammy_mcp_probe::{request_line, validate};
use serde_json::{Value, json};

/// The number of recorded cases. Stated here so that a shortened file cannot pass.
const RECORDED: usize = 23;

#[test]
fn every_recorded_case_gives_its_recorded_outcome() -> TestResult {
    let cases = cases()?;
    let mut server = start("all")?;
    let listed = ask(&mut server, &request_line(1, "tools/list", &meta()))?;
    let schema = listed["result"]["tools"][0]["outputSchema"].clone();

    let mut ran = 0;
    let mut failures = Vec::new();
    for (id, case) in (2..).zip(&cases) {
        let label = case["label"].as_str().ok_or("a case has no label")?;
        let reply = ask(&mut server, &search(id, &case["request"].to_string()))?;
        let result = &reply["result"];
        let content = &result["structuredContent"];
        ran += 1;

        let expect = &case["expect"];
        let outcome = if expect.get("ids").is_some() {
            let ids: Vec<&Value> = content["messages"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|message| &message["id"])
                .collect();
            result["isError"] == false && json!(ids) == expect["ids"]
        } else {
            let mut error = json!({ "code": expect["error"] });
            if let Some(field) = expect.get("field") {
                error["field"] = field.clone();
            }
            result["isError"] == true && *content == json!({ "error": error })
        };
        if !outcome {
            failures.push(format!("{label}: outcome differs"));
        }
        if let Err(error) = validate(content, &schema) {
            failures.push(format!("{label}: the listed output schema: {error}"));
        }
        let fields = content["messages"].as_array().into_iter().flatten();
        for message in fields {
            if message.as_object().is_none_or(|members| members.len() != 4) {
                failures.push(format!("{label}: a message without exactly four fields"));
            }
        }
    }

    let stopped = server.stop()?;
    assert_eq!(stopped.status, 0);
    assert_eq!(failures, Vec::<String>::new());
    assert_eq!((ran, cases.len()), (RECORDED, RECORDED));
    Ok(())
}
