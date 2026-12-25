use std::io::Read;
use std::process::ExitCode;
use visn::{Request, scene};

const USAGE: &str = "usage: visn scene < REQUEST";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>()
        .as_slice()
    {
        ["scene"] => answer(),
        [cmd, ..] if *cmd != "scene" => {
            eprintln!("unknown command `{cmd}`");
            ExitCode::from(2)
        }
        _ => {
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
    }
}

/// A byte-order mark is an encoding artifact, not content.
fn strip_bom(text: String) -> String {
    match text.strip_prefix('\u{feff}') {
        Some(rest) => rest.to_owned(),
        None => text,
    }
}

/// Answers one request from standard input with its scene (docs/scene.md). Diagnostics are part
/// of the scene, so only a request that cannot be read fails.
fn answer() -> ExitCode {
    let mut text = String::new();
    if let Err(e) = std::io::stdin().read_to_string(&mut text) {
        eprintln!("cannot read the request: {e}");
        return ExitCode::from(2);
    }
    let req: Request = match serde_json::from_str(&strip_bom(text)) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("invalid request: {e}");
            return ExitCode::from(2);
        }
    };
    println!(
        "{}",
        serde_json::to_string(&scene(&req)).expect("a scene serializes")
    );
    ExitCode::SUCCESS
}
