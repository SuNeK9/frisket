#!/usr/bin/env python3
"""Enforce Frisket's star topology: stage crates depend on frisket-model (and optionally
frisket-kernel), never on sibling stage crates. The kernel has zero dependencies."""
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
ALLOWED = {
    "frisket-kernel": set(),
    "frisket-model": {"frisket-kernel"},
    "frisket-source": {"frisket-kernel", "frisket-model"},
    "frisket-kit": {"frisket-kernel", "frisket-model"},
    "frisket-layout": {"frisket-kernel", "frisket-model"},
    "frisket-diff": {"frisket-kernel", "frisket-model"},
    "frisket-export-pdf": {"frisket-kernel", "frisket-model"},
    "frisket-export-docx": {"frisket-kernel", "frisket-model"},
    "frisket-export-pptx": {"frisket-kernel", "frisket-model"},
    "frisket-export-gdocs": {"frisket-kernel", "frisket-model"},
    "frisket-export-gslides": {"frisket-kernel", "frisket-model"},
    "frisket-export-html": {"frisket-kernel", "frisket-model"},
}


def main() -> int:
    faults = []
    for crate, allowed in ALLOWED.items():
        manifest = tomllib.loads((ROOT / "crates" / crate / "Cargo.toml").read_text())
        deps = set(manifest.get("dependencies", {}))
        if crate == "frisket-kernel" and deps:
            faults.append(f"{crate}: the kernel has no dependencies, found {sorted(deps)}")
        for dep in sorted(d for d in deps if d.startswith("frisket-") and d not in allowed):
            faults.append(f"{crate}: may not depend on {dep} (allowed: {sorted(allowed) or 'nothing'})")
    for fault in faults:
        print(f"STAR: {fault}")
    if faults:
        return 1
    print(f"STAR ok: {len(ALLOWED)} crates")
    return 0


if __name__ == "__main__":
    sys.exit(main())
