use std::path::{Path, PathBuf};

use proc_macro2::TokenStream;
use quote::quote;
use syn::LitStr;

pub(crate) fn expand(literal: LitStr) -> syn::Result<TokenStream> {
    let error = |message: String| syn::Error::new(literal.span(), message);

    let manifest =
        std::env::var("CARGO_MANIFEST_DIR").map_err(|_| error("`CARGO_MANIFEST_DIR` isn't set".to_owned()))?;
    let directory = Path::new(&manifest).join(literal.value());
    if !directory.is_dir() {
        return Err(error(format!(
            "there's no directory `{}` to embed",
            directory.display()
        )));
    }

    let mut files = Vec::new();
    collect(&directory, "", &mut files)
        .map_err(|io| error(format!("`{}` can't be read: {io}", directory.display())))?;
    files.sort();

    let root = utf8(&directory).map_err(error)?;
    let entries = files
        .iter()
        .map(|(name, path)| utf8(path).map(|path| quote! { (#name, ::core::include_bytes!(#path) as &[u8]) }))
        .collect::<Result<Vec<_>, _>>()
        .map_err(error)?;

    Ok(quote! {
        {
            #[cfg(debug_assertions)]
            let files = ::laravel_i18n::LangFiles::__directory(#root);
            #[cfg(not(debug_assertions))]
            let files = ::laravel_i18n::LangFiles::__embedded(#root, &[#(#entries),*]);
            files
        }
    })
}

fn collect(directory: &Path, prefix: &str, files: &mut Vec<(String, PathBuf)>) -> std::io::Result<()> {
    for entry in std::fs::read_dir(directory)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') {
            continue;
        }

        let relative = if prefix.is_empty() {
            name
        } else {
            format!("{prefix}/{name}")
        };
        let path = entry.path();
        if path.is_dir() {
            collect(&path, &relative, files)?;
        } else if relative.ends_with(".json") {
            files.push((relative, path));
        }
    }
    Ok(())
}

fn utf8(path: &Path) -> Result<String, String> {
    path.to_str()
        .map(str::to_owned)
        .ok_or_else(|| format!("`{}` isn't valid UTF-8", path.display()))
}
