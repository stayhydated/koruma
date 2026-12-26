    #[test]
    fn sync_args_into_sync_options() {
        let options: SyncArgs = SyncArgs {
            check: true,
            verbose: true,
        };
        assert!(options.check);
        assert!(options.verbose);
    }

    #[test]
    fn sync_display_ftl_check_mode_reports_pending_changes() {
        let (_tmp, validators_root, ftl_root, _validator_file) = create_sync_fixture();

        let err = run_with_roots(
            &validators_root,
            &ftl_root,
            SyncArgs {
                check: true,
                verbose: false,
            },
        )
        .expect_err("expected pending changes in check mode");

        assert!(err.to_string().contains("would be updated"));
    }

    #[test]
    fn sync_display_ftl_applies_changes_and_then_reports_clean() {
        let (_tmp, validators_root, ftl_root, validator_file) = create_sync_fixture();

        run_with_roots(
            &validators_root,
            &ftl_root,
            SyncArgs {
                check: false,
                verbose: true,
            },
        )
        .expect("sync should apply changes");

        let updated = fs::read_to_string(&validator_file).expect("failed to read updated file");
        assert!(compact_ws(&updated).contains("write!(f,\"Value{}and{}.\",self.min,self.actual)"));

        run_with_roots(
            &validators_root,
            &ftl_root,
            SyncArgs {
                check: true,
                verbose: false,
            },
        )
        .expect("check mode should pass after sync");
    }


    #[test]
    fn workspace_display_messages_match_english_templates() {
        run(SyncArgs {
            check: true,
            verbose: false,
        })
        .expect("run cargo xtask sync-display-ftl to update validator messages");
    }

    #[test]
    fn sync_display_ftl_warns_for_missing_display_and_missing_message() {
        let tmp = tempfile::tempdir().expect("failed to create temp directory");
        let validators_root = tmp.path().join("validators");
        let ftl_root = tmp.path().join("ftl");
        let validator_file = validators_root.join("sample.rs");
        let ftl_file = ftl_root.join("sample.ftl");
        write_file(
            &validator_file,
            r#"
#[fluent(namespace = "sample")]
pub struct MissingDisplayValidation {
    #[koruma(value)]
    pub actual: String,
}

#[fluent(namespace = "sample")]
pub struct MissingMessageValidation {
    #[koruma(value)]
    pub actual: String,
}

impl std::fmt::Display for MissingMessageValidation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Bad {}", self.actual)
    }
}
"#,
        );
        write_file(&ftl_file, "another_validation = Value { $actual }.");

        run_with_roots(
            &validators_root,
            &ftl_root,
            SyncArgs {
                check: false,
                verbose: false,
            },
        )
        .expect("sync should tolerate missing display/message with warnings");
    }

    #[test]
    fn sync_display_ftl_surfaces_template_conversion_context() {
        let tmp = tempfile::tempdir().expect("failed to create temp directory");
        let validators_root = tmp.path().join("validators");
        let ftl_root = tmp.path().join("ftl");
        let validator_file = validators_root.join("sample.rs");
        let ftl_file = ftl_root.join("sample.ftl");
        write_file(&validator_file, fixture_validator_source());
        let first_file = validators_root.join("first.rs");
        let first_source = fixture_validator_source().replace("ExampleValidation", "FirstValidation");
        write_file(&first_file, &first_source);
        write_file(
            &ftl_file,
            "first_validation = Updated.\nexample_validation = Unknown { $missing }.",
        );

        let err = run_with_roots(
            &validators_root,
            &ftl_root,
            SyncArgs {
                check: false,
                verbose: false,
            },
        )
        .expect_err("placeholder resolution should fail");
        assert_eq!(fs::read_to_string(first_file).unwrap(), first_source);
        assert!(
            err.to_string()
                .contains("Failed to convert FTL template for ExampleValidation")
        );
    }

    #[test]
    fn sync_preserves_surrounding_source_with_unicode() {
        let (_tmp, validators_root, ftl_root, validator_file) = create_sync_fixture();
        let source = format!("\u{feff}{}", fixture_validator_source())
            .replace(r#""Wrong {}", self.min"#, r#""Café""#);
        write_file(&validator_file, &source);
        write_file(&ftl_root.join("sample.ftl"), "example_validation = Déjà vu.");
        let sync = |check| run_with_roots(&validators_root, &ftl_root, SyncArgs { check, verbose: false });

        sync(false).expect("sync should handle Unicode in the old message");
        assert_eq!(
            fs::read_to_string(&validator_file).unwrap(),
            source.replace("Café", "Déjà vu.")
        );
        sync(true).expect("the new Unicode message should already be in sync");
    }

    #[test]
    fn sync_keeps_the_original_formatter_name() {
        let (_tmp, validators_root, ftl_root, validator_file) = create_sync_fixture();
        let source = fixture_validator_source()
            .replace("f: &mut", "out: &mut")
            .replace("write!(f,", "write!(out,");
        write_file(&validator_file, &source);

        run_with_roots(&validators_root, &ftl_root, SyncArgs { check: false, verbose: false })
            .expect("sync should preserve the formatter");
        let updated = fs::read_to_string(validator_file).unwrap();
        assert!(compact_ws(&updated).contains("write!(out,\"Value{}and{}.\",self.min,self.actual)"));
    }

    #[test]
    fn duplicate_english_messages_are_reported_before_sync() {
        let (_tmp, validators, ftl, file) = create_sync_fixture();
        write_file(
            &ftl.join("sample.ftl"),
            "example_validation = First.\nexample_validation = Second.",
        );
        for check in [true, false] {
            let err = run_with_roots(&validators, &ftl, SyncArgs { check, verbose: false })
                .expect_err("duplicate messages should be rejected");
            let message = err.to_string();
            assert!(message.contains("example_validation") && message.contains("sample.ftl"), "{message}");
        }
        assert_eq!(fs::read_to_string(file).unwrap(), fixture_validator_source());
    }

    #[test]
    fn sync_does_not_change_earlier_files_when_a_later_file_is_read_only() {
        let (_tmp, validators, ftl, last) = create_sync_fixture();
        let first = validators.join("first.rs");
        let source = fixture_validator_source().replace("ExampleValidation", "FirstValidation");
        write_file(&first, &source);
        write_file(
            &ftl.join("sample.ftl"),
            "first_validation = First.\nexample_validation = Second.",
        );
        let original = fs::metadata(&last).unwrap().permissions();
        let mut readonly = original.clone();
        readonly.set_readonly(true);
        fs::set_permissions(&last, readonly).unwrap();

        let result = run_with_roots(&validators, &ftl, SyncArgs { check: false, verbose: false });
        fs::set_permissions(&last, original).unwrap();
        assert!(result.unwrap_err().to_string().contains("sample.rs"));
        assert_eq!(fs::read_to_string(first).unwrap(), source);
        assert_eq!(fs::read_to_string(last).unwrap(), fixture_validator_source());
        assert_eq!(fs::read_dir(validators).unwrap().count(), 2);
    }

    #[cfg(unix)]
    #[test]
    fn sync_preserves_symlinks_and_target_permissions() {
        use std::os::unix::fs::{PermissionsExt as _, symlink};

        let (tmp, validators, ftl, file) = create_sync_fixture();
        let target = tmp.path().join("original.rs");
        fs::rename(&file, &target).unwrap();
        fs::set_permissions(&target, fs::Permissions::from_mode(0o640)).unwrap();
        symlink(&target, &file).unwrap();

        run_with_roots(&validators, &ftl, SyncArgs { check: false, verbose: false }).unwrap();
        assert_eq!(fs::read_link(file).unwrap(), target);
        assert_eq!(fs::metadata(&target).unwrap().permissions().mode() & 0o777, 0o640);
        assert!(fs::read_to_string(target).unwrap().contains("Value {} and {}."));
    }

    #[test]
    fn sync_rejects_a_selector_that_display_would_reduce_to_its_argument() {
        let (_tmp, validators, ftl, file) = create_sync_fixture();
        let catalog = r#"
example_validation = Wrong { $min ->
    [one] item
   *[other] items
}
"#;
        // Check mode would see a matching write! and update mode would overwrite it.
        for (check, prefix) in [(true, "Wrong"), (false, "Changed")] {
            write_file(&ftl.join("sample.ftl"), &catalog.replace("Wrong", prefix));
            let error = run_with_roots(&validators, &ftl, SyncArgs { check, verbose: false })
                .expect_err("the existing Wrong {} format string loses both selector arms");
            let message = format!("{error:#}");
            assert!(
                message.contains("example_validation") && message.contains("selector"),
                "{message}"
            );
            assert_eq!(fs::read_to_string(&file).unwrap(), fixture_validator_source());
        }
    }

    #[test]
    fn sync_detects_drift_in_each_english_ip_label() {
        let tmp = tempfile::tempdir().unwrap();
        let validators = tmp.path().join("validators");
        let ftl = tmp.path().join("ftl");
        let collection = Path::new(env!("CARGO_MANIFEST_DIR")).join("../crates/koruma-collection");
        let source = fs::read_to_string(collection.join("src/validators/format/ip.rs")).unwrap();
        let catalog = fs::read_to_string(
            collection.join("i18n/en/koruma-collection/format.ftl"),
        ).unwrap();
        let file = validators.join("ip.rs");
        write_file(&file, &source);
        write_file(&ftl.join("format.ftl"), &catalog);
        let sync = |check| run_with_roots(&validators, &ftl, SyncArgs { check, verbose: false });
        sync(true).expect("the unmodified selector should match IpKind");

        let repeated = catalog.replace(
            "} address.",
            "} address { $kind ->\n       *[other] changed\n    }.",
        );
        let changed_labels = ["[v4]", "[v6]", "*[other]"]
            .map(|arm| catalog.replace(arm, &format!("{arm} changed")));
        for changed in changed_labels.into_iter().chain([repeated]) {
            write_file(&ftl.join("format.ftl"), &changed);
            for check in [true, false] {
                let error = sync(check).expect_err("a label cannot be fixed by rewriting write!");
                let message = format!("{error:#}");
                assert!(message.contains("ip_validation") && message.contains("IpKind"), "{message}");
            }
            assert_eq!(fs::read_to_string(&file).unwrap(), source);
        }
    }
