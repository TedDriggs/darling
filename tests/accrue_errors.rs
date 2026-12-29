#![allow(dead_code)]
//! These tests verify that multiple errors will be collected up from throughout
//! the parsing process and returned correctly to the caller.

use darling::{ast, FromDeriveInput, FromField, FromMeta, FromVariant};
use syn::parse_quote;

#[derive(Debug, FromDeriveInput)]
#[darling(attributes(accrue))]
struct Lorem {
    ipsum: String,
    dolor: Dolor,
    data: ast::Data<(), LoremField>,
}

#[derive(Debug, FromMeta)]
struct Dolor {
    sit: bool,
}

#[derive(Debug, FromField)]
#[darling(attributes(accrue))]
struct LoremField {
    ident: Option<syn::Ident>,
    aliased_as: syn::Ident,
}

#[test]
fn bad_type_and_missing_fields() {
    let input = parse_quote! {
        #[accrue(ipsum = true, dolor(amet = "Hi"))]
        pub struct NonConforming {
            foo: ()
        }
    };

    let s_result: darling::Error = Lorem::from_derive_input(&input).unwrap_err();
    let err = s_result.flatten();
    println!("{}", err);
    //   3  errors from the struct-level `accrue` attribute
    // + 1  for the field `foo` missing `aliased_as`
    // = 4  total errors
    assert_eq!(4, err.len());
}

#[test]
fn body_only_issues() {
    let input = parse_quote! {
        #[accrue(ipsum = "Hello", dolor(sit))]
        pub struct NonConforming {
            foo: (),
            bar: bool,
        }
    };

    let s_err = Lorem::from_derive_input(&input).unwrap_err();
    println!("{:?}", s_err);
    assert_eq!(2, s_err.len());
}

#[derive(Debug, FromMeta)]
enum Week {
    Monday,
    Tuesday { morning: bool, afternoon: String },
    Wednesday(Dolor),
}

#[derive(Debug, FromDeriveInput)]
#[darling(attributes(accrue))]
struct Month {
    schedule: Week,
}

#[test]
fn error_in_enum_fields() {
    let input = parse_quote! {
        #[accrue(schedule(tuesday(morning = "yes")))]
        pub struct NonConforming {
            foo: (),
            bar: bool,
        }
    };

    let s_err = Month::from_derive_input(&input).unwrap_err();
    assert_eq!(2, s_err.len());
    let err = s_err.flatten();
    // TODO add tests to check location path is correct
    println!("{}", err);
}

#[test]
fn error_in_newtype_variant() {
    let input = parse_quote! {
        #[accrue(schedule(wednesday(sit = "yes")))]
        pub struct NonConforming {
            foo: (),
            bar: bool,
        }
    };

    let s_err = Month::from_derive_input(&input).unwrap_err();
    assert_eq!(1, s_err.len());
    println!("{}", s_err);
    println!("{}", s_err.flatten());
}

#[test]
fn handle_converts_syn_errors() {
    let mut errors = darling::Error::accumulator();
    let ident = errors.handle::<syn::Ident>(syn::parse_str("demo")).unwrap();
    assert_eq!(ident, "demo");

    let invalid = syn::parse_str::<syn::Ident>("123");
    let message = invalid.as_ref().unwrap_err().to_string();
    assert!(errors.handle(invalid).is_none());
    assert!(errors
        .handle(Err::<(), _>(darling::Error::custom("second")))
        .is_none());

    let collected = errors.into_inner();
    assert_eq!(collected.len(), 2);
    assert_eq!(collected[0].to_string(), message);
    assert!(collected[0].has_span());
    assert_eq!(collected[1].to_string(), "second");
}

// Like a bare Ok, this converter relies on the caller to infer the error type.
fn discard<T, E>(_: T) -> Result<(), E> {
    Ok(())
}

#[test]
fn infer_forwarded_field_errors() {
    #[derive(FromDeriveInput)]
    #[darling(supports(any), forward_attrs)]
    struct Input {
        #[darling(with = discard)]
        attrs: (),
        #[darling(with = discard)]
        generics: (),
        #[darling(with = discard)]
        data: (),
    }

    #[derive(FromVariant)]
    struct Variant {
        #[darling(with = discard)]
        fields: (),
    }

    Input::from_derive_input(&parse_quote!(
        struct Demo;
    ))
    .unwrap();
    Variant::from_variant(&parse_quote!(Demo)).unwrap();
}
