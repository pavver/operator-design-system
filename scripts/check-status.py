#!/usr/bin/env python3
"""Checks that each component's feature group matches its change history.

A component whose `kind = "new"` change is a draft belongs to the `draft` group;
once that change is approved it belongs to `reviewed`. Components without a feature of
the same name (grouped pages, extensions) are skipped.
"""
import sys
import tomllib
from pathlib import Path

root = Path(__file__).resolve().parent.parent
features = tomllib.loads((root / "web/operator-ui/Cargo.toml").read_text())["features"]
groups = {"reviewed": set(features["reviewed"]), "draft": set(features["draft"])}
errors = []
for spec in sorted((root / "docs/components").glob("*.md")):
    name = spec.stem
    base = [
        change["status"]
        for change in (tomllib.loads(p.read_text()) for p in (root / "docs/changes" / name).glob("*.toml"))
        if change["kind"] == "new"
    ]
    if len(base) != 1:
        errors.append(f"{name}: expected exactly one change with kind = \"new\", found {len(base)}")
        continue
    expected = "draft" if base[0] == "draft" else "reviewed"
    actual = [g for g, members in groups.items() if name in members]
    if actual and actual != [expected]:
        errors.append(f"{name}: in {actual} but its kind = \"new\" change makes it {expected}")
for error in errors:
    print(error, file=sys.stderr)
sys.exit(1 if errors else 0)
