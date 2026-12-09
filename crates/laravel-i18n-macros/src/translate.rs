use std::collections::BTreeSet;

use proc_macro2::TokenStream;
use quote::{quote, quote_spanned};
use syn::ext::IdentExt;
use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::{Expr, Ident, Lit, LitStr, Token};

use crate::reference::{self, Reference};

struct Invocation {
    key: Expr,
    arguments: Vec<Argument>,
}

struct Argument {
    name: Ident,
    value: Expr,
}

impl Parse for Invocation {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let key = input.parse()?;
        let mut arguments = Vec::new();
        if input.parse::<Option<Token![,]>>()?.is_some() {
            arguments = Punctuated::<Argument, Token![,]>::parse_terminated(input)?
                .into_iter()
                .collect();
        }
        Ok(Self { key, arguments })
    }
}

impl Parse for Argument {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let name = Ident::parse_any(input)?.unraw();
        input.parse::<Token![=]>()?;
        Ok(Self {
            name,
            value: input.parse()?,
        })
    }
}

pub(crate) fn expand(input: TokenStream) -> syn::Result<TokenStream> {
    let invocation: Invocation = syn::parse2(input)?;
    reject_duplicates(&invocation.arguments)?;

    let parameters = invocation.arguments.iter().map(|Argument { name, value }| {
        let name = name.to_string();
        quote! { (#name, &(#value) as &dyn ::core::fmt::Display) }
    });
    let parameters = quote! { &[#(#parameters),*] };

    match literal(&invocation.key) {
        Some(key) => {
            let translate = quote! { ::laravel_i18n::__private::translate(#key, #parameters) };
            Ok(match verify(&key, &invocation.arguments)? {
                Some(problem) => undefined(&key, &problem, &translate),
                None => translate,
            })
        }
        None => {
            let key = &invocation.key;
            Ok(quote! { ::laravel_i18n::trans_with(&*#key, #parameters) })
        }
    }
}

fn literal(key: &Expr) -> Option<LitStr> {
    match key {
        Expr::Lit(expression) => match &expression.lit {
            Lit::Str(literal) => Some(literal.clone()),
            _ => None,
        },
        _ => None,
    }
}

fn reject_duplicates(arguments: &[Argument]) -> syn::Result<()> {
    let mut seen = BTreeSet::new();
    for argument in arguments {
        if !seen.insert(argument.name.to_string()) {
            return Err(syn::Error::new(
                argument.name.span(),
                format!("`{}` is passed more than once", argument.name),
            ));
        }
    }
    Ok(())
}

fn undefined(key: &LitStr, problem: &str, translate: &TokenStream) -> TokenStream {
    let warning = format!("{problem}: run `laravel lang:sync` to add it");
    quote_spanned! { key.span() =>
        {
            #[cfg(not(debug_assertions))]
            ::core::compile_error!(#problem);
            #[cfg(debug_assertions)]
            {
                #[deprecated(note = #warning)]
                struct UndefinedTranslation;
                let _ = UndefinedTranslation;
            }
            #translate
        }
    }
}

fn verify(literal: &LitStr, arguments: &[Argument]) -> syn::Result<Option<String>> {
    let key = literal.value();
    if key.contains("::") {
        return Ok(None);
    }

    let reference = reference::load().map_err(|message| syn::Error::new(literal.span(), message))?;
    let Some(entry) = reference.get(&key) else {
        return Ok(Some(unknown(&reference, &key)));
    };

    let mut expected = entry.placeholders.clone();
    if entry.plural {
        expected.insert("count".to_owned());
    }

    if let Some(argument) = arguments
        .iter()
        .find(|argument| !expected.contains(&argument.name.to_string()))
    {
        let accepted = if expected.is_empty() {
            "it takes no parameters".to_owned()
        } else {
            format!("it takes {}", list(&expected))
        };
        return Err(syn::Error::new(
            argument.name.span(),
            format!("`{key}` has no parameter `{}`: {accepted}", argument.name),
        ));
    }

    let given: BTreeSet<String> = arguments.iter().map(|argument| argument.name.to_string()).collect();
    let missing: BTreeSet<String> = expected.difference(&given).cloned().collect();
    if !missing.is_empty() {
        let reason = if entry.plural && missing.contains("count") {
            " (it has plural forms, so it needs `count`)"
        } else {
            ""
        };
        return Err(syn::Error::new(
            literal.span(),
            format!("`{key}` is missing {}{reason}", list(&missing)),
        ));
    }

    Ok(None)
}

fn unknown(reference: &Reference, key: &str) -> String {
    let group = key.split('.').next().unwrap_or(key);
    let location = reference.directory.join(&reference.locale);
    if reference.has_group(group) {
        format!(
            "`{key}` isn't defined in `{}`",
            location.join(format!("{group}.json")).display()
        )
    } else {
        format!(
            "`{key}` isn't defined: there's no group `{group}` in `{}`",
            location.display()
        )
    }
}

fn list(names: &BTreeSet<String>) -> String {
    names
        .iter()
        .map(|name| format!("`{name}`"))
        .collect::<Vec<_>>()
        .join(", ")
}
