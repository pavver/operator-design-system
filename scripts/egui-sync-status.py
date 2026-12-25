#!/usr/bin/env python3
"""Shows what the egui implementation has to port after a design-system update.

Every egui component module declares `pub const SYNCED_TO: &str = "<change file stem>";`, the
latest change of `docs/changes/<component>/` it implements. The shared primitives in `core/`
declare theirs for `docs/changes/primitives/`. For each, this lists the change files that are
newer than its SYNCED_TO, then the specifications with no egui implementation yet.

Exits 1 when a SYNCED_TO names a change file that does not exist.
"""
import re
import sys
import tomllib
from pathlib import Path

root = Path(__file__).resolve().parent.parent
egui_src = root / "egui/operator-ui-egui/src"
changes = root / "docs/changes"
SYNCED = re.compile(r'pub const SYNCED_TO: &str =\s*"([^"]+)";')


def synced_to(module: Path):
    found = SYNCED.search(module.read_text())
    return found.group(1) if found else None


def implementations():
    """(spec name, module path) of the primitives and of every component module."""
    yield "primitives", egui_src / "core/mod.rs"
    for module in sorted((egui_src / "components").glob("*/mod.rs")):
        yield module.parent.name.replace("_", "-"), module


def summary(change: Path):
    entry = tomllib.loads(change.read_text())
    first = entry["en"]["summary"].strip().splitlines()[0]
    return f'{entry["kind"]}, {entry["status"]}: {first[:100]}'


errors = []
implemented = set()
behind = 0
for name, module in implementations():
    implemented.add(name)
    stem = synced_to(module)
    history = sorted(p.stem for p in (changes / name).glob("*.toml"))
    if stem is None:
        errors.append(f"{module.relative_to(root)}: no SYNCED_TO")
        continue
    if stem not in history:
        errors.append(f"{name}: SYNCED_TO {stem} is not in docs/changes/{name}/")
        continue
    newer = [s for s in history if s > stem]
    if not newer:
        print(f"{name}: up to date ({stem})")
        continue
    behind += 1
    print(f"{name}: {len(newer)} change(s) to port after {stem}")
    for s in newer:
        print(f"  {s}  {summary(changes / name / (s + '.toml'))}")

missing = sorted(p.stem for p in (root / "docs/components").glob("*.md") if p.stem not in implemented)
print(f"\n{len(implemented) - 1} components implemented; {behind} of them or the primitives behind their history.")
print(f"{len(missing)} specifications without an egui implementation:")
for name in missing:
    print(f"  {name}")
for error in errors:
    print(error, file=sys.stderr)
sys.exit(1 if errors else 0)
