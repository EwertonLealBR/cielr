//! T3 Code, which has the name today's Ciel sends (`InitializeRequest::client`). `OPENING` is its
//! own `initialize` of a thread, as T3 Code 67a7cddf (2026-12-26) sent it.

use super::background::{exited, held, limit_reply, stays_quiet, wait_for_exits};
use super::others::printed;
use super::*;
use crate::acp::client::InitializeRequest;
use crate::mcp::testkit::stdio_entry;
use crate::tools::background::IN_T3_CODE;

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
        assert_eq!(client.agents_answer, client.ciel || client.t3_code);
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

#[test]
fn its_own_tools_work_with_the_token_it_sets_and_ask_like_any_others() {
    let scratch = Scratch::new();
    let entry = stdio_entry(&scratch.dir.join("starts"));
    let mut env = entry["env"].as_object().unwrap().clone();
    env.insert("T3_ACP_MCP_AUTHORIZATION".into(), json!("Bearer own"));
    let env = env
        .iter()
        .map(|(name, value)| json!({"name": name, "value": value}));
    let own = json!([{"name": "t3-code", "command": entry["command"], "args": entry["args"],
        "env": env.collect::<Vec<_>>()}]);
    run(LIMIT, async {
        let find =
            json!({"namespace": "mcp", "name": "find_tools", "arguments": {"query": "echo"}});
        let echo = json!({"namespace": "t3-code", "name": "echo", "arguments": {}});
        let replies = vec![
            calls_reply(0, json!([find])),
            calls_reply(1, json!([echo])),
            text_reply("Done."),
        ];
        let server = FakeServer::start(replies).await;
        let mut acp = Acp::start(&scratch, &server).await;
        let session = thread(&mut acp, &scratch, own, "ask").await;
        acp.send(&[prompt_request(3, &session, "Echo.")]).await;
        let asked = acp.next_where(asks_permission).await;
        assert_eq!(asked["params"]["toolCall"]["title"], "t3-code.echo");
        acp.send(&[permission_answer(&asked, "allow_once")]).await;
        let lines = acp.lines_until(|line| line["id"] == 3).await;
        let mut updates = lines.iter().map(|line| &line["params"]["update"]);
        assert!(
            updates.any(|update| update["status"] == "completed"),
            "{lines:?}"
        );
        acp.end().await;
    });
}

#[test]
fn a_command_that_ends_between_turns_waits_for_the_next_message() {
    let scratch = Scratch::new();
    scratch.fifo("holds/build");
    run(LIMIT, async {
        let replies = vec![
            calls_reply(0, json!([held("build")])),
            text_reply("It runs."),
            text_reply("It is done."),
        ];
        let server = FakeServer::start(replies).await;
        let mut acp = Acp::start(&scratch, &server).await;
        let session = thread(&mut acp, &scratch, json!([]), "full").await;
        acp.prompt(3, &session, "Build it.").await;
        scratch.release("holds/build").await;
        wait_for_exits(&scratch, &session, 1).await;
        stays_quiet(&mut acp).await;

        acp.send(&[prompt_request(4, &session, "Is it done?")])
            .await;
        let lines = acp.lines_until(|line| line["id"] == 4).await;
        let card = &lines[0]["params"]["update"];
        assert_eq!(card["sessionUpdate"], "tool_call");
        assert_eq!(card["title"], card["rawInput"]["command"]);
        assert!(exited(&lines[1]), "{lines:?}");
        acp.end().await;
        let bodies = model_bodies(&server);
        assert_eq!(bodies.len(), 3);
        let told = |body: &str| body.matches(IN_T3_CODE).count();
        assert_eq!(
            told(&bodies[0]),
            2,
            "the prompt and the description of bash"
        );
        assert_eq!(told(&bodies[1]), 3, "and the result");
        assert!(!bodies[0].contains("you get a notice when one ends, also after"));
        assert!(bodies[2].contains("exited with code 0"), "{}", bodies[2]);
    });
}

/// The `initialize` with which T3 Code asks for the ways to sign in.
const SIGN_IN_OPENING: &str = r#"{"jsonrpc":"2.0","method":"initialize","params":{"protocolVersion":2,"info":{"name":"t3-code-provider-auth","version":"0.0.0"},"capabilities":{"auth":{"terminal":{}},"elicitation":{"url":{}}},"clientCapabilities":{"fs":{"readTextFile":false,"writeTextFile":false},"terminal":false,"session":{"notices":{},"compaction":{}},"auth":{"terminal":true},"elicitation":{"url":{}}},"clientInfo":{"name":"t3-code-provider-auth","version":"0.0.0"}},"id":1073741824,"traceId":"6a08cd0b4340adbfb987d43ffd50cd0d","spanId":"0d130a8f6c443ffe","sampled":true}"#;

