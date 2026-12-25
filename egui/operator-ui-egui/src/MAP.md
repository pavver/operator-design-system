# operator-ui-egui

The egui component library: every value comes from the tokens, every component follows its specification.
Owns the shared primitives and the components; owns no design value of its own.

- `components/` - one module per component, each behind its own cargo feature
- `core/` - the shared primitives every component is built from
- `lib.rs` - the crate root and its re-exports
