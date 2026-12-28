# Contributing to darling

## Crate paths in generated code

Use `_darling` for paths into darling in generated implementations. For example,
write `quote! { _darling::Error::custom(#message) }`. A downstream crate may
rename the dependency or provide it through a re-export, so `::darling` may
not exist where the macro expands.

[`wrap_in_const`](core/src/codegen/wrap_in_const.rs) imports the path selected
by `#[darling(crate = ...)]` as `_darling` inside each generated block. This is
where the default path belongs.

Run the source check with Rust 1.88, as in the compile test workflow:

```sh
RUSTFLAGS="--cfg crate_paths" cargo +1.88 test -p darling_core --test crate_paths
```

The dedicated cfg enables `proc-macro2/span-locations` for this check so it can
report line and column numbers without changing ordinary test and Clippy builds.
Run `cargo test -p darling --test custom_crate` to exercise renamed imports.
