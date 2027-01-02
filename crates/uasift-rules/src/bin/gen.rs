//! Writes the generated files of the `uasift` crate and the npm package, or with `--check`
//! reports the ones that are out of date and fails.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

fn main() -> ExitCode {
    let check = std::env::args().any(|a| a == "--check");
    match run(check) {
        Ok(0) => ExitCode::SUCCESS,
        Ok(stale) => {
            eprintln!("{stale} generated file(s) out of date: cargo run -p uasift-rules --bin gen");
            ExitCode::FAILURE
        }
        Err(e) => {
            eprintln!("gen: {e}");
            ExitCode::FAILURE
        }
    }
}

fn run(check: bool) -> Result<usize, String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let tables = uasift_rules::gen::build()?;
    let mut files: Vec<(PathBuf, String)> = uasift_rules::gen::rust_files(&tables)?
        .into_iter()
        .map(|(name, text)| (root.join("crates/uasift/src/tables").join(name), text))
        .collect();
    files.push((
        root.join("js/rules.js"),
        uasift_rules::gen::javascript(&tables)?,
    ));
    let mut stale = 0;
    for (path, text) in files {
        if check {
            let now = std::fs::read_to_string(&path).map_err(|e| format!("{path:?}: {e}"))?;
            if now != text {
                eprintln!("out of date: {}", path.display());
                stale += 1;
            }
        } else {
            std::fs::write(&path, text).map_err(|e| format!("{path:?}: {e}"))?;
        }
    }
    Ok(stale)
}
