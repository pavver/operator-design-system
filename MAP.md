# Operator Design System

A design system for operator interfaces: specifications, tokens, and the libraries that implement them.
The Markdown specifications in `docs/` and the tokens in `tokens/` are the source of truth; code follows them.
Not here: applications that use the libraries.

- `.tasks/` - shared task templates and one-off scripts that migrated the change history
- `crates/operator-ui-tokens/` - the design tokens as Rust constants, shared by every Rust library
- `assets/` - brand images, screenshots, and the Cascadia Code font shared by the web site and the egui library
- `docs/` - the specifications, foundations and change history, in Markdown
- `egui/` - the egui implementation: the component library and its gallery
- `scripts/` - checks and release helpers run by hand and in CI
- `tokens/` - the token and icon definitions every implementation is generated from
- `tools/` - the token generator and the icon importer
- `web/` - the web implementation: the Leptos component library and the documentation site
