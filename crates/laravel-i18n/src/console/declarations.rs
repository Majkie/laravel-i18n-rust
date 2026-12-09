use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::PathBuf;

use laravel::console::{Console, command};

use super::tree::Tree;
use crate::message::Message;

#[command(
    "lang:types",
    about = "Generate the TypeScript declarations of the translation keys without running Vite"
)]
pub async fn types(
    #[arg(
        long,
        default_value = "resources/js/types/i18n.d.ts",
        help = "Where to write the declarations, relative to the application"
    )]
    output: PathBuf,
    console: &mut Console,
) -> laravel::Result<()> {
    let tree = Tree::load()?;
    let path = laravel::config().app.base_path.join(output);
    let contents = declarations(&tree);

    if std::fs::read_to_string(&path).ok().as_deref() == Some(contents.as_str()) {
        console.info(format!("{} is up to date.", tree.relative(&path).display()));
        return Ok(());
    }

    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&path, contents)?;
    console.success(format!("Wrote {}", tree.relative(&path).display()));

    Ok(())
}

pub(crate) fn declarations(tree: &Tree) -> String {
    let entries: BTreeMap<String, String> = tree
        .reference()
        .flat_map(|(group, strings)| {
            strings
                .iter()
                .map(move |(key, source)| (format!("{group}.{key}"), parameters(&Message::parse(source))))
        })
        .collect();

    let mut output =
        String::from("declare module '@laravel-i18n/core' {\n    interface Register {\n        messages: {\n");
    for (key, parameters) in entries {
        let _ = writeln!(output, "            '{}': {parameters};", escape(&key));
    }
    output.push_str("        };\n    }\n}\n\nexport {};\n");
    output
}

fn parameters(message: &Message) -> String {
    let plural = message.is_plural();
    let mut names = message.placeholders();
    if plural {
        names.insert("count");
    }
    if names.is_empty() {
        return "Record<never, never>".to_owned();
    }

    let types: Vec<String> = names
        .into_iter()
        .map(|name| {
            let kind = if plural && name == "count" {
                "number"
            } else {
                "string | number"
            };
            format!("{name}: {kind}")
        })
        .collect();
    format!("{{ {} }}", types.join("; "))
}

fn escape(key: &str) -> String {
    key.replace('\\', "\\\\").replace('\'', "\\'")
}
