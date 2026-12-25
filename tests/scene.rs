//! The scene boundary: docs/scene.md and README.md are checked against VISN, and the command
//! line against docs/scene.md XII.

use serde_json::Value;
use std::io::Write;
use std::process::{Command, Output, Stdio};
use visn::{Request, scene, views};

/// The body of every fence in `lang`, with the line it starts on.
fn fences(text: &str, lang: &str) -> Vec<(usize, String)> {
    let mut fences = Vec::new();
    let mut lines = text.lines().enumerate();
    while let Some((i, line)) = lines.next() {
        if line.trim_end().strip_prefix("```") == Some(lang) {
            let body: Vec<&str> = lines
                .by_ref()
                .map(|(_, l)| l)
                .take_while(|l| l.trim_end() != "```")
                .collect();
            fences.push((i + 2, body.join("\n")));
        }
    }
    fences
}

/// Whether every field `shown` has is the same in `got`. An object may leave fields out; a list
/// shows every element.
fn shows(got: &Value, shown: &Value) -> bool {
    match (got, shown) {
        (Value::Object(got), Value::Object(shown)) => shown
            .iter()
            .all(|(k, v)| got.get(k).is_some_and(|g| shows(g, v))),
        (Value::Array(got), Value::Array(shown)) => {
            got.len() == shown.len() && got.iter().zip(shown).all(|(g, s)| shows(g, s))
        }
        _ => got == shown,
    }
}

/// The built-in views, as a checkout of any line ending reads them.
fn built_in() -> [String; 2] {
    [views::LANES, views::ORBIT].map(|v| v.replace("\r\n", "\n"))
}

/// Sends every request in `file` again and compares the scene under it: field by field, or, when
/// `trimmed`, every field the file shows. Returns the requests.
fn every_scene_is_the_real_one(file: &str, trimmed: bool) -> Vec<Request> {
    let text = std::fs::read_to_string(format!("{}/{file}", env!("CARGO_MANIFEST_DIR"))).unwrap();
    let fences = fences(&text, "json");
    let mut fences = fences.iter();
    let mut requests = Vec::new();
    while let Some((line, body)) = fences.next() {
        let v: Value = serde_json::from_str(body).unwrap_or_else(|e| panic!("{file}:{line}: {e}"));
        if v.get("source").is_none() {
            continue;
        }
        let req: Request =
            serde_json::from_value(v).unwrap_or_else(|e| panic!("{file}:{line}: {e}"));
        // Every view a file sends is a built-in view, or a copy that starts as one.
        if let Some(view) = &req.view {
            assert!(
                built_in().iter().any(|b| view.starts_with(b.as_str())),
                "{file}:{line}: the view is not a built-in view"
            );
        }
        let (line, body) = fences
            .next()
            .unwrap_or_else(|| panic!("{file}:{line}: no scene after the request"));
        let want: Value =
            serde_json::from_str(body).unwrap_or_else(|e| panic!("{file}:{line}: {e}"));
        let got = serde_json::to_value(scene(&req)).unwrap();
        if trimmed {
            assert!(
                shows(&got, &want),
                "{file}:{line}: the scene differs: {got:#}"
            );
        } else {
            assert_eq!(got, want, "{file}:{line}: the scene differs");
        }
        requests.push(req);
    }
    assert!(!requests.is_empty(), "{file} has no request");
    requests
}

#[test]
fn every_scene_in_docs_scene_is_the_real_one() {
    every_scene_is_the_real_one("docs/scene.md", false);
}

#[test]
fn every_scene_in_the_readme_is_the_real_one() {
    let requests = every_scene_is_the_real_one("README.md", true);
    // Every program and view the README shows is one its requests send, and every program its
    // requests send is shown.
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/README.md")).unwrap();
    let shown: Vec<String> = fences(&text, "isn")
        .into_iter()
        .map(|(_, body)| body + "\n")
        .collect();
    let views = built_in();
    for text in &shown {
        let sent = requests.iter().any(|r| {
            r.source == *text
                || r.view
                    .as_ref()
                    .is_some_and(|v| views.contains(text) && v.starts_with(text.as_str()))
        });
        assert!(sent, "README.md shows a program no request sends:\n{text}");
    }
    for r in &requests {
        assert!(
            shown.contains(&r.source),
            "README.md does not show {:?}",
            r.source
        );
        if let Some(view) = &r.view {
            assert!(
                views
                    .iter()
                    .any(|v| view.starts_with(v.as_str()) && shown.contains(v)),
                "README.md does not show the view its request sends"
            );
        }
    }
}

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
        "invalid request: unknown field `qurey`, expected one of `source`, `view`, `query`, `at`, `budget`, `spread` at line 1 column 22"
    );

    // A spread is over points or over streams, not both.
    let mixed = visn(
        &["scene"],
        br#"{"source": "", "query": "v", "at": "0", "spread": {"name": "k", "stream": "f"}}"#,
    );
    assert_eq!(mixed.status.code(), Some(2));
    assert_eq!(
        String::from_utf8(mixed.stderr).unwrap().trim_end(),
        "invalid request: a spread has `name` and `over`, or `stream` with `index` and `streams` optional at line 1 column 79"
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
