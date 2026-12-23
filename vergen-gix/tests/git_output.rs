// Copyright (c) 2022 vergen developers
//
// Licensed under the Apache License, Version 2.0
// <LICENSE-APACHE or https://www.apache.org/licenses/LICENSE-2.0> or the MIT
// license <LICENSE-MIT or https://opensource.org/licenses/MIT>, at your
// option. All files in the project carrying such notice may not be copied,
// modified, or distributed except according to those terms.

//! Check the `VERGEN_GIT_*` instructions as cargo sees them

#![cfg_attr(nightly, deny(clippy::all, clippy::pedantic))]
// restriction lints: handle every error, never panic, and say why a lint is
// allowed (see CLAUDE.md)
#![cfg_attr(
    nightly,
    deny(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::unreachable,
        clippy::todo,
        clippy::unimplemented,
        clippy::indexing_slicing,
        clippy::arithmetic_side_effects,
        clippy::get_unwrap,
        clippy::unwrap_in_result,
        clippy::allow_attributes_without_reason,
    )
)]

mod test_git_gix {
    use std::sync::LazyLock;

    use anyhow::Result;
    use regex::Regex;
    use serial_test::serial;
    use std::env::{self, temp_dir};
    use temp_env::with_var;
    use test_util::TestRepos;
    use vergen::Emitter;
    use vergen_gix::Gix;

    static GIT_BRANCH_RE_STR: LazyLock<&'static str> =
        LazyLock::new(|| r"cargo:rustc-env=VERGEN_GIT_BRANCH=.*");
    static GIT_CAE_RE_STR: LazyLock<&'static str> =
        LazyLock::new(|| r"cargo:rustc-env=VERGEN_GIT_COMMIT_AUTHOR_EMAIL=\S+@\S+");
    static GIT_CAN_RE_STR: LazyLock<&'static str> =
        LazyLock::new(|| r"cargo:rustc-env=VERGEN_GIT_COMMIT_AUTHOR_NAME=.*");
    static GIT_CC_RE_STR: LazyLock<&'static str> =
        LazyLock::new(|| r"cargo:rustc-env=VERGEN_GIT_COMMIT_COUNT=([0-9]+)");
    static GIT_CD_RE_STR: LazyLock<&'static str> = LazyLock::new(
        || r"cargo:rustc-env=VERGEN_GIT_COMMIT_DATE=([0-9]+)-(0[1-9]|1[012])-(0[1-9]|[12][0-9]|3[01])",
    );
    static GIT_CD_IDEM_RE_STR: LazyLock<&'static str> =
        LazyLock::new(|| r"cargo:rustc-env=VERGEN_GIT_COMMIT_DATE=VERGEN_IDEMPOTENT_OUTPUT");
    static GIT_CM_RE_STR: LazyLock<&'static str> =
        LazyLock::new(|| r"cargo:rustc-env=VERGEN_GIT_COMMIT_MESSAGE=[\s\S]+");
    static GIT_CT_RE_STR: LazyLock<&'static str> = LazyLock::new(
        || r"cargo:rustc-env=VERGEN_GIT_COMMIT_TIMESTAMP=([0-9]+)-(0[1-9]|1[012])-(0[1-9]|[12][0-9]|3[01])[Tt]([01][0-9]|2[0-3]):([0-5][0-9]):([0-5][0-9]|60)(\.[0-9]+)?(([Zz])|([\+|\-]([01][0-9]|2[0-3]):[0-5][0-9]))",
    );
    static GIT_CT_IDEM_RE_STR: LazyLock<&'static str> =
        LazyLock::new(|| r"cargo:rustc-env=VERGEN_GIT_COMMIT_TIMESTAMP=VERGEN_IDEMPOTENT_OUTPUT");
    static GIT_DESCRIBE_RE_STR: LazyLock<&'static str> =
        LazyLock::new(|| r"cargo:rustc-env=VERGEN_GIT_DESCRIBE=.*");
    static GIT_SHA_RE_STR: LazyLock<&'static str> =
        LazyLock::new(|| r"cargo:rustc-env=VERGEN_GIT_SHA=[0-9a-f]{40}");
    static GIT_SHORT_SHA_RE_STR: LazyLock<&'static str> =
        LazyLock::new(|| r"cargo:rustc-env=VERGEN_GIT_SHA=[0-9a-f]{7}");
    static GIT_DIRTY_RE_STR: LazyLock<&'static str> =
        LazyLock::new(|| r"cargo:rustc-env=VERGEN_GIT_DIRTY=(true|false)");
    static GIT_BRANCH_UNAVAIL_RE_STR: LazyLock<&'static str> =
        LazyLock::new(|| r"cargo:rustc-env=VERGEN_GIT_BRANCH=VERGEN_UNAVAILABLE");
    static GIT_COMMIT_AUTHOR_EMAIL_UNAVAIL_RE_STR: LazyLock<&'static str> =
        LazyLock::new(|| r"cargo:rustc-env=VERGEN_GIT_COMMIT_AUTHOR_EMAIL=VERGEN_UNAVAILABLE");
    static GIT_COMMIT_AUTHOR_NAME_UNAVAIL_RE_STR: LazyLock<&'static str> =
        LazyLock::new(|| r"cargo:rustc-env=VERGEN_GIT_COMMIT_AUTHOR_NAME=VERGEN_UNAVAILABLE");
    static GIT_COMMIT_COUNT_UNAVAIL_RE_STR: LazyLock<&'static str> =
        LazyLock::new(|| r"cargo:rustc-env=VERGEN_GIT_COMMIT_COUNT=VERGEN_UNAVAILABLE");
    static GIT_COMMIT_DATE_UNAVAIL_RE_STR: LazyLock<&'static str> =
        LazyLock::new(|| r"cargo:rustc-env=VERGEN_GIT_COMMIT_DATE=VERGEN_UNAVAILABLE");
    static GIT_COMMIT_MESSAGE_UNAVAIL_RE_STR: LazyLock<&'static str> =
        LazyLock::new(|| r"cargo:rustc-env=VERGEN_GIT_COMMIT_MESSAGE=VERGEN_UNAVAILABLE");
    static GIT_COMMIT_TIMESTAMP_UNAVAIL_RE_STR: LazyLock<&'static str> =
        LazyLock::new(|| r"cargo:rustc-env=VERGEN_GIT_COMMIT_TIMESTAMP=VERGEN_UNAVAILABLE");
    static GIT_DESCRIBE_UNAVAIL_RE_STR: LazyLock<&'static str> =
        LazyLock::new(|| r"cargo:rustc-env=VERGEN_GIT_DESCRIBE=VERGEN_UNAVAILABLE");
    static GIT_SHA_UNAVAIL_RE_STR: LazyLock<&'static str> =
        LazyLock::new(|| r"cargo:rustc-env=VERGEN_GIT_SHA=VERGEN_UNAVAILABLE");
    static GIT_DIRTY_UNAVAIL_RE_STR: LazyLock<&'static str> =
        LazyLock::new(|| r"cargo:rustc-env=VERGEN_GIT_DIRTY=VERGEN_UNAVAILABLE");
    static WARNINGS_RERUN_RE_STR: LazyLock<&'static str> = LazyLock::new(|| {
        r"cargo:warning=(.*?)
