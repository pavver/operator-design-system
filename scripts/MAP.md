# scripts

Checks and release helpers, run by hand and in CI.

- `check-css.sh` - checks the component stylesheets for duplicate keyframes and raw colors
- `check-features.sh` - runs clippy on each cargo feature of the web library on its own
- `check-status.py` - checks that each component's feature group matches its change history
- `egui-sync-status.py` - lists the changes each egui component has yet to port
- `release.sh` - bumps the version, runs the checks, commits and tags a release
