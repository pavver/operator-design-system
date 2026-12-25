# src

The documentation site: shell, routes, document pages and the live examples.

- `doc_page.rs` - the document article, localized content, examples and table of contents
- `docs.rs` - the documentation pages rendered by `build.rs`
- `history.rs` - the localized component history with local dates and relative times
- `home.rs` - the landing page and the component index
- `i18n/` - Ukrainian titles and notes of the live examples
- `i18n.rs` - site translations and the language context shared with examples
- `kit.rs` - shared pieces of the pages: the simulated backend and example blocks
- `main.rs` - the site root
- `nav.rs` - the sidebar order and page neighbours
- `pages/` - the live examples of every component
- `routing.rs` - hash routes and document anchor scrolling
- `shell.rs` - the shared navigation and top bar
- `showcase.rs` - a device panel built from real components, dark and light side by side
