//! Frisket CLI edge (`fs.read`, `fs.write`, `env`).

#![forbid(unsafe_code)]

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use frisket_engine::{GUIDE, check_source, format_source, render_source_html};
use frisket_model::diag::Report;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() || args[0] == "--help" || args[0] == "-h" {
        print_usage();
        return ExitCode::SUCCESS;
    }

    match args[0].as_str() {
        "guide" => {
            print!("{GUIDE}");
            ExitCode::SUCCESS
        }
        "check" => cmd_check(&args[1..]),
        "fmt" => cmd_fmt(&args[1..]),
        "render" => cmd_render(&args[1..]),
        other => {
            eprintln!(
                "frisket: unknown command `{other}` (try `frisket --help` or `frisket guide`)"
            );
            ExitCode::from(2)
        }
    }
}

fn cmd_check(args: &[String]) -> ExitCode {
    let Some(path) = args.first() else {
        eprintln!("usage: frisket check <file.md> [--format json|text]");
        return ExitCode::from(2);
    };
    let mut format = "json";
    let mut i = 1;
    while i < args.len() {
        if args[i] == "--format" && i + 1 < args.len() {
            format = args[i + 1].as_str();
            i += 2;
        } else {
            i += 1;
        }
    }

    let Ok(src) = fs::read_to_string(path) else {
        eprintln!("frisket: could not read `{path}`");
        return ExitCode::from(2);
    };
    let (_placed, report) = check_source(&src);
    print_report(path, &report, format);
    if report.ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}

fn cmd_fmt(args: &[String]) -> ExitCode {
    let Some(path) = args.first() else {
        eprintln!("usage: frisket fmt <file.md> [--check]");
        return ExitCode::from(2);
    };
    let check_only = args.iter().any(|a| a == "--check");
    let Ok(src) = fs::read_to_string(path) else {
        eprintln!("frisket: could not read `{path}`");
        return ExitCode::from(2);
    };
    let (formatted, report) = format_source(&src);
    let Some(out) = formatted else {
        print_report(path, &report, "text");
        return ExitCode::from(1);
    };
    if check_only {
        if out == src {
            return ExitCode::SUCCESS;
        }
        eprintln!("{path}: not canonically formatted (run `frisket fmt {path}`)");
        return ExitCode::from(1);
    }
    print!("{out}");
    ExitCode::SUCCESS
}

fn cmd_render(args: &[String]) -> ExitCode {
    let Some(path) = args.first() else {
        eprintln!("usage: frisket render <file.md> -o <out.html>");
        return ExitCode::from(2);
    };
    let mut out_path: Option<PathBuf> = None;
    let mut i = 1;
    while i < args.len() {
        if (args[i] == "-o" || args[i] == "--output") && i + 1 < args.len() {
            out_path = Some(PathBuf::from(&args[i + 1]));
            i += 2;
        } else {
            i += 1;
        }
    }
    let Some(out_path) = out_path else {
        eprintln!("frisket render: missing `-o <output>`");
        return ExitCode::from(2);
    };
    let Ok(src) = fs::read_to_string(path) else {
        eprintln!("frisket: could not read `{path}`");
        return ExitCode::from(2);
    };
    let (html_opt, report) = render_source_html(&src);
    let Some(html) = html_opt else {
        print_report(path, &report, "text");
        return ExitCode::from(1);
    };
    if let Err(e) = fs::write(&out_path, html) {
        eprintln!("frisket: failed writing `{}`: {e}", out_path.display());
        return ExitCode::from(2);
    }
    print_report(path, &report, "text");
    ExitCode::SUCCESS
}

fn print_report(path: &str, report: &Report, format: &str) {
    if format == "text" {
        let status = if report.ok { "ok" } else { "FAILED" };
        println!(
            "{path}: {status}, {} error(s), {} warning(s), {} page(s), kit {}",
            report.errors, report.warnings, report.pages, report.kit
        );
        for page in &report.reading {
            println!(
                "  page {} (fill {}%): {}",
                page.page, page.fill_percent, page.summary
            );
        }
        for d in &report.diagnostics {
            println!("  [{}] {:?}: {}", d.code, d.severity, d.message);
        }
    } else if let Ok(json) = serde_json::to_string_pretty(report) {
        println!("{json}");
    }
}

fn print_usage() {
    println!("frisket — formally verified document typesetter for agents");
    println!("  frisket guide");
    println!("  frisket check <file.md> [--format json|text]");
    println!("  frisket fmt <file.md> [--check]");
    println!("  frisket render <file.md> -o <out.html>");
}
