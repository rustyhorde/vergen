// Copyright (c) 2022 vergen developers
//
// Licensed under the Apache License, Version 2.0
// <LICENSE-APACHE or https://www.apache.org/licenses/LICENSE-2.0> or the MIT
// license <LICENSE-MIT or https://opensource.org/licenses/MIT>, at your
// option. All files in the project carrying such notice may not be copied,
// modified, or distributed except according to those terms.

//! Check the `VERGEN_BUILD_*` instructions as cargo sees them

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

#[cfg(feature = "build")]
mod test_build {
    use std::sync::LazyLock;

    use anyhow::Result;
    use regex::Regex;
    use serial_test::serial;
    use temp_env::{with_var, with_var_unset};
    use vergen::{Build, Emitter};
    use vergen_lib::CustomInsGen;

    static DATE_RE_STR: LazyLock<&'static str> =
        LazyLock::new(|| r"cargo:rustc-env=VERGEN_BUILD_DATE=\d{4}-\d{2}-\d{2}");
    static DATE_IDEM_RE_STR: LazyLock<&'static str> =
        LazyLock::new(|| r"cargo:rustc-env=VERGEN_BUILD_DATE=VERGEN_IDEMPOTENT_OUTPUT");
    static TIMESTAMP_RE_STR: LazyLock<&'static str> = LazyLock::new(
        || r"cargo:rustc-env=VERGEN_BUILD_TIMESTAMP=([0-9]+)-(0[1-9]|1[012])-(0[1-9]|[12][0-9]|3[01])[Tt]([01][0-9]|2[0-3]):([0-5][0-9]):([0-5][0-9]|60)(\.[0-9]+)?(([Zz])|([\+|\-]([01][0-9]|2[0-3]):[0-5][0-9]))",
    );
    static TIMESTAMP_IDEM_RE_STR: LazyLock<&'static str> =
        LazyLock::new(|| r"cargo:rustc-env=VERGEN_BUILD_TIMESTAMP=VERGEN_IDEMPOTENT_OUTPUT");
    static CUSTOM_RE_STR: LazyLock<&'static str> = LazyLock::new(|| r"cargo:rustc-env=test=value");
    static CUSTOM_IDEM_RE_STR: LazyLock<&'static str> =
        LazyLock::new(|| r"cargo:rustc-env=test=VERGEN_IDEMPOTENT_OUTPUT");
    fn build_regex_inst() -> Result<Regex> {
        let re_str = [*DATE_RE_STR, *TIMESTAMP_RE_STR].join("\n");
        Ok(Regex::new(&re_str)?)
    }
    fn build_custom_regex_inst() -> Result<Regex> {
        let re_str = [*DATE_RE_STR, *TIMESTAMP_RE_STR, *CUSTOM_RE_STR].join("\n");
        Ok(Regex::new(&re_str)?)
    }
    fn build_custom_idem_inst() -> Result<Regex> {
        let re_str = [
            *DATE_IDEM_RE_STR,
            *TIMESTAMP_IDEM_RE_STR,
            *CUSTOM_IDEM_RE_STR,
        ]
        .join("\n");
        Ok(Regex::new(&re_str)?)
    }
    fn build_custom_fail_idem_inst() -> Result<Regex> {
        let re_str = [*DATE_RE_STR, *TIMESTAMP_RE_STR, *CUSTOM_IDEM_RE_STR].join("\n");
        Ok(Regex::new(&re_str)?)
    }

    const IDEM_OUTPUT: &str = r"cargo:rustc-env=VERGEN_BUILD_DATE=VERGEN_IDEMPOTENT_OUTPUT
