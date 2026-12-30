//! Apps Script v2 generator (`frisket apps-script <docs|slides>`, `#34`).
//!
//! Emits least-privilege container-bound (`@OnlyCurrentDoc`) `.gs` executors, internal Workspace
//! library deployments, 20-line bound stubs, and `appsscript.json` manifests with pre-bound
//! `Docs` / `Slides` Advanced Services.

use std::path::Path;
use std::process::ExitCode;

use tauten::cap::WriteDir;

const DOCS_SIDEBAR_GS: &str = include_str!("../../../scripts/apps-script/docs-sidebar.gs");
const SLIDES_SIDEBAR_GS: &str = include_str!("../../../scripts/apps-script/slides-sidebar.gs");
const DOCS_MANIFEST_JSON: &str = include_str!("../../../scripts/apps-script/docs-appsscript.json");
const SLIDES_MANIFEST_JSON: &str =
    include_str!("../../../scripts/apps-script/slides-appsscript.json");

const DEFAULT_LIB_ID: &str = "YOUR_FRISKET_LIBRARY_SCRIPT_ID";

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum TargetKind {
    Docs,
    Slides,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum DeployMode {
    Standalone,
    Library,
    Stub,
}

pub(crate) struct GeneratedBundle {
    pub script_filename: String,
    pub script_source: String,
    pub manifest_json: String,
}

pub(crate) fn generate_bundle(
    target: TargetKind,
    mode: DeployMode,
    library_id: Option<&str>,
) -> GeneratedBundle {
    let lib_id = library_id.unwrap_or(DEFAULT_LIB_ID);
    match (target, mode) {
        (TargetKind::Docs, DeployMode::Standalone) => GeneratedBundle {
            script_filename: "frisket-docs-v2.gs".to_owned(),
            script_source: DOCS_SIDEBAR_GS.to_owned(),
            manifest_json: DOCS_MANIFEST_JSON.to_owned(),
        },
        (TargetKind::Slides, DeployMode::Standalone) => GeneratedBundle {
            script_filename: "frisket-slides-v2.gs".to_owned(),
            script_source: SLIDES_SIDEBAR_GS.to_owned(),
            manifest_json: SLIDES_MANIFEST_JSON.to_owned(),
        },
        (TargetKind::Docs, DeployMode::Library) => GeneratedBundle {
            script_filename: "frisket-docs-lib.gs".to_owned(),
            script_source: DOCS_SIDEBAR_GS.to_owned(),
            manifest_json: DOCS_MANIFEST_JSON.to_owned(),
        },
        (TargetKind::Slides, DeployMode::Library) => GeneratedBundle {
            script_filename: "frisket-slides-lib.gs".to_owned(),
            script_source: SLIDES_SIDEBAR_GS.to_owned(),
            manifest_json: SLIDES_MANIFEST_JSON.to_owned(),
        },
        (TargetKind::Docs, DeployMode::Stub) => GeneratedBundle {
            script_filename: "frisket-docs-stub.gs".to_owned(),
            script_source: docs_stub_gs(),
            manifest_json: stub_manifest_json("docs", "Docs", "documents.currentonly", lib_id),
        },
        (TargetKind::Slides, DeployMode::Stub) => GeneratedBundle {
            script_filename: "frisket-slides-stub.gs".to_owned(),
            script_source: slides_stub_gs(),
            manifest_json: stub_manifest_json(
                "slides",
                "Slides",
                "presentations.currentonly",
                lib_id,
            ),
        },
    }
}

fn docs_stub_gs() -> String {
    concat!(
        "/** @OnlyCurrentDoc — Frisket Docs Sync v2 bound stub (delegates to shared `FrisketLib`). */\n",
        "function _frisketEnv() {\n",
        "  return { Docs: Docs, DocumentApp: DocumentApp, CacheService: CacheService, Utilities: Utilities, HtmlService: HtmlService };\n",
        "}\n",
        "function onOpen() {\n",
        "  DocumentApp.getUi().createMenu('Frisket').addItem('Open Frisket Sync v2…', 'showFrisketSidebar').addToUi();\n",
        "}\n",
        "function showFrisketSidebar() { return FrisketLib.showFrisketSidebar(_frisketEnv()); }\n",
        "function exportFrisketBaseline(tabId) { return FrisketLib.exportFrisketBaseline(tabId, _frisketEnv()); }\n",
        "function preflightFrisketPatch(m) { return FrisketLib.preflightFrisketPatch(m, _frisketEnv()); }\n",
        "function applyFrisketStructureAndText(m) { return FrisketLib.applyFrisketStructureAndText(m, _frisketEnv()); }\n",
        "function uploadFrisketBlobChunk(k, i, d) { return FrisketLib.uploadFrisketBlobChunk(k, i, d, _frisketEnv()); }\n",
        "function applyFrisketImageOp(t, o, b) { return FrisketLib.applyFrisketImageOp(t, o, b, _frisketEnv()); }\n",
        "function applyFrisketStagedImageOp(t, o, k, n) { return FrisketLib.applyFrisketStagedImageOp(t, o, k, n, _frisketEnv()); }\n",
    )
    .to_owned()
}

fn slides_stub_gs() -> String {
    concat!(
        "/** @OnlyCurrentDoc — Frisket Slides Sync v2 bound stub (delegates to shared `FrisketLib`). */\n",
        "function _frisketSlidesEnv() {\n",
        "  return { Slides: Slides, SlidesApp: SlidesApp, CacheService: CacheService, Utilities: Utilities, HtmlService: HtmlService };\n",
        "}\n",
        "function onOpen() {\n",
        "  SlidesApp.getUi().createMenu('Frisket').addItem('Open Frisket Slides v2…', 'showFrisketSlidesSidebar').addToUi();\n",
        "}\n",
        "function showFrisketSlidesSidebar() { return FrisketLib.showFrisketSlidesSidebar(_frisketSlidesEnv()); }\n",
        "function exportFrisketSlideBaseline() { return FrisketLib.exportFrisketSlideBaseline(_frisketSlidesEnv()); }\n",
        "function preflightFrisketSlidePatch(m) { return FrisketLib.preflightFrisketSlidePatch(m, _frisketSlidesEnv()); }\n",
        "function applyFrisketSlideTextOps(m) { return FrisketLib.applyFrisketSlideTextOps(m, _frisketSlidesEnv()); }\n",
        "function uploadFrisketSlideBlobChunk(k, i, d) { return FrisketLib.uploadFrisketSlideBlobChunk(k, i, d, _frisketSlidesEnv()); }\n",
        "function applyFrisketSlideImageOp(o, b) { return FrisketLib.applyFrisketSlideImageOp(o, b, _frisketSlidesEnv()); }\n",
        "function applyFrisketSlideStagedImageOp(o, k, n) { return FrisketLib.applyFrisketSlideStagedImageOp(o, k, n, _frisketSlidesEnv()); }\n",
    )
    .to_owned()
}

fn stub_manifest_json(service_id: &str, symbol: &str, scope: &str, lib_id: &str) -> String {
    format!(
        "{{\n  \"timeZone\": \"Etc/UTC\",\n  \"exceptionLogging\": \"STACKDRIVER\",\n  \"runtimeVersion\": \"V8\",\n  \"dependencies\": {{\n    \"enabledAdvancedServices\": [\n      {{\n        \"userSymbol\": \"{symbol}\",\n        \"version\": \"v1\",\n        \"serviceId\": \"{service_id}\"\n      }}\n    ],\n    \"libraries\": [\n      {{\n        \"userSymbol\": \"FrisketLib\",\n        \"version\": \"1\",\n        \"libraryId\": \"{lib_id}\",\n        \"developmentMode\": false\n      }}\n    ]\n  }},\n  \"oauthScopes\": [\n    \"https://www.googleapis.com/auth/{scope}\",\n    \"https://www.googleapis.com/auth/script.container.ui\"\n  ]\n}}\n"
    )
}

#[tauten::startup]
fn write_bundle_dir(out_dir: &Path, bundle: &GeneratedBundle) -> Result<(), String> {
    let dir = WriteDir::open(out_dir)
        .map_err(|e| format!("could not open output dir `{}`: {e}", out_dir.display()))?;
    dir.write(&bundle.script_filename, bundle.script_source.as_bytes())
        .map_err(|e| format!("failed writing `{}`: {e}", bundle.script_filename))?;
    dir.write("appsscript.json", bundle.manifest_json.as_bytes())
        .map_err(|e| format!("failed writing `appsscript.json`: {e}"))
}

pub(crate) fn cmd_apps_script(args: &[String]) -> ExitCode {
    let Some(target_arg) = args.first().map(String::as_str) else {
        eprintln!(
            "usage: frisket apps-script <docs|slides> [--mode standalone|library|stub] [--library-id <SCRIPT_ID>] [-o <dir>]"
        );
        return ExitCode::from(2);
    };
    let target = match target_arg {
        "docs" => TargetKind::Docs,
        "slides" => TargetKind::Slides,
        other => {
            eprintln!(
                "frisket apps-script: unknown target `{other}` (expected `docs` or `slides`)"
            );
            return ExitCode::from(2);
        }
    };
    let mode_str = crate::parse_flag(&args[1..], "--mode").unwrap_or("standalone");
    let mode = match mode_str {
        "standalone" => DeployMode::Standalone,
        "library" => DeployMode::Library,
        "stub" => DeployMode::Stub,
        other => {
            eprintln!(
                "frisket apps-script: unknown mode `{other}` (expected standalone, library, or stub)"
            );
            return ExitCode::from(2);
        }
    };
    let lib_id = crate::parse_flag(&args[1..], "--library-id");
    let out_dir = crate::parse_output_flag(&args[1..]);
    let bundle = generate_bundle(target, mode, lib_id);

    if let Some(dir) = out_dir {
        if let Err(msg) = write_bundle_dir(&dir, &bundle) {
            eprintln!("frisket: {msg}");
            return ExitCode::from(2);
        }
        println!(
            "wrote {}/{} and {}/appsscript.json",
            dir.display(),
            bundle.script_filename,
            dir.display()
        );
    } else {
        print!("{}", bundle.script_source);
    }
    ExitCode::SUCCESS
}
