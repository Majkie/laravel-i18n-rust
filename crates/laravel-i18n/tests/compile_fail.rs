use std::path::{Path, PathBuf};
use std::process::Command;

const UNDEFINED: &[(&str, &str)] = &[
    ("unknown_key", "`shop.welcom` isn't defined in"),
    (
        "unknown_group",
        "`checkout.title` isn't defined: there's no group `checkout`",
    ),
];

const FAILURES: &[(&str, &str)] = &[
    (
        "wrong_parameter",
        "`shop.greeting` has no parameter `nam`: it takes `name`",
    ),
    ("missing_parameter", "`shop.header.title` is missing `owner`"),
    (
        "missing_count",
        "`shop.items` is missing `count` (it has plural forms, so it needs `count`)",
    ),
];

#[test]
fn the_t_macro_checks_keys_and_parameters_at_compile_time() {
    let project = project("laravel-i18n-ui");

    let valid = check(&project, "valid", DEBUG);
    assert!(valid.0, "the valid cases should compile:\n{}", valid.1);
    assert!(
        !valid.1.contains("isn't defined"),
        "the valid cases should not warn:\n{}",
        valid.1
    );

    for (case, expected) in FAILURES {
        let (succeeded, output) = check(&project, case, DEBUG);
        assert!(!succeeded, "`{case}` should not compile");
        assert!(
            output.contains(expected),
            "`{case}` should fail with {expected:?}, got:\n{output}"
        );
    }
}

#[test]
fn an_undefined_key_warns_in_debug_builds_and_fails_release_builds() {
    let project = project("laravel-i18n-ui-undefined");

    for (case, expected) in UNDEFINED {
        let (succeeded, output) = check(&project, case, DEBUG);
        assert!(succeeded, "`{case}` should compile in a debug build:\n{output}");
        assert!(
            output.contains(expected) && output.contains("run `laravel lang:sync` to add it"),
            "`{case}` should warn with {expected:?}, got:\n{output}"
        );

        let (succeeded, output) = check(&project, case, RELEASE);
        assert!(!succeeded, "`{case}` should not compile in a release build");
        assert!(
            output.contains(expected),
            "`{case}` should fail with {expected:?}, got:\n{output}"
        );
    }
}

const DEBUG: &[&str] = &[];
const RELEASE: &[&str] = &["--release"];

fn project(name: &str) -> PathBuf {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/ui");
    let project = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(project.join("lang"));
    std::fs::create_dir_all(project.join("src/bin")).unwrap();
    std::fs::create_dir_all(project.join("lang/en")).unwrap();

    for entry in std::fs::read_dir(source.join("lang/en")).unwrap() {
        let path = entry.unwrap().path();
        std::fs::copy(&path, project.join("lang/en").join(path.file_name().unwrap())).unwrap();
    }
    for entry in std::fs::read_dir(source.join("cases")).unwrap() {
        let path = entry.unwrap().path();
        std::fs::copy(&path, project.join("src/bin").join(path.file_name().unwrap())).unwrap();
    }

    let lock = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Cargo.lock");
    if lock.exists() && !project.join("Cargo.lock").exists() {
        std::fs::copy(lock, project.join("Cargo.lock")).unwrap();
    }

    let manifest = format!(
        "[package]\nname = \"laravel-i18n-ui\"\nversion = \"0.0.0\"\nedition = \"2024\"\npublish = false\n\n\
         [dependencies]\nlaravel-i18n = {{ path = {:?} }}\n\n[workspace]\n",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::write(project.join("Cargo.toml"), manifest).unwrap();

    project
}

fn check(project: &Path, case: &str, profile: &[&str]) -> (bool, String) {
    let output = Command::new(env!("CARGO"))
        .args(["check", "--quiet", "--message-format", "short", "--bin", case])
        .args(profile)
        .current_dir(project)
        .env_remove("APP_FALLBACK_LOCALE")
        .output()
        .unwrap();

    (
        output.status.success(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}
