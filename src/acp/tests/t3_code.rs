//! T3 Code, which has the name today's Ciel sends (`InitializeRequest::client`). `OPENING` is its
//! own `initialize` of a thread, as T3 Code 67a7cddf (2026-12-26) sent it.

use super::background::limit_reply;
use super::others::printed;
use super::*;
use crate::acp::client::InitializeRequest;

const OPENING: &str = r#"{"jsonrpc":"2.0","method":"initialize","params":{"protocolVersion":2,"info":{"name":"t3-code","version":"0.0.0"},"capabilities":{"session":{"promptSuggestions":{}},"elicitation":{"form":{},"url":{}}},"clientCapabilities":{"fs":{"readTextFile":false,"writeTextFile":false},"terminal":false,"session":{"promptSuggestions":{},"notices":{},"compaction":{}},"plan":{},"elicitation":{"form":{},"url":{}}},"clientInfo":{"name":"t3-code","version":"0.0.0"}},"id":1073741824,"traceId":"03921ceebeb5cdd9ee73bc96d02264bf","spanId":"efb80e9603213073","sampled":true}"#;

/// A thread of T3 Code in mode `mode`, with the MCP servers `servers`.
async fn thread(acp: &mut Acp, scratch: &Scratch, servers: Value, mode: &str) -> String {
    acp.send(&[serde_json::from_str(OPENING).unwrap()]).await;
    acp.next().await;
    acp.initialized = true;
    let new = json!({"jsonrpc": "2.0", "id": 1, "method": "session/new",
        "params": {"cwd": scratch.work(), "mcpServers": servers}});
    acp.send(&[new]).await;
    let session = acp.next().await["result"]["sessionId"].clone();
    let session = session.as_str().unwrap().to_owned();
    acp.next().await;
    acp.set_option(2, &session, "mode", mode).await;
    session
}

#[test]
fn ciel_is_known_by_its_name_and_before_it_had_one_by_offering_no_plan() {
    let client = |name: &str, capabilities: Value| {
        let params = json!({"clientInfo": {"name": name}, "clientCapabilities": capabilities});
        let request: InitializeRequest = serde_json::from_value(params).unwrap();
        let client = request.client();
        (client.ciel, client.t3_code)
    };
    let plan = || json!({"plan": {}});
    assert_eq!(client("ciel", json!({})), (true, false));
    assert_eq!(client("ciel", plan()), (true, false));
    assert_eq!(client("t3-code", json!({})), (true, false));
    assert_eq!(client("t3-code", plan()), (false, true));
    assert_eq!(client("zed", json!({})), (false, false));
}

#[test]
fn a_command_shows_plain_output_live_and_a_limit_has_its_own_code() {
    let scratch = Scratch::new();
    run(LIMIT, async {
        let command = "echo first; sleep 1.5; echo last";
        let replies = vec![call_reply(command), text_reply("Done."), limit_reply()];
        let server = FakeServer::start(replies).await;
        let mut acp = Acp::start(&scratch, &server).await;
        let session = thread(&mut acp, &scratch, json!([]), "full").await;
        acp.send(&[prompt_request(3, &session, "Run it.")]).await;
        let lines = acp.lines_until(|line| line["id"] == 3).await;
        assert_eq!(printed(&lines), ["first\n"]);
        let done = lines
            .iter()
            .map(|line| &line["params"]["update"])
            .find(|update| update["status"] == "completed");
        let output = &done.unwrap()["content"][0]["content"]["text"];
        assert_eq!(output, "first\nlast");

        let error = acp.prompt(4, &session, "Go on.").await["error"].clone();
        assert_eq!(error["code"], -32003);
        assert_eq!(error["data"]["resetsAt"], "2030-01-01T00:00:00Z");
        acp.end().await;
    });
}
