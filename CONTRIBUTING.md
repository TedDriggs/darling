# Contributing to darling

## Crate paths in generated code

Use `_darling` for paths into darling in generated implementations. For example,
write `quote! { _darling::Error::custom(#message) }`. A downstream crate may
rename the dependency or provide it through a re-export, so `::darling` may
not exist where the macro expands.

[`wrap_in_const`](core/src/codegen/wrap_in_const.rs) imports the path selected
by `#[darling(crate = ...)]` as `_darling` inside each generated block. This is
where the default path belongs.

Run `cargo test -p darling_core --test crate_paths` to check the source for
hard-coded paths and `cargo test -p darling --test custom_crate` to exercise
renamed imports. Both run in the existing workspace CI suite.
