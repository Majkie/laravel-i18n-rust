use std::path::{Path, PathBuf};

use laravel::console::{Console, command};

const SKILL: &str = "localizing-laravel-rust-apps";
const SUMMARY: &str =
    "Translation files, `t!` and `useT`, locales, translated validation and emails, and `lang:check`.";

const FILES: &[(&str, &str)] = &[
    (
        "SKILL.md",
        include_str!("../../skills/localizing-laravel-rust-apps/SKILL.md"),
    ),
    (
        "scripts/docs-path.mjs",
        include_str!("../../skills/localizing-laravel-rust-apps/scripts/docs-path.mjs"),
    ),
];

#[command("lang:skills", about = "Install or update the localization agent skill")]
pub async fn skills(
    #[arg(
        long,
        default_value = ".agents/skills",
        help = "The skills directory, relative to the application"
    )]
    path: PathBuf,
    console: &mut Console,
) -> laravel::Result<()> {
    let base = laravel::config().app.base_path.clone();
    let mut changed = false;

    for (file, contents) in FILES {
        let relative = path.join(SKILL).join(file);
        let target = base.join(&relative);
        if std::fs::read_to_string(&target).ok().as_deref() == Some(*contents) {
            continue;
        }

        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(&target, contents)?;
        console.step(format!("Wrote {}", relative.display()));
        changed = true;
    }

    let agents = base.join("AGENTS.md");
    if let Some(listed) = std::fs::read_to_string(&agents)
        .ok()
        .and_then(|current| listed(&current, &path))
    {
        std::fs::write(&agents, listed)?;
        console.step("Listed the skill in AGENTS.md");
        changed = true;
    }

    if changed {
        console.success(format!("Installed the `{SKILL}` skill."));
    } else {
        console.success(format!("The `{SKILL}` skill is up to date."));
    }

    Ok(())
}

fn listed(agents: &str, path: &Path) -> Option<String> {
    if agents.contains(&format!("`{SKILL}`")) {
        return None;
    }

    let entry = format!("- `{SKILL}` — {SUMMARY}");
    let mut lines: Vec<&str> = agents.lines().collect();

    match skills_section_end(&lines) {
        Some(end) => lines.insert(end, &entry),
        None => {
            let introduction = format!(
                "Load the relevant skill under `{}/` when working on these areas:",
                path.display()
            );
            if lines.last().is_some_and(|line| !line.trim().is_empty()) {
                lines.push("");
            }
            let section = ["## Skills", "", &introduction, "", &entry];
            return Some(format!("{}\n{}\n", lines.join("\n"), section.join("\n")));
        }
    }

    Some(format!("{}\n", lines.join("\n")))
}

fn skills_section_end(lines: &[&str]) -> Option<usize> {
    let heading = lines.iter().position(|line| line.trim() == "## Skills")?;
    let next_heading = lines[heading + 1..]
        .iter()
        .position(|line| line.starts_with('#'))
        .map_or(lines.len(), |offset| heading + 1 + offset);

    (heading..next_heading)
        .rev()
        .find(|&index| !lines[index].trim().is_empty())
        .map(|last| last + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_skill_is_added_at_the_end_of_the_skills_section() {
        let agents = "# App\n\n## Skills\n\nLoad these:\n\n- `writing` — Writing.\n\n## Other\n\nText.\n";

        let listed = listed(agents, Path::new(".agents/skills")).unwrap();

        assert_eq!(
            listed,
            format!(
                "# App\n\n## Skills\n\nLoad these:\n\n- `writing` — Writing.\n- `{SKILL}` — {SUMMARY}\n\n## Other\n\nText.\n"
            )
        );
        assert_eq!(super::listed(&listed, Path::new(".agents/skills")), None);
    }

    #[test]
    fn a_skills_section_is_created_when_there_is_none() {
        let listed = listed("# App\n\nText.\n", Path::new(".agents/skills")).unwrap();

        assert!(listed.ends_with(&format!(
            "Text.\n\n## Skills\n\nLoad the relevant skill under `.agents/skills/` when working on these areas:\n\n- `{SKILL}` — {SUMMARY}\n"
        )));
    }
}