cargo:rustc-env=VERGEN_BUILD_TIMESTAMP=VERGEN_IDEMPOTENT_OUTPUT
cargo:warning=VERGEN_BUILD_DATE set to default
cargo:warning=VERGEN_BUILD_TIMESTAMP set to default
cargo:rerun-if-changed=build.rs
cargo:rerun-if-env-changed=VERGEN_IDEMPOTENT
cargo:rerun-if-env-changed=VERGEN_DEFAULT_ON_ERROR
cargo:rerun-if-env-changed=SOURCE_DATE_EPOCH
";

    const IDEM_OUTPUT_CUSTOM_BUILDRS: &str = r"cargo:rustc-env=VERGEN_BUILD_DATE=VERGEN_IDEMPOTENT_OUTPUT
cargo:rustc-env=VERGEN_BUILD_TIMESTAMP=VERGEN_IDEMPOTENT_OUTPUT
cargo:warning=VERGEN_BUILD_DATE set to default
cargo:warning=VERGEN_BUILD_TIMESTAMP set to default
cargo:rerun-if-changed=a/custom_build.rs
cargo:rerun-if-env-changed=VERGEN_IDEMPOTENT
cargo:rerun-if-env-changed=VERGEN_DEFAULT_ON_ERROR
cargo:rerun-if-env-changed=SOURCE_DATE_EPOCH
";

    const SOURCE_DATE_EPOCH_IDEM_OUTPUT: &str = r"cargo:rustc-env=VERGEN_BUILD_DATE=2022-12-23
cargo:rustc-env=VERGEN_BUILD_TIMESTAMP=2022-12-23T15:29:20.000000000Z
cargo:rerun-if-changed=build.rs
cargo:rerun-if-env-changed=VERGEN_IDEMPOTENT
cargo:rerun-if-env-changed=VERGEN_DEFAULT_ON_ERROR
cargo:rerun-if-env-changed=SOURCE_DATE_EPOCH
";

    const QUIET_IDEM_OUTPUT: &str = r"cargo:rustc-env=VERGEN_BUILD_DATE=VERGEN_IDEMPOTENT_OUTPUT
