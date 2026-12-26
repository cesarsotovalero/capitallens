//! The program, the way that people and assistants use it.

use std::{
    io::Write,
    process::{Command, Output, Stdio},
};

fn run(arguments: &[&str], input: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_capitallens"))
        .args(arguments)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(input.as_bytes()).unwrap();
    child.wait_with_output().unwrap()
}

fn text(arguments: &[&str]) -> String {
    let output = run(arguments, "");
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn commands() {
    let price = text(&["price", "examples/home-loan.deal"]);
    assert!(price.contains("What decides: The Swedish floor"), "{price}");
    assert!(price.contains("106,500"), "{price}");
    let why = text(&["why", "examples/home-loan.deal", "standard_weight"]);
    assert!(why.contains("CRR 125(1): “the part of the exposure up to 55 % of the property value"), "{why}");
    let cheaper = text(&["cheaper", "examples/company-loan.deal", "--top", "1"]);
    assert!(cheaper.contains("The state guarantees half of the loan"), "{cheaper}");
    assert!(text(&["law", "CRR 125(1)"]).starts_with("Article 125 CRR"));
    assert_eq!(text(&["example", "company-loan"]), include_str!("../examples/company-loan.deal"));
    let json: serde_json::Value =
        serde_json::from_str(&text(&["price", "examples/loan-and-swap.deal", "--json"])).unwrap();
    assert!(json["results"]["capital"].is_u64());
}

#[test]
fn other_rules() {
    let file = std::env::temp_dir().join(format!("capitallens-{}.rules", std::process::id()));
    let rules =
        text(&["rules"]).replace("until 2027-12-30\n  when retail", "until 2026-01-01\n  when retail");
    std::fs::write(&file, rules).unwrap();
    let price = text(&["price", "examples/home-loan.deal", "--rules", file.to_str().unwrap()]);
    std::fs::remove_file(&file).unwrap();
    assert!(price.contains("What decides: The bank's own models"), "{price}");
}

#[test]
fn mistakes() {
    let output = run(&["law", "CRR 999"], "");
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).starts_with("CRR 999 is not here."));
}

#[test]
fn an_assistant() {
    let ask = |id: u8, tool: &str, arguments: serde_json::Value| {
        serde_json::json!({ "jsonrpc": "2.0", "id": id, "method": "tools/call",
            "params": { "name": tool, "arguments": arguments } })
        .to_string()
    };
    let deal = include_str!("../examples/home-loan.deal");
    let messages = [
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"test","version":"1"}}}"#.to_string(),
        r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#.to_string(),
        ask(2, "price", serde_json::json!({ "deal": deal })),
        ask(3, "why", serde_json::json!({ "deal": deal, "result": "swedish_weight" })),
        ask(4, "price", serde_json::json!({ "deal": "sales = many" })),
        ask(5, "inputs", serde_json::json!({})),
    ];
    let output = run(&["mcp"], &(messages.join("\n") + "\n"));
    let answers = String::from_utf8(output.stdout).unwrap();
    for part in ["106,500", "25 procent för svenska bolån", "line 1: ", "bostadsrättsförening"] {
        assert!(
            answers.contains(part),
            "no {part:?} in {answers}\n{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}
