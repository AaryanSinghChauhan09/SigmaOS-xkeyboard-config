#![forbid(unsafe_code)]
//! sigmaos-xkeyboard-config — X11 keyboard layout control via setxkbmap.

use std::env;
use std::path::PathBuf;
use std::process::{exit, Command};

fn which(prog: &str) -> Option<PathBuf> {
    for dir in env::split_paths(&env::var_os("PATH")?) {
        let cand = dir.join(prog);
        if cand.is_file() {
            return Some(cand);
        }
    }
    None
}

fn run(prog: &str, args: &[String]) -> i32 {
    let Some(p) = which(prog) else {
        eprintln!("sigmaos-xkeyboard-config: {prog} not found");
        return 1;
    };
    match Command::new(&p).args(args).status() {
        Ok(s) => s.code().unwrap_or(1),
        Err(e) => {
            eprintln!("sigmaos-xkeyboard-config: {e}");
            1
        }
    }
}

fn usage() -> ! {
    eprintln!("usage: sigmaos-xkeyboard-config <command> [args]");
    eprintln!("commands:");
    eprintln!("  list                list available layouts (xkbcomp)");
    eprintln!("  set <layout> [var]  set keyboard layout (e.g. us, de)");
    eprintln!("  status              show current layout");
    eprintln!("  models              list models");
    eprintln!("  options <opts>      set xkb options (e.g. ctrl:nocaps)");
    exit(2);
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    let code = match args[0].as_str() {
        "list" => run("localectl", &["list-x11-keymap-layouts".into()]),
        "set" => {
            let Some(layout) = args.get(1) else {
                eprintln!("sigmaos-xkeyboard-config: missing layout");
                exit(2);
            };
            let mut a = vec!["-layout".to_string(), layout.clone()];
            if let Some(var) = args.get(2) {
                a.push(var.clone());
            }
            run("setxkbmap", &a)
        }
        "status" => run("setxkbmap", &["-query".into()]),
        "models" => run("localectl", &["list-x11-keymap-models".into()]),
        "options" => {
            let Some(opts) = args.get(1) else {
                eprintln!("sigmaos-xkeyboard-config: missing options");
                exit(2);
            };
            run("setxkbmap", &["-option".into(), opts.clone()])
        }
        other => {
            eprintln!("sigmaos-xkeyboard-config: unknown command: {other}");
            usage();
        }
    };
    exit(code);
}
