use assert_cmd::Command;

const KITCHEN_SINK: &str = "http://jane:doe@foo.bar:123/baz?hello=world#yay";

#[test]
fn kitchen_sink() -> Result<(), Box<dyn std::error::Error>> {
    let mut cmd = Command::cargo_bin("url_parser_cli")?;
    cmd
        .arg(KITCHEN_SINK);
    cmd.assert().success();

    let mut cmd = Command::cargo_bin("url_parser_cli")?;
    cmd
        .arg("--pretty")
        .arg(KITCHEN_SINK);
    cmd.assert()
        .success()
        .stdout(r#"UrlForOutput {
    scheme: "http",
    username: "jane",
    password: Some(
        "doe",
    ),
    host: Some(
        "foo.bar",
    ),
    port: Some(
        123,
    ),
    path: "/baz",
    query: Some(
        "hello=world",
    ),
    fragment: Some(
        "yay",
    ),
}
"#);

    Ok(())
}

#[test]
fn kitchen_sink_json() -> Result<(), Box<dyn std::error::Error>> {
    let mut cmd = Command::cargo_bin("url_parser_cli")?;
    cmd
        .arg("--json")
        .arg(KITCHEN_SINK);
    cmd.assert().success();

    let mut cmd = Command::cargo_bin("url_parser_cli")?;
    cmd
        .arg("--json")
        .arg("--pretty")
        .arg(KITCHEN_SINK);
    cmd.assert()
        .success()
        .stdout(r#"{
  "scheme": "http",
  "username": "jane",
  "password": "doe",
  "host": "foo.bar",
  "port": 123,
  "path": "/baz",
  "query": "hello=world",
  "fragment": "yay"
}
"#);

    Ok(())
}

#[test]
fn base_url() -> Result<(), Box<dyn std::error::Error>> {
    let mut cmd = Command::cargo_bin("url_parser_cli")?;
    cmd
        .arg("--json")
        .arg("--pretty")
        .arg("/one?two=three")
        .arg(KITCHEN_SINK);
    cmd.assert()
        .success()
        .stdout(r#"{
  "scheme": "http",
  "username": "jane",
  "password": "doe",
  "host": "foo.bar",
  "port": 123,
  "path": "/one",
  "query": "two=three",
  "fragment": null
}
"#);

    Ok(())
}

#[test]
fn parse_query_json() -> Result<(), Box<dyn std::error::Error>> {
    let mut cmd = Command::cargo_bin("url_parser_cli")?;
    cmd.arg("--json")
        .arg("--parse-query")
        .arg("?a+b=one%2Btwo&flag&a%20b=%E2%9C%93&=x%26y%3Dz&empty=#end")
        .arg(KITCHEN_SINK);
    let output = cmd.assert().success();
    let url: serde_json::Value = serde_json::from_slice(&output.get_output().stdout)?;
    assert_eq!(
        url["query"],
        serde_json::json!([
            ["a b", "one+two"],
            ["flag", ""],
            ["a b", "✓"],
            ["", "x&y=z"],
            ["empty", ""]
        ])
    );
    assert_eq!(url["path"], "/baz");
    assert_eq!(url["fragment"], "end");

    Ok(())
}

#[test]
fn parse_empty_query() -> Result<(), Box<dyn std::error::Error>> {
    for input in ["https://example.org/", "https://example.org/?"] {
        let mut cmd = Command::cargo_bin("url_parser_cli")?;
        cmd.args(["--json", "--pretty", "--parse-query", input]);
        let output = cmd.assert().success();
        let url: serde_json::Value = serde_json::from_slice(&output.get_output().stdout)?;
        assert_eq!(url["query"], serde_json::json!([]));
    }

    Ok(())
}

#[test]
fn parse_query_text() -> Result<(), Box<dyn std::error::Error>> {
    let mut cmd = Command::cargo_bin("url_parser_cli")?;
    cmd.args(["-q", "https://example.org/?q=hello+world"]);
    let output = cmd.assert().success();
    let text = std::str::from_utf8(&output.get_output().stdout)?;
    assert!(text.contains(r#"query: [("q", "hello world")]"#));

    Ok(())
}
