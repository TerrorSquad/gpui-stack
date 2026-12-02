//! `gpui-stack-cli`: the notes without the window. `ls`, `search <words>`, `add <title> [body]`; `--json` prints
//! JSON. The data folder is the window's (`GPUI_STACK_DATA_DIR`, else the platform's).
//!
//! It edits through the same `Edit` the window applies, so a rule about changes holds for both.

use gpui_stack_core::edits::Edit;
use gpui_stack_core::notes::{Note, Notes};
use std::fmt::Write as _;
use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};

const USAGE: &str = "usage: gpui-stack-cli [--json] <command>
  ls                   list the notes, newest first
  search <words>...    the notes with every word
  add <title> [body]   add a note";

fn main() -> ExitCode {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let json = args.iter().any(|a| a == "--json");
    args.retain(|a| a != "--json");
    match run(&args, json) {
        Ok(out) => {
            print!("{out}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("gpui-stack-cli: {e}");
            ExitCode::from(2)
        }
    }
}

fn run(args: &[String], json: bool) -> Result<String, String> {
    let env = |k: &str| std::env::var(k).ok();
    let data = gpui_stack_core::paths::data_dir(&env).ok_or("no data folder: set GPUI_STACK_DATA_DIR")?;
    let mut notes = Notes::load(&data).map_err(|e| e.to_string())?;
    let list = |hits: Vec<&Note>| -> String {
        if json {
            let rows: Vec<_> = hits
                .iter()
                .map(|n| serde_json::json!({ "id": n.id, "title": n.title, "body": n.body }))
                .collect();
            format!("{}\n", serde_json::Value::Array(rows))
        } else {
            hits.iter().fold(String::new(), |mut out, n| {
                let _ = writeln!(out, "{}\t{}", n.id, n.title);
                out
            })
        }
    };
    match args.split_first() {
        Some((cmd, [])) if cmd == "ls" => Ok(list(notes.search(""))),
        Some((cmd, words)) if cmd == "search" => Ok(list(notes.search(&words.join(" ")))),
        Some((cmd, [title, rest @ ..])) if cmd == "add" && rest.len() <= 1 => {
            let now = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |d| d.as_millis());
            let note = Note {
                id: notes.take_id(),
                title: title.clone(),
                body: rest.first().cloned().unwrap_or_default(),
                updated: u64::try_from(now).unwrap_or(u64::MAX),
            };
            let id = note.id;
            Edit::Add(note).apply(&mut notes).map_err(|e| e.to_string())?;
            notes.save(&data).map_err(|e| e.to_string())?;
            Ok(if json {
                format!("{{\"id\":{id}}}\n")
            } else {
                format!("{id}\n")
            })
        }
        _ => Err(USAGE.into()),
    }
}

#[cfg(test)]
mod tests {
    use super::run;

    #[test]
    fn unknown_commands_print_usage() {
        assert!(run(&["nope".into()], false).unwrap_err().starts_with("usage:"));
    }
}
