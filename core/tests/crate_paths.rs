#![cfg(crate_paths)]

use std::{fs, path::Path};

use proc_macro2::{Ident, Spacing, TokenStream, TokenTree};

fn path_separator(tokens: &[TokenTree]) -> bool {
    matches!(tokens, [TokenTree::Punct(a), TokenTree::Punct(b), ..]
        if a.as_char() == ':' && a.spacing() == Spacing::Joint && b.as_char() == ':')
}

// Inspect tokens so comments, documentation, and diagnostic strings are ignored.
// Visit each ident once, even if it has a path separator on both sides.
fn hardcoded_paths(tokens: TokenStream) -> Vec<Ident> {
    let tokens: Vec<_> = tokens.into_iter().collect();
    let mut paths = Vec::new();
    for (i, token) in tokens.iter().enumerate() {
        match token {
            TokenTree::Group(group) => paths.extend(hardcoded_paths(group.stream())),
            TokenTree::Ident(ident)
                if ident == "darling"
                    && (path_separator(&tokens[i.saturating_sub(2)..i])
                        || path_separator(&tokens[i + 1..])) =>
            {
                paths.push(ident.clone());
            }
            _ => {}
        }
    }
    paths
}

fn check_source(path: &Path, source: &str, errors: &mut Vec<String>) {
    let tokens = match source.parse::<TokenStream>() {
        Ok(tokens) => tokens,
        Err(err) => {
            let start = err.span().start();
            errors.push(format!(
                "{}:{}:{}: {err}",
                path.display(),
                start.line,
                start.column + 1
            ));
            return;
        }
    };
    for ident in hardcoded_paths(tokens) {
        let start = ident.span().start();
        errors.push(format!(
            "{}:{}:{}: use _darling instead of a hard-coded darling path",
            path.display(),
            start.line,
            start.column + 1
        ));
    }
}

fn check_sources(path: &Path, errors: &mut Vec<String>) {
    if !path.is_file() {
        let entries = match fs::read_dir(path) {
            Ok(entries) => entries,
            Err(err) => {
                errors.push(format!("{}: {err}", path.display()));
                return;
            }
        };
        for entry in entries {
            match entry {
                Ok(entry) => check_sources(&entry.path(), errors),
                Err(err) => errors.push(format!("{}: {err}", path.display())),
            }
        }
    } else if path.extension() == Some(std::ffi::OsStr::new("rs"))
        && !path.ends_with("codegen/wrap_in_const.rs")
    {
        match fs::read_to_string(path) {
            Ok(source) => check_source(path, &source, errors),
            Err(err) => errors.push(format!("{}: {err}", path.display())),
        }
    }
}

#[test]
fn generated_paths_use_crate_alias() {
    let mut errors = Vec::new();
    check_sources(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        &mut errors,
    );
    assert!(errors.is_empty(), "{}", errors.join("\n"));
}

#[test]
fn reports_each_path_at_its_identifier() {
    let mut errors = Vec::new();
    check_source(
        Path::new("first.rs"),
        "quote! { ::darling::Error }\n  darling::Result<Self>",
        &mut errors,
    );
    check_source(Path::new("broken.rs"), "(", &mut errors);
    check_source(Path::new("last.rs"), "use ::darling;", &mut errors);
    assert_eq!(errors.len(), 4);
    assert!(errors[0].starts_with("first.rs:1:12:"));
    assert!(errors[1].starts_with("first.rs:2:3:"));
    assert!(errors[2].starts_with("broken.rs:1:1:"));
    assert!(errors[3].starts_with("last.rs:1:7:"));
}

#[test]
fn ignores_aliases_comments_and_literals() {
    let source = r#"
        // darling::Error
        _darling::Error::custom("darling::Error")
    "#;
    assert!(hardcoded_paths(source.parse().unwrap()).is_empty());
}
