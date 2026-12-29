//! Frisket CLI edge (`#[tauten::startup]` mints narrow `ReadDir` / `WriteDir` capabilities).

#![forbid(unsafe_code)]

use std::env;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use frisket_engine::{
    GUIDE, check_source_with_assets, collect_asset_paths, format_source,
    render_source_html_with_assets, render_source_pdf_with_assets,
};
use frisket_model::diag::Report;
use frisket_model::layout::AssetMap;
use tauten::cap::{ReadDir, WriteDir};

#[tauten::startup]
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

#[tauten::startup]
fn read_doc_and_assets(path_str: &str) -> Result<(String, AssetMap), String> {
    let path = Path::new(path_str);
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let file_name = path
        .file_name()
        .ok_or_else(|| format!("invalid file path `{path_str}`"))?;
    let dir =
        ReadDir::open(parent).map_err(|e| format!("could not open `{}`: {e}", parent.display()))?;
    let src = dir
        .read_to_string(file_name)
        .map_err(|e| format!("could not read `{path_str}`: {e}"))?;

    let mut assets = AssetMap::default();
    for rel in collect_asset_paths(&src) {
        if rel.ends_with(".png")
            && let Ok(bytes) = dir.read(&rel)
        {
            assets.pngs.insert(rel, bytes);
        }
    }
    Ok((src, assets))
}

#[tauten::startup]
fn write_output(out_path: &Path, bytes: &[u8]) -> Result<(), String> {
    let parent = out_path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let file_name = out_path
        .file_name()
        .ok_or_else(|| format!("invalid output path `{}`", out_path.display()))?;
    let dir = WriteDir::open(parent)
        .map_err(|e| format!("could not open `{}`: {e}", parent.display()))?;
    dir.write(file_name, bytes)
        .map_err(|e| format!("failed writing `{}`: {e}", out_path.display()))
}

fn cmd_check(args: &[String]) -> ExitCode {
    let Some(path) = args.first() else {
        eprintln!("usage: frisket check <file.md> [--format json|text]");
        return ExitCode::from(2);
    };
    let format = parse_format_flag(&args[1..]);
    let (src, assets) = match read_doc_and_assets(path) {
        Ok(pair) => pair,
        Err(msg) => {
            eprintln!("frisket: {msg}");
            return ExitCode::from(2);
        }
    };
    let (_placed, report) = check_source_with_assets(&src, &assets);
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
    let (src, _) = match read_doc_and_assets(path) {
        Ok(pair) => pair,
        Err(msg) => {
            eprintln!("frisket: {msg}");
            return ExitCode::from(2);
        }
    };
    let (formatted, report) = format_source(&src);
    let Some(out) = formatted else {
        print_report(path, &report, "text");
        return ExitCode::from(1);
    };
    if check_only && out != src {
        eprintln!("{path}: not canonically formatted (run `frisket fmt {path}`)");
        return ExitCode::from(1);
    }
    if !check_only {
        print!("{out}");
    }
    ExitCode::SUCCESS
}

fn cmd_render(args: &[String]) -> ExitCode {
    let Some(path) = args.first() else {
        eprintln!("usage: frisket render <file.md> -o <out.pdf|out.html>");
        return ExitCode::from(2);
    };
    let Some(out_path) = parse_output_flag(&args[1..]) else {
        eprintln!("frisket render: missing `-o <output>`");
        return ExitCode::from(2);
    };
    let (src, assets) = match read_doc_and_assets(path) {
        Ok(pair) => pair,
        Err(msg) => {
            eprintln!("frisket: {msg}");
            return ExitCode::from(2);
        }
    };
    let is_pdf = out_path
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("pdf"));

    let (bytes_opt, report) = if is_pdf {
        render_source_pdf_with_assets(&src, &assets)
    } else {
        let (h, r) = render_source_html_with_assets(&src, &assets);
        (h.map(String::into_bytes), r)
    };
    let Some(bytes) = bytes_opt else {
        print_report(path, &report, "text");
        return ExitCode::from(1);
    };
    if let Err(msg) = write_output(&out_path, &bytes) {
        eprintln!("frisket: {msg}");
        return ExitCode::from(2);
    }
    print_report(path, &report, "text");
    ExitCode::SUCCESS
}

fn parse_format_flag(args: &[String]) -> &str {
    let mut i = 0;
    while i + 1 < args.len() {
        if args[i] == "--format" {
            return args[i + 1].as_str();
        }
        i += 1;
    }
    "json"
}

fn parse_output_flag(args: &[String]) -> Option<PathBuf> {
    let mut i = 0;
    while i + 1 < args.len() {
        if args[i] == "-o" || args[i] == "--output" {
            return Some(PathBuf::from(&args[i + 1]));
        }
        i += 1;
    }
    None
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
    println!("  frisket render <file.md> -o <out.pdf|out.html>");
}