cargo:rustc-env=VERGEN_BUILD_TIMESTAMP=VERGEN_IDEMPOTENT_OUTPUT
cargo:rerun-if-changed=build.rs
cargo:rerun-if-env-changed=VERGEN_IDEMPOTENT
cargo:rerun-if-env-changed=VERGEN_DEFAULT_ON_ERROR
cargo:rerun-if-env-changed=SOURCE_DATE_EPOCH
";

    #[test]
    #[serial]
    fn build_all_output() -> Result<()> {
        let mut stdout_buf = vec![];
        let build = Build::all_build();
        Emitter::new()
            .add_instructions(&build)?
            .emit_to(&mut stdout_buf)?;
        let output = String::from_utf8_lossy(&stdout_buf);
        assert!(build_regex_inst()?.is_match(&output));
        Ok(())
    }

    #[test]
    #[serial]
    fn build_all_with_custom_output() -> Result<()> {
        let mut stdout_buf = vec![];
        let build = Build::all_build();
        let cust_gen = CustomInsGen::default();
        Emitter::new()
            .add_instructions(&build)?
            .add_custom_instructions(&cust_gen)?
            .emit_to(&mut stdout_buf)?;
        let output = String::from_utf8_lossy(&stdout_buf);
        assert!(build_custom_regex_inst()?.is_match(&output));
        Ok(())
    }

    #[test]
    #[serial]
    fn build_all_with_custom_idempotent_output() -> Result<()> {
        let mut stdout_buf = vec![];
        let build = Build::all_build();
        let cust_gen = CustomInsGen::builder().build();
        Emitter::new()
            .idempotent()
            .add_instructions(&build)?
            .add_custom_instructions(&cust_gen)?
            .emit_to(&mut stdout_buf)?;
        let output = String::from_utf8_lossy(&stdout_buf);
        assert!(build_custom_idem_inst()?.is_match(&output));
        Ok(())
    }

    #[test]
    #[serial]
    fn build_all_with_custom_fail() -> Result<()> {
        let build = Build::all_build();
        let cust_gen = CustomInsGen::builder().fail(true).build();
        assert!(
            Emitter::new()
                .fail_on_error()
                .add_instructions(&build)?
                .add_custom_instructions(&cust_gen)
                .is_err()
        );
        Ok(())
    }

    #[test]
    #[serial]
    fn build_all_with_custom_default() -> Result<()> {
        let mut stdout_buf = vec![];
        let build = Build::all_build();
        let cust_gen = CustomInsGen::builder().fail(true).build();
        Emitter::new()
            .add_instructions(&build)?
            .add_custom_instructions(&cust_gen)?
            .emit_to(&mut stdout_buf)?;
        let output = String::from_utf8_lossy(&stdout_buf);
        assert!(build_custom_fail_idem_inst()?.is_match(&output));
        Ok(())
    }

    #[test]
    #[serial]
    fn build_all_output_local() -> Result<()> {
        with_var("SOURCE_DATE_EPOCH", Some("1671809360"), || {
            let result = || -> Result<()> {
                let mut stdout_buf = vec![];
                let build = Build::builder()
                    .build_date(true)
                    .build_timestamp(true)
                    .use_local(true)
                    .build();
                let result = Emitter::new()
                    .add_instructions(&build)?
                    .fail_on_error()
                    .emit_to(&mut stdout_buf);
                assert!(result.is_ok());
                let output = String::from_utf8_lossy(&stdout_buf);
                assert!(build_regex_inst()?.is_match(&output));
                Ok(())
            }();
            assert!(result.is_ok());
        });
        Ok(())
    }

    #[test]
    #[serial]
    fn build_all_idempotent_output() -> Result<()> {
        with_var_unset("SOURCE_DATE_EPOCH", || {
            let result = || -> Result<()> {
                let mut stdout_buf = vec![];
                let build = Build::all_build();
                Emitter::new()
                    .idempotent()
                    .add_instructions(&build)?
                    .emit_to(&mut stdout_buf)?;
                let output = String::from_utf8_lossy(&stdout_buf);
                assert_eq!(IDEM_OUTPUT, output);
                Ok(())
            }();
            assert!(result.is_ok());
        });
        Ok(())
    }

    #[test]
    #[serial]
    fn build_all_idempotent_custom_buildrs_output() -> Result<()> {
        with_var_unset("SOURCE_DATE_EPOCH", || {
            let result = || -> Result<()> {
                let mut stdout_buf = vec![];
                let build = Build::all_build();
                Emitter::new()
                    .idempotent()
                    .custom_build_rs("a/custom_build.rs")
                    .add_instructions(&build)?
                    .emit_to(&mut stdout_buf)?;
                let output = String::from_utf8_lossy(&stdout_buf);
                assert_eq!(IDEM_OUTPUT_CUSTOM_BUILDRS, output);
                Ok(())
            }();
            assert!(result.is_ok());
        });
        Ok(())
    }

    #[test]
    #[serial]
    fn build_all_idempotent_output_quiet() -> Result<()> {
        with_var_unset("SOURCE_DATE_EPOCH", || {
            let result = || -> Result<()> {
                let mut stdout_buf = vec![];
                let build = Build::all_build();
                Emitter::new()
                    .idempotent()
                    .quiet()
                    .add_instructions(&build)?
                    .emit_to(&mut stdout_buf)?;
                let output = String::from_utf8_lossy(&stdout_buf);
                assert_eq!(QUIET_IDEM_OUTPUT, output);
                Ok(())
            }();
            assert!(result.is_ok());
        });
        Ok(())
    }

    #[test]
    #[serial]
    fn build_all_sde_output() -> Result<()> {
        with_var("SOURCE_DATE_EPOCH", Some("1671809360"), || {
            let result = || -> Result<()> {
                let mut stdout_buf = vec![];
                let build = Build::all_build();
                Emitter::new()
                    .add_instructions(&build)?
                    .emit_to(&mut stdout_buf)?;
                let output = String::from_utf8_lossy(&stdout_buf);
                assert_eq!(SOURCE_DATE_EPOCH_IDEM_OUTPUT, output);
                Ok(())
            }();
            assert!(result.is_ok());
        });
        Ok(())
    }
}
