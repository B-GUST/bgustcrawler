//! D019 license-hygiene invariants for the public `bgustcrawler` crate.
//!
//! `bgustcrawler` is published on Cargo and npm under the Business Source
//! License 1.1 and must keep doing so: the four public B-GUST repositories
//! are *not* migrated to AGPL-3.0 nor to Apache-2.0. These tests pin the
//! license parameters, the attribution documents and the absence of
//! machine-local absolute paths, so a future edit cannot silently break the
//! published licensing terms.

use std::path::{Path, PathBuf};

const LICENSE: &str = include_str!("../LICENSE");
const LICENSE_MIT: &str = include_str!("../LICENSE-MIT");
const README: &str = include_str!("../README.md");
const CARGO_TOML: &str = include_str!("../Cargo.toml");

/// Canonical licensor string used across the public B-GUST repositories.
const CANONICAL_LICENSOR: &str = "Benito August (B-GUST Ecosystem, https://bgustops.com)";

/// Reads a file relative to the crate root.
///
/// `NOTICE` and `CREDITS.md` are deliberately excluded from the published
/// crate package (see `Cargo.toml`), so they are read at runtime and the
/// assertions that depend on them are skipped when the file is absent
/// (i.e. inside an unpacked `.crate` tarball).
fn read_optional(relative: &str) -> Option<String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(relative);
    std::fs::read_to_string(path).ok()
}

/// The local home path is assembled at runtime so that this test file does
/// not itself contain the literal it searches the repository for.
fn local_home_literal() -> String {
    let mut out = String::new();
    out.push('/');
    out.push_str("home");
    out.push('/');
    out.push_str("august");
    out
}

/// Collect every regular file below `root`, skipping build and dependency
/// directories that are not part of the published sources.
fn collect_files(root: &Path, files: &mut Vec<PathBuf>) {
    let mut pending: Vec<PathBuf> = vec![root.to_path_buf()];
    while let Some(dir) = pending.pop() {
        let entries = match std::fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(_) => continue,
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().into_owned();
            if matches!(name.as_str(), "target" | "node_modules" | ".git" | "models") {
                continue;
            }
            if path.is_dir() {
                pending.push(path);
            } else if path.is_file() {
                files.push(path);
            }
        }
    }
}

#[test]
fn license_declares_iso_change_date_and_apache_transition() {
    assert!(
        LICENSE.contains("Change Date:"),
        "LICENSE must declare a Change Date"
    );
    assert!(
        LICENSE.contains("2030-07-12"),
        "LICENSE must use the ISO change date 2030-07-12"
    );
    assert!(
        !LICENSE.contains("July 12, 2030"),
        "LICENSE must not use the ambiguous long-form change date"
    );
    assert!(
        LICENSE.contains("Change License:     Apache License, Version 2.0"),
        "LICENSE must transition to Apache-2.0 on the change date"
    );
}

#[test]
fn license_attribution_is_canonical() {
    assert!(
        LICENSE.contains(CANONICAL_LICENSOR),
        "LICENSE must attribute the canonical licensor"
    );
    assert!(
        LICENSE_MIT.contains("Benito August"),
        "LICENSE-MIT must name the copyright holder"
    );
    if let Some(mcp_license) = read_optional("mcp/LICENSE") {
        assert!(
            mcp_license.contains(CANONICAL_LICENSOR),
            "mcp/LICENSE must attribute the canonical licensor"
        );
    }
}

#[test]
fn every_license_copy_is_byte_identical() {
    let mcp_license = match read_optional("mcp/LICENSE") {
        Some(mcp_license) => mcp_license,
        None => return,
    };
    assert_eq!(
        LICENSE,
        mcp_license.as_str(),
        "mcp/LICENSE must stay byte-identical to the root LICENSE"
    );
}

#[test]
fn mit_license_has_no_unfilled_placeholder() {
    assert!(
        !LICENSE_MIT.contains("CONTRACT{HOLDER}"),
        "LICENSE-MIT must not contain the CONTRACT{{HOLDER}} placeholder"
    );
}

