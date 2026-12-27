use std::{fs, path::Path};

use proc_macro2::{TokenStream, TokenTree};

// Inspect tokens so comments, documentation, and diagnostic strings are ignored.
// Recurse into groups because the generated code lives inside quote! invocations.
fn has_hardcoded_path(tokens: TokenStream) -> bool {
    let tokens: Vec<_> = tokens.into_iter().collect();
    let darling = |t: &TokenTree| matches!(t, TokenTree::Ident(i) if i == "darling");
    let colon = |t: &TokenTree| matches!(t, TokenTree::Punct(p) if p.as_char() == ':');

    tokens.windows(3).any(|w| {
        colon(&w[1]) && ((darling(&w[0]) && colon(&w[2])) || (colon(&w[0]) && darling(&w[2])))
    }) || tokens
        .iter()
        .any(|t| matches!(t, TokenTree::Group(g) if has_hardcoded_path(g.stream())))
}

fn check_sources(dir: &Path) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            check_sources(&path);
        } else if path.extension() == Some(std::ffi::OsStr::new("rs"))
            && !path.ends_with("codegen/wrap_in_const.rs")
        {
            let source = fs::read_to_string(&path).unwrap();
            assert!(
                !has_hardcoded_path(source.parse().unwrap()),
                "{}: use _darling instead of a hard-coded darling path",
                path.display()
            );
        }
    }
}

#[test]
fn generated_paths_use_crate_alias() {
    check_sources(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"));
}

#[test]
fn detects_paths_inside_quotes() {
    assert!(has_hardcoded_path(quote::quote!(
        quote! { ::darling::Error }
    )));
    assert!(has_hardcoded_path(quote::quote!(darling::Result<Self>)));
    assert!(!has_hardcoded_path(quote::quote! {
        _darling::Error::custom("darling::Error")
    }));
}