cargo:warning=VERGEN_GIT_BRANCH set to default
cargo:warning=VERGEN_GIT_COMMIT_AUTHOR_EMAIL set to default
cargo:warning=VERGEN_GIT_COMMIT_AUTHOR_NAME set to default
cargo:warning=VERGEN_GIT_COMMIT_COUNT set to default
cargo:warning=VERGEN_GIT_COMMIT_DATE set to default
cargo:warning=VERGEN_GIT_COMMIT_MESSAGE set to default
cargo:warning=VERGEN_GIT_COMMIT_TIMESTAMP set to default
cargo:warning=VERGEN_GIT_DESCRIBE set to default
cargo:warning=VERGEN_GIT_SHA set to default
cargo:warning=VERGEN_GIT_DIRTY set to default
cargo:rerun-if-changed=build.rs
cargo:rerun-if-env-changed=VERGEN_IDEMPOTENT
cargo:rerun-if-env-changed=VERGEN_DEFAULT_ON_ERROR
cargo:rerun-if-env-changed=SOURCE_DATE_EPOCH"
    });
    static WARNINGS_ONLY_RE_STR: LazyLock<&'static str> = LazyLock::new(|| {
        r"cargo:warning=(.*?)
cargo:warning=Unable to set VERGEN_GIT_BRANCH
cargo:warning=Unable to set VERGEN_GIT_COMMIT_AUTHOR_EMAIL
cargo:warning=Unable to set VERGEN_GIT_COMMIT_AUTHOR_NAME
cargo:warning=Unable to set VERGEN_GIT_COMMIT_COUNT
cargo:warning=Unable to set VERGEN_GIT_COMMIT_DATE
cargo:warning=Unable to set VERGEN_GIT_COMMIT_MESSAGE
cargo:warning=Unable to set VERGEN_GIT_COMMIT_TIMESTAMP
cargo:warning=Unable to set VERGEN_GIT_DESCRIBE
cargo:warning=Unable to set VERGEN_GIT_SHA
cargo:warning=Unable to set VERGEN_GIT_DIRTY
cargo:rerun-if-changed=build.rs
cargo:rerun-if-env-changed=VERGEN_IDEMPOTENT
cargo:rerun-if-env-changed=VERGEN_DEFAULT_ON_ERROR
cargo:rerun-if-env-changed=SOURCE_DATE_EPOCH"
    });
    fn git_regex_inst() -> Result<Regex> {
        let re_str = [
            *GIT_BRANCH_RE_STR,
            *GIT_CAE_RE_STR,
            *GIT_CAN_RE_STR,
            *GIT_CC_RE_STR,
            *GIT_CD_RE_STR,
            *GIT_CM_RE_STR,
            *GIT_CT_RE_STR,
            *GIT_DESCRIBE_RE_STR,
            *GIT_SHA_RE_STR,
            *GIT_DIRTY_RE_STR,
        ]
        .join("\n");
        Ok(Regex::new(&re_str)?)
    }
    fn git_regex_short_inst() -> Result<Regex> {
        let re_str = [
            *GIT_BRANCH_RE_STR,
            *GIT_CAE_RE_STR,
            *GIT_CAN_RE_STR,
            *GIT_CC_RE_STR,
            *GIT_CD_RE_STR,
            *GIT_CM_RE_STR,
            *GIT_CT_RE_STR,
            *GIT_DESCRIBE_RE_STR,
            *GIT_SHORT_SHA_RE_STR,
            *GIT_DIRTY_RE_STR,
        ]
        .join("\n");
        Ok(Regex::new(&re_str)?)
    }
    fn git_regex_idem_inst() -> Result<Regex> {
        let re_str = [
            *GIT_BRANCH_RE_STR,
            *GIT_CAE_RE_STR,
            *GIT_CAN_RE_STR,
            *GIT_CC_RE_STR,
            *GIT_CD_IDEM_RE_STR,
            *GIT_CM_RE_STR,
            *GIT_CT_IDEM_RE_STR,
            *GIT_DESCRIBE_RE_STR,
            *GIT_SHA_RE_STR,
            *GIT_DIRTY_RE_STR,
        ]
        .join("\n");
        Ok(Regex::new(&re_str)?)
    }
    fn all_unavailable_output() -> Result<Regex> {
        let re_str = [
            *GIT_BRANCH_UNAVAIL_RE_STR,
            *GIT_COMMIT_AUTHOR_EMAIL_UNAVAIL_RE_STR,
            *GIT_COMMIT_AUTHOR_NAME_UNAVAIL_RE_STR,
            *GIT_COMMIT_COUNT_UNAVAIL_RE_STR,
            *GIT_COMMIT_DATE_UNAVAIL_RE_STR,
            *GIT_COMMIT_MESSAGE_UNAVAIL_RE_STR,
            *GIT_COMMIT_TIMESTAMP_UNAVAIL_RE_STR,
            *GIT_DESCRIBE_UNAVAIL_RE_STR,
            *GIT_SHA_UNAVAIL_RE_STR,
            *GIT_DIRTY_UNAVAIL_RE_STR,
            *WARNINGS_RERUN_RE_STR,
        ]
        .join("\n");
        Ok(Regex::new(&re_str)?)
    }
    fn all_warning_output() -> Result<Regex> {
        Ok(Regex::new(&WARNINGS_ONLY_RE_STR)?)
    }

    fn repo_exists() -> Result<()> {
        let curr_dir = env::current_dir()?;
        let _repo = gix::discover(curr_dir)?;
        Ok(())
    }

    #[test]
    #[serial]
    fn git_all_output() -> Result<()> {
        let mut stdout_buf = vec![];
        let mut gix = Gix::all_git();
        let _ = gix.at_path(temp_dir());
        let failed = Emitter::default()
            .add_instructions(&gix)?
            .emit_to(&mut stdout_buf)?;
        let output = String::from_utf8_lossy(&stdout_buf);
        assert!(!failed);
        assert!(all_warning_output()?.is_match(&output));
        Ok(())
    }

    #[test]
    #[serial]
    fn git_all_output_idempotent() -> Result<()> {
        let mut stdout_buf = vec![];
        let mut gix = Gix::all_git();
        let _ = gix.at_path(temp_dir());
        let failed = Emitter::default()
            .idempotent()
            .add_instructions(&gix)?
            .emit_to(&mut stdout_buf)?;
        let output = String::from_utf8_lossy(&stdout_buf);
        assert!(!failed);
        assert!(all_unavailable_output()?.is_match(&output));
        Ok(())
    }

    #[test]
    #[serial]
    fn git_all_output_default_on_error() -> Result<()> {
        let mut stdout_buf = vec![];
        let mut gix = Gix::all_git();
        let _ = gix.at_path(temp_dir());
        let failed = Emitter::default()
            .default_on_error()
            .add_instructions(&gix)?
            .emit_to(&mut stdout_buf)?;
        let output = String::from_utf8_lossy(&stdout_buf);
        assert!(!failed);
        // Outside a worktree, default_on_error emits the unavailable placeholder
        // (same as idempotent) rather than leaving the vars unset.
        assert!(all_unavailable_output()?.is_match(&output));
        Ok(())
    }

    #[test]
    #[serial]
    fn git_all_output_default_on_error_env() -> Result<()> {
        with_var("VERGEN_DEFAULT_ON_ERROR", Some("true"), || -> Result<()> {
            let mut stdout_buf = vec![];
            let mut gix = Gix::all_git();
            let _ = gix.at_path(temp_dir());
            let failed = Emitter::default()
                .add_instructions(&gix)?
                .emit_to(&mut stdout_buf)?;
            let output = String::from_utf8_lossy(&stdout_buf);
            assert!(!failed);
            assert!(all_unavailable_output()?.is_match(&output));
            Ok(())
        })
    }

    #[test]
    #[serial]
    fn git_all_output_default_on_error_test_repo() -> Result<()> {
        // Inside a real worktree, default_on_error has no effect: the real git
        // values are still emitted.
        let repo = TestRepos::new(true, true, false)?;
        let mut stdout_buf = vec![];
        let mut gix = Gix::all_git();
        let _ = gix.at_path(repo.path());
        let failed = Emitter::default()
            .default_on_error()
            .add_instructions(&gix)?
            .emit_to(&mut stdout_buf)?;
        assert!(!failed);
        let output = String::from_utf8_lossy(&stdout_buf);
        assert!(git_regex_inst()?.is_match(&output));
        Ok(())
    }

    #[test]
    #[serial]
    fn git_all_output_default_dir() -> Result<()> {
        let mut stdout_buf = vec![];
        let gix = Gix::all_git();
        let failed = Emitter::default()
            .add_instructions(&gix)?
            .emit_to(&mut stdout_buf)?;
        let output = String::from_utf8_lossy(&stdout_buf);
        assert!(!failed);
        assert!(repo_exists().is_ok());
        assert!(git_regex_inst()?.is_match(&output));
        Ok(())
    }

    #[test]
    #[serial]
    fn git_all_flags_test_repo() -> Result<()> {
        let repo = TestRepos::new(true, false, false)?;
        let mut stdout_buf = vec![];
        let mut gix = Gix::all().describe(true, false, None).sha(true).build();
        let _ = gix.at_path(repo.path());
        let failed = Emitter::default()
            .add_instructions(&gix)?
            .emit_to(&mut stdout_buf)?;
        assert!(!failed);
        let output = String::from_utf8_lossy(&stdout_buf);
        assert!(git_regex_short_inst()?.is_match(&output));
        Ok(())
    }

    #[test]
    #[serial]
    fn git_all_flags_test_repo_local() -> Result<()> {
        let repo = TestRepos::new(true, false, false)?;
        let mut stdout_buf = vec![];
        let mut gix = Gix::all()
            .describe(true, false, None)
            .sha(true)
            .use_local(true)
            .build();
        let _ = gix.at_path(repo.path());
        let result = || -> Result<bool> {
            let failed = Emitter::default()
                .fail_on_error()
                .add_instructions(&gix)?
                .emit_to(&mut stdout_buf)?;
            Ok(failed)
        }();

        check_local_result(result, &stdout_buf)
    }

    #[cfg(target_os = "windows")]
    fn check_local_result(result: Result<bool>, stdout_buf: &[u8]) -> Result<()> {
        let _failed = result?;
        let output = String::from_utf8_lossy(stdout_buf);
        assert!(git_regex_short_inst()?.is_match(&output));
        Ok(())
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    fn check_local_result(result: Result<bool>, stdout_buf: &[u8]) -> Result<()> {
        let _failed = result?;
        let output = String::from_utf8_lossy(stdout_buf);
        assert!(git_regex_short_inst()?.is_match(&output));
        Ok(())
    }

    #[test]
    #[serial]
    fn git_all_output_test_repo() -> Result<()> {
        let repo = TestRepos::new(true, true, false)?;
        let mut stdout_buf = vec![];
        let mut gix = Gix::all_git();
        let _ = gix.at_path(repo.path());
        let failed = Emitter::default()
            .add_instructions(&gix)?
            .emit_to(&mut stdout_buf)?;
        assert!(!failed);
        let output = String::from_utf8_lossy(&stdout_buf);
        assert!(git_regex_inst()?.is_match(&output));
        Ok(())
    }

    #[test]
    #[serial]
    fn git_all_describe_all_test_repo() -> Result<()> {
        let repo = TestRepos::new(true, true, false)?;
        let mut stdout_buf = vec![];

        let mut gix = Gix::all()
            .describe(false, true, Some("0.1.0")) // Include only annotated tags
            .build();
        let _ = gix.at_path(repo.path());
        let failed = Emitter::default()
            .add_instructions(&gix)?
            .emit_to(&mut stdout_buf)?;
        assert!(!failed);
        let output = String::from_utf8_lossy(&stdout_buf);
        assert!(git_regex_inst()?.is_match(&output));
        assert!(output.contains("VERGEN_GIT_DESCRIBE=0.1.0"));

        stdout_buf.clear();

        let mut gix = Gix::all()
            .describe(true, true, Some("0.2.0-rc1")) // Include both annotated and lightweight tags
            .build();
        let _ = gix.at_path(repo.path());
        let failed = Emitter::default()
            .add_instructions(&gix)?
            .emit_to(&mut stdout_buf)?;
        assert!(!failed);
        let output = String::from_utf8_lossy(&stdout_buf);
        assert!(git_regex_inst()?.is_match(&output));
        assert!(output.contains("VERGEN_GIT_DESCRIBE=0.2.0-rc1"));

        Ok(())
    }

    #[test]
    #[serial]
    fn git_emit_at_test_repo() -> Result<()> {
        let repo = TestRepos::new(true, false, false)?;
        let mut gix = Gix::all().describe(true, false, None).sha(true).build();
        let _ = gix.at_path(repo.path());
        assert!(Emitter::default().add_instructions(&gix)?.emit().is_ok());
        Ok(())
    }

    mod git_dirty {
        use anyhow::Result;
        use serial_test::serial;
        use test_util::TestRepos;
        use vergen_gix::{Emitter, Gix};

        const GIT_DIRTY_TRUE_OUTPUT: &str = r"cargo:rustc-env=VERGEN_GIT_DIRTY=true";
        const GIT_DIRTY_FALSE_OUTPUT: &str = r"cargo:rustc-env=VERGEN_GIT_DIRTY=false";

        fn strip_reruns(output: &str) -> String {
            let lines: Vec<&str> = output
                .lines()
                .filter(|line| !line.starts_with("cargo:rerun-if"))
                .collect();

            lines.join("\n")
        }

        #[test]
        #[serial]
        fn git_dirty_ignore_untracked_no_modified_no_untracked() -> Result<()> {
            // On a repository with no modified files and no untracked files,
            // dirty should be false.
            let repo = TestRepos::new(false, false, false)?;

            let mut stdout_buf = vec![];
            let mut gix = Gix::builder().dirty(false).build();
            let _ = gix.at_path(repo.path());
            let _emitter = Emitter::default()
                .add_instructions(&gix)?
                .emit_to(&mut stdout_buf)?;

            let output = String::from_utf8_lossy(&stdout_buf);
            let stripped_output = strip_reruns(&output);
            assert_eq!(GIT_DIRTY_FALSE_OUTPUT, stripped_output);
            Ok(())
        }

        #[test]
        #[serial]
        fn git_dirty_include_untracked_no_modified_no_untracked() -> Result<()> {
            // On a repository with no modified files and no untracked files,
            // dirty should be false.
            let repo = TestRepos::new(false, false, false)?;

            let mut stdout_buf = vec![];
            let mut gix = Gix::builder().dirty(true).build();
            let _ = gix.at_path(repo.path());
            let _emitter = Emitter::default()
                .add_instructions(&gix)?
                .emit_to(&mut stdout_buf)?;

            let output = String::from_utf8_lossy(&stdout_buf);
            let stripped_output = strip_reruns(&output);
            assert_eq!(GIT_DIRTY_FALSE_OUTPUT, stripped_output);
            Ok(())
        }

        #[test]
        #[serial]
        fn git_dirty_ignore_untracked_modified_no_untracked() -> Result<()> {
            // On a repository with modified files and no untracked files,
            // dirty should be true.
            let repo = TestRepos::new(true, false, false)?;

            let mut stdout_buf = vec![];
            let mut gix = Gix::builder().dirty(false).build();
            let _ = gix.at_path(repo.path());
            let _emitter = Emitter::default()
                .add_instructions(&gix)?
                .emit_to(&mut stdout_buf)?;

            let output = String::from_utf8_lossy(&stdout_buf);
            let stripped_output = strip_reruns(&output);
            assert_eq!(GIT_DIRTY_TRUE_OUTPUT, stripped_output);
            Ok(())
        }

        #[test]
        #[serial]
        fn git_dirty_include_untracked_modified_no_untracked() -> Result<()> {
            // On a repository with modified files and no untracked files,
            // dirty should be true.
            let repo = TestRepos::new(true, false, false)?;

            let mut stdout_buf = vec![];
            let mut gix = Gix::builder().dirty(true).build();
            let _ = gix.at_path(repo.path());
            let _emitter = Emitter::default()
                .add_instructions(&gix)?
                .emit_to(&mut stdout_buf)?;

            let output = String::from_utf8_lossy(&stdout_buf);
            let stripped_output = strip_reruns(&output);
            assert_eq!(GIT_DIRTY_TRUE_OUTPUT, stripped_output);
            Ok(())
        }

        #[test]
        #[serial]
        fn git_dirty_ignore_untracked_no_modified_untracked() -> Result<()> {
            // On a repository with no modified files and untracked files,
            // dirty should be false when include_untracked is false.
            let repo = TestRepos::new(false, true, false)?;

            let mut stdout_buf = vec![];
            let mut gix = Gix::builder().dirty(false).build();
            let _ = gix.at_path(repo.path());
            let _emitter = Emitter::default()
                .add_instructions(&gix)?
                .emit_to(&mut stdout_buf)?;

            let output = String::from_utf8_lossy(&stdout_buf);
            let stripped_output = strip_reruns(&output);
            assert_eq!(GIT_DIRTY_FALSE_OUTPUT, stripped_output);
            Ok(())
        }

        #[test]
        #[serial]
        fn git_dirty_include_untracked_no_modified_untracked() -> Result<()> {
            // On a repository with no modified files and untracked files,
            // dirty should be true when include_untracked is true.
            let repo = TestRepos::new(false, true, false)?;

            let mut stdout_buf = vec![];
            let mut gix = Gix::builder().dirty(true).build();
            let _ = gix.at_path(repo.path());
            let _emitter = Emitter::default()
                .add_instructions(&gix)?
                .emit_to(&mut stdout_buf)?;

            let output = String::from_utf8_lossy(&stdout_buf);
            let stripped_output = strip_reruns(&output);
            assert_eq!(GIT_DIRTY_TRUE_OUTPUT, stripped_output);
            Ok(())
        }

        #[test]
        #[serial]
        fn git_dirty_ignore_untracked_modified_untracked() -> Result<()> {
            // On a repository with modified files and untracked files,
            // dirty should be true.
            let repo = TestRepos::new(true, true, false)?;

            let mut stdout_buf = vec![];
            let mut gix = Gix::builder().dirty(false).build();
            let _ = gix.at_path(repo.path());
            let _emitter = Emitter::default()
                .add_instructions(&gix)?
                .emit_to(&mut stdout_buf)?;

            let output = String::from_utf8_lossy(&stdout_buf);
            let stripped_output = strip_reruns(&output);
            assert_eq!(GIT_DIRTY_TRUE_OUTPUT, stripped_output);
            Ok(())
        }

        #[test]
        #[serial]
        fn git_dirty_include_untracked_modified_untracked() -> Result<()> {
            // On a repository with modified files and untracked files,
            // dirty should be true.
            let repo = TestRepos::new(true, true, false)?;

            let mut stdout_buf = vec![];
            let mut gix = Gix::builder().dirty(true).build();
            let _ = gix.at_path(repo.path());
            let _emitter = Emitter::default()
                .add_instructions(&gix)?
                .emit_to(&mut stdout_buf)?;

            let output = String::from_utf8_lossy(&stdout_buf);
            let stripped_output = strip_reruns(&output);
            assert_eq!(GIT_DIRTY_TRUE_OUTPUT, stripped_output);
            Ok(())
        }
    }

    #[test]
    #[serial]
    fn git_all_idempotent_output() -> Result<()> {
        let mut stdout_buf = vec![];
        let gix = Gix::all_git();
        let failed = Emitter::default()
            .idempotent()
            .add_instructions(&gix)?
            .emit_to(&mut stdout_buf)?;
        let output = String::from_utf8_lossy(&stdout_buf);
        assert!(!failed);
        assert!(repo_exists().is_ok());
        assert!(git_regex_idem_inst()?.is_match(&output));
        Ok(())
    }

    #[test]
    #[serial_test::serial]
    fn git_all_idempotent_output_quiet() -> Result<()> {
        let mut stdout_buf = vec![];
        let gix = Gix::all_git();
        let failed = Emitter::default()
            .idempotent()
            .quiet()
            .add_instructions(&gix)?
            .emit_to(&mut stdout_buf)?;
        let output = String::from_utf8_lossy(&stdout_buf);
        assert!(!failed);
        assert!(repo_exists().is_ok());
        assert!(git_regex_idem_inst()?.is_match(&output));
        Ok(())
    }

    #[test]
    #[serial]
    fn git_branch_override_works() {
        with_var("VERGEN_GIT_BRANCH", Some("this is a bad date"), || {
            let result = || -> Result<()> {
                let mut stdout_buf = vec![];
                let gix = Gix::all_git();
                let _failed = Emitter::default()
                    .add_instructions(&gix)?
                    .emit_to(&mut stdout_buf)?;
                let output = String::from_utf8_lossy(&stdout_buf);
                assert!(output.contains("cargo:rustc-env=VERGEN_GIT_BRANCH=this is a bad date"));
                assert!(output.contains("cargo:warning=VERGEN_GIT_BRANCH overidden"));
                Ok(())
            }();
            assert!(result.is_ok());
        });
    }

    #[test]
    #[serial]
    fn git_commit_author_email_override_works() {
        with_var(
            "VERGEN_GIT_COMMIT_AUTHOR_EMAIL",
            Some("this is a bad date"),
            || {
                let result = || -> Result<()> {
                    let mut stdout_buf = vec![];
                    let gix = Gix::all_git();
                    let _failed = Emitter::default()
                        .add_instructions(&gix)?
                        .emit_to(&mut stdout_buf)?;
                    let output = String::from_utf8_lossy(&stdout_buf);
                    assert!(output.contains(
                        "cargo:rustc-env=VERGEN_GIT_COMMIT_AUTHOR_EMAIL=this is a bad date"
                    ));
                    assert!(
                        output.contains("cargo:warning=VERGEN_GIT_COMMIT_AUTHOR_EMAIL overidden")
                    );
                    Ok(())
                }();
                assert!(result.is_ok());
            },
        );
    }

    #[test]
    #[serial]
    fn git_commit_author_name_override_works() {
        with_var(
            "VERGEN_GIT_COMMIT_AUTHOR_NAME",
            Some("this is a bad date"),
            || {
                let result = || -> Result<()> {
                    let mut stdout_buf = vec![];
                    let gix = Gix::all_git();
                    let _failed = Emitter::default()
                        .add_instructions(&gix)?
                        .emit_to(&mut stdout_buf)?;
                    let output = String::from_utf8_lossy(&stdout_buf);
                    assert!(output.contains(
                        "cargo:rustc-env=VERGEN_GIT_COMMIT_AUTHOR_NAME=this is a bad date"
                    ));
                    assert!(
                        output.contains("cargo:warning=VERGEN_GIT_COMMIT_AUTHOR_NAME overidden")
                    );
                    Ok(())
                }();
                assert!(result.is_ok());
            },
        );
    }

    #[test]
    #[serial]
    fn git_commit_count_override_works() {
        with_var(
            "VERGEN_GIT_COMMIT_COUNT",
            Some("this is a bad date"),
            || {
                let result = || -> Result<()> {
                    let mut stdout_buf = vec![];
                    let gix = Gix::all_git();
                    let _failed = Emitter::default()
                        .add_instructions(&gix)?
                        .emit_to(&mut stdout_buf)?;
                    let output = String::from_utf8_lossy(&stdout_buf);
                    assert!(
                        output
                            .contains("cargo:rustc-env=VERGEN_GIT_COMMIT_COUNT=this is a bad date")
                    );
                    assert!(output.contains("cargo:warning=VERGEN_GIT_COMMIT_COUNT overidden"));
                    Ok(())
                }();
                assert!(result.is_ok());
            },
        );
    }

    #[test]
    #[serial]
    fn git_commit_date_override_works() {
        with_var("VERGEN_GIT_COMMIT_DATE", Some("this is a bad date"), || {
            let result = || -> Result<()> {
                let mut stdout_buf = vec![];
                let gix = Gix::all_git();
                let _failed = Emitter::default()
                    .add_instructions(&gix)?
                    .emit_to(&mut stdout_buf)?;
                let output = String::from_utf8_lossy(&stdout_buf);
                assert!(
                    output.contains("cargo:rustc-env=VERGEN_GIT_COMMIT_DATE=this is a bad date")
                );
                assert!(output.contains("cargo:warning=VERGEN_GIT_COMMIT_DATE overidden"));
                Ok(())
            }();
            assert!(result.is_ok());
        });
    }

    #[test]
    #[serial]
    fn git_commit_message_override_works() {
        with_var(
            "VERGEN_GIT_COMMIT_MESSAGE",
            Some("this is a bad date"),
            || {
                let result = || -> Result<()> {
                    let mut stdout_buf = vec![];
                    let gix = Gix::all_git();
                    let _failed = Emitter::default()
                        .add_instructions(&gix)?
                        .emit_to(&mut stdout_buf)?;
                    let output = String::from_utf8_lossy(&stdout_buf);
                    assert!(
                        output.contains(
                            "cargo:rustc-env=VERGEN_GIT_COMMIT_MESSAGE=this is a bad date"
                        )
                    );
                    assert!(output.contains("cargo:warning=VERGEN_GIT_COMMIT_MESSAGE overidden"));
                    Ok(())
                }();
                assert!(result.is_ok());
            },
        );
    }

    #[test]
    #[serial]
    fn git_commit_timestamp_override_works() {
        with_var(
            "VERGEN_GIT_COMMIT_TIMESTAMP",
            Some("this is a bad date"),
            || {
                let result = || -> Result<()> {
                    let mut stdout_buf = vec![];
                    let gix = Gix::all_git();
                    let _failed = Emitter::default()
                        .add_instructions(&gix)?
                        .emit_to(&mut stdout_buf)?;
                    let output = String::from_utf8_lossy(&stdout_buf);
                    assert!(output.contains(
                        "cargo:rustc-env=VERGEN_GIT_COMMIT_TIMESTAMP=this is a bad date"
                    ));
                    assert!(output.contains("cargo:warning=VERGEN_GIT_COMMIT_TIMESTAMP overidden"));
                    Ok(())
                }();
                assert!(result.is_ok());
            },
        );
    }

    #[test]
    #[serial]
    fn git_describe_override_works() {
        with_var("VERGEN_GIT_DESCRIBE", Some("this is a bad date"), || {
            let result = || -> Result<()> {
                let mut stdout_buf = vec![];
                let gix = Gix::all_git();
                let _failed = Emitter::default()
                    .add_instructions(&gix)?
                    .emit_to(&mut stdout_buf)?;
                let output = String::from_utf8_lossy(&stdout_buf);
                assert!(output.contains("cargo:rustc-env=VERGEN_GIT_DESCRIBE=this is a bad date"));
                assert!(output.contains("cargo:warning=VERGEN_GIT_DESCRIBE overidden"));
                Ok(())
            }();
            assert!(result.is_ok());
        });
    }

    #[test]
    #[serial]
    fn git_sha_override_works() {
        with_var("VERGEN_GIT_SHA", Some("this is a bad date"), || {
            let result = || -> Result<()> {
                let mut stdout_buf = vec![];
                let gix = Gix::all_git();
                let _failed = Emitter::default()
                    .add_instructions(&gix)?
                    .emit_to(&mut stdout_buf)?;
                let output = String::from_utf8_lossy(&stdout_buf);
                assert!(output.contains("cargo:rustc-env=VERGEN_GIT_SHA=this is a bad date"));
                assert!(output.contains("cargo:warning=VERGEN_GIT_SHA overidden"));
                Ok(())
            }();
            assert!(result.is_ok());
        });
    }

    #[test]
    #[serial]
    fn git_dirty_override_works() {
        with_var("VERGEN_GIT_DIRTY", Some("this is a bad date"), || {
            let result = || -> Result<()> {
                let mut stdout_buf = vec![];
                let gix = Gix::all_git();
                let _failed = Emitter::default()
                    .add_instructions(&gix)?
                    .emit_to(&mut stdout_buf)?;
                let output = String::from_utf8_lossy(&stdout_buf);
                assert!(output.contains("cargo:rustc-env=VERGEN_GIT_DIRTY=this is a bad date"));
                assert!(output.contains("cargo:warning=VERGEN_GIT_DIRTY overidden"));
                Ok(())
            }();
            assert!(result.is_ok());
        });
    }
}
