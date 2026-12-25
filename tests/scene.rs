//! The command line: `visn scene` reads a request and writes its scene.

use serde_json::Value;
use std::io::Write;
use std::process::{Command, Output, Stdio};

fn visn(args: &[&str], stdin: &[u8]) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_visn"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(stdin).unwrap();
    child.wait_with_output().unwrap()
}

#[test]
fn scene_skips_a_byte_order_mark_and_refuses_an_unknown_field() {
    let request = "\u{feff}{\"source\": \"v() {\\n    [⇒] : { mark: dot, size: 1/2 },\\n}\\n\", \"query\": \"v\", \"at\": \"0\"}";
    let ok = visn(&["scene"], request.as_bytes());
    assert_eq!(ok.status.code(), Some(0));
    let got: Value = serde_json::from_slice(&ok.stdout).unwrap();
    assert_eq!(got["marks"][0]["mark"], "dot");
    assert_eq!(got["marks"][0]["size"]["value"]["key"], "1/2");

    let bad = visn(&["scene"], br#"{"source": "", "qurey": "v"}"#);
    assert_eq!(bad.status.code(), Some(2));
    assert!(bad.stdout.is_empty());
    assert_eq!(
        String::from_utf8(bad.stderr).unwrap().trim_end(),
        "invalid request: unknown field `qurey`, expected one of `source`, `query`, `at`, `budget`, `spread` at line 1 column 22"
    );
}

#[test]
fn scene_writes_its_errors_into_the_scene_and_exits_0() {
    let out = visn(
        &["scene"],
        br#"{"source": "v: 3\n", "query": "v", "at": "0"}"#,
    );
    assert_eq!(out.status.code(), Some(0));
    let got: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(got["diagnostics"][0]["code"], "not-a-block");
}

#[test]
fn anything_but_scene_is_a_usage_error() {
    for args in [&[][..], &["scene", "extra"], &["json"]] {
        let out = visn(args, b"");
        assert_eq!(out.status.code(), Some(2), "{args:?}");
        assert!(out.stdout.is_empty(), "{args:?}");
    }
    let missing = visn(&["scene"], br#"{"source": ""}"#);
    assert_eq!(missing.status.code(), Some(2));
    assert!(
        String::from_utf8(missing.stderr)
            .unwrap()
            .starts_with("invalid request: missing field `query`")
    );
}
