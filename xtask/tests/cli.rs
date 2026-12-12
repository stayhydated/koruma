use std::{fs, process::Command};

const XTASK: &str = env!("CARGO_BIN_EXE_xtask");

#[test]
fn default_build_does_not_compile_the_crates_it_maintains() {
    // The integration binary alone would still work if a build dependency crept back in.
    let tree = Command::new(env!("CARGO"))
        .args([
            "tree",
            "--color",
            "never",
            "--locked",
            "-p",
            "xtask",
            "--edges",
            "normal,build",
            "--prefix",
            "none",
        ])
        .output()
        .unwrap();
    assert!(tree.status.success(), "{tree:?}");
    let packages = String::from_utf8(tree.stdout).unwrap();
    for package in ["koruma-collection", "web", "stayhydated-xtask", "es-fluent"] {
        assert!(
            !packages
                .lines()
                .any(|line| line.split_whitespace().next() == Some(package)),
            "{package} should not be required for sync"
        );
    }
}

#[test]
fn sync_repairs_a_stale_field_in_the_callers_workspace() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("other workspace");
    let collection = root.join("crates/koruma-collection");
    let validators = collection.join("src/validators");
    let catalog = collection.join("i18n/en/koruma-collection");
    fs::create_dir_all(&validators).unwrap();
    fs::create_dir_all(&catalog).unwrap();
    fs::write(root.join("Cargo.toml"), "[workspace]\nresolver = \"3\"\n").unwrap();
    fs::write(
        catalog.join("sample.ftl"),
        "sample_validation = Wrong value.",
    )
    .unwrap();
    let file = validators.join("sample.rs");
    let broken = r#"
#[cfg_attr(feature = "fluent", fluent(namespace = "sample"))]
struct SampleValidation {}

impl std::fmt::Display for SampleValidation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Old {}", self.removed)
    }
}
"#;
    fs::write(&file, broken).unwrap();

    let sync = |args: &[&str]| {
        Command::new(XTASK)
            .current_dir(&validators)
            .arg("sync-display-ftl")
            .args(args)
            .output()
            .unwrap()
    };
    let check = sync(&["--check", "--verbose"]);
    assert_eq!(check.status.code(), Some(1), "{check:?}");
    assert!(String::from_utf8_lossy(&check.stdout).contains("would update SampleValidation"));
    assert_eq!(fs::read_to_string(&file).unwrap(), broken);

    let update = sync(&["--verbose"]);
    assert!(update.status.success(), "{update:?}");
    assert!(String::from_utf8_lossy(&update.stdout).contains("updated SampleValidation"));
    assert_eq!(
        fs::read_to_string(&file).unwrap(),
        broken.replace(r#""Old {}", self.removed"#, r#""Wrong value.""#)
    );
    assert!(sync(&["--check"]).status.success());
    assert_eq!(sync(&["--invalid"]).status.code(), Some(2));
}

#[cfg(all(unix, not(feature = "docs")))]
#[test]
fn site_commands_forward_arguments_and_exit_status_to_locked_cargo() {
    use std::os::unix::fs::PermissionsExt as _;

    let tmp = tempfile::tempdir().unwrap();
    let cargo = tmp.path().join("test cargo");
    let manifest = tmp.path().join("override path/Cargo.toml");
    fs::write(&cargo, "#!/bin/sh\nprintf '%s\\n' \"$@\" > args\nexit 37\n").unwrap();
    fs::set_permissions(&cargo, fs::Permissions::from_mode(0o755)).unwrap();

    for (action, target, feature) in [
        ("build", "book", "docs"),
        ("build", "llms-txt", "docs"),
        ("build", "web", "web"),
        ("preview", "web", "docs"),
    ] {
        let invoke = |args: &[&str]| {
            Command::new(XTASK)
                .env("CARGO", &cargo)
                .env("CARGO_MANIFEST_PATH", &manifest)
                .current_dir(tmp.path())
                .args(args)
                .output()
                .unwrap()
        };
        assert!(invoke(&[action, target, "--help"]).status.success());
        assert_eq!(invoke(&[action, target]).status.code(), Some(37));
        let args = fs::read_to_string(tmp.path().join("args")).unwrap();
        assert_eq!(
            args.lines().collect::<Vec<_>>(),
            [
                "run",
                "--locked",
                "-p",
                "xtask",
                "--manifest-path",
                manifest.to_str().unwrap(),
                "--features",
                feature,
                "--",
                action,
                target
            ]
        );
    }
}
