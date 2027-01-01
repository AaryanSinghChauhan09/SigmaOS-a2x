// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
#![deny(clippy::all)]
//! a2x — asciidoc backend driver: resolve backend, print command plan.

use std::env;
use std::process::ExitCode;

use sigmaos_a2x::{A2x, Attributes};

const USAGE: &str = "usage: a2x [options] <file.adoc>...\n\
\x20  Resolves the backend and prints the asciidoc argv + postprocess\n\
\x20  command a2x would run.\n\
\x20options:\n\
\x20  -b, --backend=NAME    backend (docbook45 docbook5 xhtml11 htmlhelp\n\
\x20                        manpage text pdf; aliases db/xhtml/html/man/txt)\n\
\x20  -f, --format=NAME     same as --backend\n\
\x20  -d, --doctype=DT      article|book (docbook backends only)\n\
\x20  -a ATTR=VAL|-a ATTR!  document attribute\n\
\x20  -D ATTR=VAL           backend attribute\n\
\x20  -D, --destination-dir=DIR\n\
\x20      --json            emit machine-readable plan JSON\n\
\x20      --dry-run         print plan without executing (default)\n\
\x20  -h, --help            this help\n\
\x20  -V, --version         print version\n";

fn json_escape(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}

fn main() -> ExitCode {
    let mut a = A2x {
        inputs: vec![],
        backend: None,
        doctype: None,
        attrs: Attributes::default(),
        format: None,
        conf_files: vec![],
        destination_dir: None,
    };
    let mut json = false;
    let mut dry_run = true;
    let mut i = 1;
    let argv: Vec<String> = env::args().collect();
    while i < argv.len() {
        let arg = &argv[i];
        let take_value = |i: &mut usize| -> Option<String> {
            if let Some((_, v)) = arg.split_once('=') {
                return Some(v.to_string());
            }
            *i += 1;
            argv.get(*i).cloned()
        };
        match arg.as_str() {
            "-h" | "--help" => {
                print!("{USAGE}");
                return ExitCode::SUCCESS;
            }
            "-V" | "--version" => {
                println!("a2x {}", env!("CARGO_PKG_VERSION"));
                return ExitCode::SUCCESS;
            }
            "--json" => json = true,
            "--dry-run" => dry_run = true,
            "-b" | "--backend" => {
                a.backend = take_value(&mut i);
            }
            "-f" | "--format" => {
                a.format = take_value(&mut i);
            }
            "-d" | "--doctype" => {
                a.doctype = take_value(&mut i);
            }
            "-a" => {
                i += 1;
                match argv.get(i).and_then(|s| Attributes::parse_arg(s).ok()) {
                    Some((k, v)) => {
                        a.attrs.doc.insert(k, v);
                    }
                    None => {
                        eprintln!("a2x: -a requires name=value or name!");
                        return ExitCode::from(2);
                    }
                }
            }
            "-D" => {
                i += 1;
                match argv.get(i).and_then(|s| Attributes::parse_arg(s).ok()) {
                    Some((k, v)) => {
                        a.attrs.backend.insert(k, v);
                    }
                    None => {
                        eprintln!("a2x: -D requires name=value");
                        return ExitCode::from(2);
                    }
                }
            }
            "--destination-dir" => {
                a.destination_dir = take_value(&mut i);
            }
            s if s.starts_with("--backend=") => a.backend = Some(s[10..].to_string()),
            s if s.starts_with("--format=") => a.format = Some(s[9..].to_string()),
            s if s.starts_with("--doctype=") => a.doctype = Some(s[10..].to_string()),
            s if s.starts_with("--destination-dir=") => {
                a.destination_dir = Some(s[18..].to_string());
            }
            s if s.starts_with('-') => {
                eprintln!("a2x: unknown option {s:?}");
                eprint!("{USAGE}");
                return ExitCode::from(2);
            }
            s => {
                a.inputs.push(s.to_string());
            }
        }
        i += 1;
    }
    if a.inputs.is_empty() {
        eprint!("{USAGE}");
        return ExitCode::from(2);
    }

    let mut plans = Vec::new();
    for input in &a.inputs {
        match a.asciidoc_argv(input) {
            Ok(argv) => {
                let out = a.output_name(input).ok();
                if json {
                    let argv_json: Vec<String> = argv.iter().map(|s| json_escape(s)).collect();
                    let out_json = out
                        .as_deref()
                        .map(json_escape)
                        .unwrap_or_else(|| "null".to_string());
                    plans.push(format!(
                        "{{\"input\":{},\"argv\":[{}],\"output\":{out_json}}}",
                        json_escape(input),
                        argv_json.join(",")
                    ));
                } else {
                    println!("{}", argv.join(" "));
                    if let Some(out) = out {
                        println!("# output: {out}");
                    }
                }
            }
            Err(e) => {
                eprintln!("a2x: {e}");
                return ExitCode::from(1);
            }
        }
    }
    if json {
        let post_json = a
            .postprocess_argv()
            .map(|p| {
                let items: Vec<String> = p.iter().map(|s| json_escape(s)).collect();
                format!("[{}]", items.join(","))
            })
            .unwrap_or_else(|| "null".to_string());
        println!(
            "{{\"dry_run\":{dry_run},\"plans\":[{}],\"postprocess\":{post_json}}}",
            plans.join(",")
        );
    } else if let Some(post) = a.postprocess_argv() {
        println!("# then: {}", post.join(" "));
    }
    ExitCode::SUCCESS
}
