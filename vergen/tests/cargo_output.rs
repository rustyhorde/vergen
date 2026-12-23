// Copyright (c) 2022 vergen developers
//
// Licensed under the Apache License, Version 2.0
// <LICENSE-APACHE or https://www.apache.org/licenses/LICENSE-2.0> or the MIT
// license <LICENSE-MIT or https://opensource.org/licenses/MIT>, at your
// option. All files in the project carrying such notice may not be copied,
// modified, or distributed except according to those terms.

//! Check the `VERGEN_CARGO_*` instructions as cargo sees them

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

#[cfg(feature = "cargo")]
mod test_cargo {
    use std::sync::LazyLock;

    use anyhow::Result;
    #[cfg(feature = "cargo_metadata")]
    use cargo_metadata::DependencyKind;
    use regex::Regex;
    use serial_test::serial;
    use test_util::with_cargo_vars;
    use vergen::Cargo;
    use vergen::Emitter;

    static CARGO_DEBUG_RE_STR: LazyLock<&'static str> =
        LazyLock::new(|| r"cargo:rustc-env=VERGEN_CARGO_DEBUG=(true|false)");
    static CARGO_FEA_RE_STR: LazyLock<&'static str> =
        LazyLock::new(|| r"cargo:rustc-env=VERGEN_CARGO_FEATURES=[a-zA-Z0-9-_]+,[a-zA-Z0-9-_]+");
    static CARGO_OPT_LEVEL_RE_STR: LazyLock<&'static str> =
        LazyLock::new(|| r"cargo:rustc-env=VERGEN_CARGO_OPT_LEVEL=\d{1}");
    static CARGO_TT_RE_STR: LazyLock<&'static str> =
        LazyLock::new(|| r"cargo:rustc-env=VERGEN_CARGO_TARGET_TRIPLE=[a-zA-Z0-9-_]+");
    #[cfg(feature = "cargo_metadata")]
    static CARGO_DEP_RE_STR: LazyLock<&'static str> =
        LazyLock::new(|| r"cargo:rustc-env=VERGEN_CARGO_DEPENDENCIES=.*");
    #[cfg(feature = "cargo_metadata")]
    static CARGO_DEP_NAME_RE_STR: LazyLock<&'static str> =
        LazyLock::new(|| r"(?m)^cargo:rustc-env=VERGEN_CARGO_DEPENDENCIES=anyhow 1\.0\.[0-9]{2,}$");
    #[cfg(feature = "cargo_metadata")]
    static CARGO_DEP_DK_RE_STR: LazyLock<&'static str> = LazyLock::new(
        || r"(?m)^cargo:rustc-env=VERGEN_CARGO_DEPENDENCIES=regex 1\.[0-9]{1,}\.[0-9]{1,}$",
    );
    #[cfg(feature = "cargo_metadata")]
    static CARGO_DEP_RV_RE_STR: LazyLock<&'static str> = LazyLock::new(
        || r"(?m)^cargo:rustc-env=VERGEN_CARGO_DEPENDENCIES=rustversion 1\.0\.[0-9]{2,}$",
    );
    fn cargo_regex() -> Result<Regex> {
        let re_str = [
            *CARGO_DEBUG_RE_STR,
            *CARGO_FEA_RE_STR,
            *CARGO_OPT_LEVEL_RE_STR,
            *CARGO_TT_RE_STR,
            #[cfg(feature = "cargo_metadata")]
            *CARGO_DEP_RE_STR,
        ]
        .join("\n");
        Ok(Regex::new(&re_str)?)
    }
    #[cfg(feature = "cargo_metadata")]
    fn cargo_regex_no_dep() -> Result<Regex> {
        let re_str = [
            *CARGO_DEBUG_RE_STR,
            *CARGO_FEA_RE_STR,
            *CARGO_OPT_LEVEL_RE_STR,
            *CARGO_TT_RE_STR,
        ]
        .join("\n");
        Ok(Regex::new(&re_str)?)
    }
    #[cfg(feature = "cargo_metadata")]
    fn cargo_regex_name() -> Result<Regex> {
        Ok(Regex::new(&CARGO_DEP_NAME_RE_STR)?)
    }
    #[cfg(feature = "cargo_metadata")]
    fn cargo_regex_dk() -> Result<Regex> {
        Ok(Regex::new(&CARGO_DEP_DK_RE_STR)?)
    }
    #[cfg(feature = "cargo_metadata")]
    fn cargo_regex_rv() -> Result<Regex> {
        Ok(Regex::new(&CARGO_DEP_RV_RE_STR)?)
    }

    #[test]
    #[serial]
    fn cargo_all_output() {
        let result = with_cargo_vars(|| {
            let mut stdout_buf = vec![];
            let cargo = Cargo::all_cargo();
            Emitter::default()
                .add_instructions(&cargo)?
                .emit_to(&mut stdout_buf)?;
            let output = String::from_utf8_lossy(&stdout_buf);
            assert!(cargo_regex()?.is_match(&output));
            Ok(())
        });
        assert!(result.is_ok());
    }

    #[test]
    #[serial]
    fn cargo_all_idempotent_output() {
        let result = with_cargo_vars(|| {
            let mut stdout_buf = vec![];
            let cargo = Cargo::all_cargo();
            Emitter::default()
                .idempotent()
                .add_instructions(&cargo)?
                .emit_to(&mut stdout_buf)?;
            let output = String::from_utf8_lossy(&stdout_buf);
            assert!(cargo_regex()?.is_match(&output));
            Ok(())
        });
        assert!(result.is_ok());
    }

    #[test]
    #[serial]
    #[cfg(feature = "cargo_metadata")]
    fn cargo_all_name_filter_none_output() {
        let result = with_cargo_vars(|| {
            let mut stdout_buf = vec![];
            let cargo = Cargo::all_cargo_builder().name_filter("blah").build();
            Emitter::default()
                .add_instructions(&cargo)?
                .emit_to(&mut stdout_buf)?;
            let output = String::from_utf8_lossy(&stdout_buf);
            assert!(cargo_regex_no_dep()?.is_match(&output));
            Ok(())
        });
        assert!(result.is_ok());
    }

    #[test]
    #[serial]
    #[cfg(feature = "cargo_metadata")]
    fn cargo_all_name_filter_some_output() {
        let result = with_cargo_vars(|| {
            let mut stdout_buf = vec![];
            let cargo = Cargo::all_cargo_builder().name_filter("anyhow").build();
            Emitter::default()
                .add_instructions(&cargo)?
                .emit_to(&mut stdout_buf)?;
            let output = String::from_utf8_lossy(&stdout_buf);
            assert!(cargo_regex()?.is_match(&output));
            assert!(cargo_regex_name()?.is_match(&output));
            Ok(())
        });
        assert!(result.is_ok());
    }

    #[test]
    #[serial]
    #[cfg(feature = "cargo_metadata")]
    fn cargo_all_dep_kind_filter_output() {
        let result = with_cargo_vars(|| {
            let mut stdout_buf = vec![];
            let cargo = Cargo::all_cargo_builder()
                .dep_kind_filter(DependencyKind::Build)
                .build();
            Emitter::default()
                .add_instructions(&cargo)?
                .emit_to(&mut stdout_buf)?;
            let output = String::from_utf8_lossy(&stdout_buf);
            assert!(cargo_regex_no_dep()?.is_match(&output));
            assert!(cargo_regex_rv()?.is_match(&output));
            Ok(())
        });
        assert!(result.is_ok());
    }

    #[test]
    #[serial]
    #[cfg(feature = "cargo_metadata")]
    fn cargo_all_dep_kind_filter_with_name_filter_output() {
        let result = with_cargo_vars(|| {
            let mut stdout_buf = vec![];
            let cargo = Cargo::all_cargo_builder()
                .dep_kind_filter(DependencyKind::Development)
                .name_filter("regex")
                .build();
            Emitter::default()
                .add_instructions(&cargo)?
                .emit_to(&mut stdout_buf)?;
            let output = String::from_utf8_lossy(&stdout_buf);
            assert!(cargo_regex()?.is_match(&output));
            assert!(cargo_regex_dk()?.is_match(&output));
            Ok(())
        });
        assert!(result.is_ok());
    }
}