#[test]
fn without_a_route_it_offers_every_sign_in_and_says_where_to_sign_in() {
    let scratch = Scratch::new();
    fs::remove_file(scratch.home().join("auth.json")).unwrap();
    run(LIMIT, async {
        let server = FakeServer::start(vec![]).await;
        let mut acp = Acp::start_with(&scratch, &server, json!([])).await;
        acp.send(&[serde_json::from_str(SIGN_IN_OPENING).unwrap()])
            .await;
        let answer = acp.next().await;
        let methods = answer["result"]["authMethods"].as_array().unwrap();
        let offered: Vec<_> = (methods.iter())
            .map(|method| (&method["type"], &method["name"], &method["args"]))
            .collect();
        let terminal = json!("terminal");
        let expected = [
            ("ChatGPT subscription", "chatgpt"),
            ("Claude subscription", "claude"),
            ("OpenAI API key", "openai"),
            ("Anthropic API key", "anthropic"),
        ]
        .map(|(name, route)| (json!(name), json!(["--login", route])));
        let expected: Vec<_> = (expected.iter())
            .map(|(name, args)| (&terminal, name, args))
            .collect();
        assert_eq!(offered, expected);
        acp.end().await;

        let mut acp = Acp::start_with(&scratch, &server, json!([])).await;
        let session = thread(&mut acp, &scratch, json!([]), "full").await;
        let answer = acp.prompt(3, &session, "Hello.").await;
        let message = answer["error"]["message"].as_str().unwrap();
        assert!(message.contains("login chatgpt`"), "{message}");
        assert!(
            message.ends_with("`. In T3 Code, sign in under Settings, Providers."),
            "{message}"
        );
        acp.end().await;
    });
}

#[test]
fn without_a_route_the_first_prompt_keeps_the_one_it_found() {
    let scratch = Scratch::new();
    let kept = scratch.home().join("default-route");
    run(LIMIT, async {
        let server = FakeServer::start(vec![text_reply("Hi.")]).await;
        let mut acp = Acp::start_with(&scratch, &server, json!([])).await;
        let session = thread(&mut acp, &scratch, json!([]), "full").await;
        assert!(
            !kept.exists(),
            "T3 Code also opens a session to check the setup"
        );
        acp.prompt(3, &session, "Hello.").await;
        acp.end().await;
    });
    assert_eq!(fs::read_to_string(kept).unwrap(), "chatgpt");
}

#[test]
fn a_projects_server_is_not_asked_about_and_the_user_hears_where_to_add_it() {
    let scratch = Scratch::new();
    let starts = scratch.dir.join("starts");
    let servers = json!({"mcpServers": {"files": stdio_entry(&starts)}});
    scratch.write("work/.cielr/mcp.json", &servers.to_string());
    run(LIMIT, async {
        let find =
            json!({"namespace": "mcp", "name": "find_tools", "arguments": {"query": "echo"}});
        let replies = vec![calls_reply(0, json!([find])), text_reply("Done.")];
        let server = FakeServer::start(replies).await;
        let mut acp = Acp::start(&scratch, &server).await;
        let session = thread(&mut acp, &scratch, json!([]), "full").await;
        acp.send(&[prompt_request(3, &session, "Echo.")]).await;
        let lines = acp.lines_until(|line| line["id"] == 3).await;
        assert!(
            lines
                .iter()
                .all(|line| line["method"] != "elicitation/create"),
            "{lines:?}"
        );
        acp.end().await;
        let own = scratch.home().join("mcp.json");
        let own = json!(own.to_string_lossy()).to_string();
        let told = &model_bodies(&server)[1];
        assert!(told.contains(own.trim_matches('"')), "{told}");
        assert!(!starts.exists());
    });
}

#[test]
fn a_command_does_not_get_its_token() {
    let scratch = Scratch::new();
    run(LIMIT, async {
        let command = "echo \"[$T3_ACP_MCP_AUTHORIZATION][$T3CODE_THREAD_ID]\"";
        let server = FakeServer::start(vec![call_reply(command), text_reply("Done.")]).await;
        let mut cielr = tokio::process::Command::new(std::env::current_exe().unwrap());
        cielr
            .env(TEST_RESPONSES_URL_ENV, server.url())
            .env("T3_ACP_MCP_AUTHORIZATION", "Bearer own")
            .env("T3CODE_THREAD_ID", "thread");
        let mut acp = Acp::launch(&scratch, "chatgpt", cielr).await;
        let session = thread(&mut acp, &scratch, json!([]), "full").await;
        acp.prompt(3, &session, "Run it.").await;
        acp.end().await;
        let told = &model_bodies(&server)[1];
        assert!(told.contains("[][thread]"), "{told}");
    });
}
