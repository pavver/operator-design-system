# operator-ui-demo

The documentation site: renders `docs/**/*.md` at build time and shows live examples of every component.
Owns the build-time rendering and the site; the components come from `web/operator-ui/`.

- `build.rs` - renders the Markdown documentation into HTML at build time
- `build_history.rs` - parses the component change files and generates their code
- `build_history_tests.rs` - host tests of change schemas, ordering, rendering and Git links
- `src/` - the site: pages, navigation, history and translations
- `tests/` - host tests of the build-time documentation parser