#[test]
fn notice_credits_the_key_dependencies() {
    let notice = match read_optional("NOTICE") {
        Some(notice) => notice,
        None => return,
    };
    for dependency in [
        "Redpanda",
        "rdkafka",
        "MinIO",
        "S3",
        "Polars",
        "Parquet",
        "Bloom",
        "bgustdown",
        "bgustscraper",
    ] {
        assert!(
            notice.contains(dependency),
            "NOTICE must credit `{dependency}` explicitly"
        );
    }
    assert!(
        notice.contains(CANONICAL_LICENSOR),
        "NOTICE must attribute the copyright holder"
    );
    assert!(
        notice.contains("services@bgustops.com"),
        "NOTICE must publish the licensor contact address"
    );
}

#[test]
fn commercial_license_states_terms_and_contact() {
    let commercial = match read_optional("COMMERCIAL_LICENSE.md") {
        Some(commercial) => commercial,
        None => return,
    };
    assert!(
        commercial.contains("https://bgustops.com"),
        "COMMERCIAL_LICENSE.md must point to the licensor website"
    );
    assert!(
        commercial.contains("services@bgustops.com"),
        "COMMERCIAL_LICENSE.md must publish the commercial contact address"
    );
    assert!(
        commercial.contains("2030-07-12"),
        "COMMERCIAL_LICENSE.md must reference the BSL change date"
    );
    assert!(
        commercial.contains("Use Limit"),
        "COMMERCIAL_LICENSE.md must reference the BSL-1.1 Use Limit"
    );
}

#[test]
fn credits_use_portable_links_only() {
    let credits = match read_optional("CREDITS.md") {
        Some(credits) => credits,
        None => return,
    };
    assert!(
        !credits.contains("file:///"),
        "CREDITS.md must not use absolute file:// links"
    );
    assert!(
        credits.contains("https://github.com/B-GUST/bgustdown"),
        "CREDITS.md must link bgustdown via GitHub"
    );
    assert!(
        credits.contains("https://github.com/B-GUST/bgustscraper"),
        "CREDITS.md must link bgustscraper via GitHub"
    );
    assert!(
        credits.contains("../bgustdown") && credits.contains("../bgustscraper"),
        "CREDITS.md must document the relative monorepo paths"
    );
    assert!(
        credits.contains("DOCX") && credits.contains("PDF"),
        "CREDITS.md must describe bgustdown as the office-document converter"
    );
}

#[test]
fn readme_states_bsl_and_links_legal_documents() {
    assert!(
        README.contains("Business Source License 1.1"),
        "README must state the BSL-1.1 license"
    );
    assert!(
        !README.contains("licencia MIT"),
        "README must not claim the project is MIT licensed"
    );
    for document in ["LICENSE", "NOTICE", "CREDITS.md", "COMMERCIAL_LICENSE.md"] {
        assert!(
            README.contains(document),
            "README must link the legal document `{document}`"
        );
    }
}

#[test]
fn cargo_manifest_keeps_the_bsl_license_file() {
    assert!(
        CARGO_TOML.contains("license-file = \"LICENSE\""),
        "Cargo.toml must ship the BSL text through license-file"
    );
    assert!(
        !CARGO_TOML.contains("AGPL"),
        "Cargo.toml must not migrate the public crate away from BSL-1.1"
    );
}

#[test]
fn repository_contains_no_machine_local_absolute_paths() {
    let needle = local_home_literal().into_bytes();
    let mut files: Vec<PathBuf> = Vec::new();
    collect_files(Path::new(env!("CARGO_MANIFEST_DIR")), &mut files);

    let mut offenders: Vec<String> = Vec::new();
    for file in &files {
        let size = match std::fs::metadata(file) {
            Ok(meta) => meta.len(),
            Err(_) => continue,
        };
        if size > 4 * 1024 * 1024 {
            continue;
        }
        let bytes = match std::fs::read(file) {
            Ok(bytes) => bytes,
            Err(_) => continue,
        };
        if bytes.windows(needle.len()).any(|w| w == needle.as_slice()) {
            offenders.push(file.display().to_string());
        }
    }

    assert!(
        offenders.is_empty(),
        "repository files contain machine-local absolute paths: {offenders:?}"
    );
}
