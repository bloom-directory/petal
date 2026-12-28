//! Canonical contract identifiers and WIT sources for Bloom Petals.

use sha2::{Digest, Sha256};
use std::fs;
use std::io;
use std::path::Path;

pub const ROUTE_PACKAGE: &str = "bloom:route@0.1.0";
pub const ROUTE_WORLD: &str = "route-file";
pub const SIGNING_INTERFACE: &str = "bloom:sign/signing@0.2.0";
pub const KEY_DERIVE_INTERFACE: &str = "bloom:key/derive@0.1.0";
pub const TX_OUTBOX_INTERFACE: &str = "bloom:tx/outbox@0.2.0";
pub const PACKAGE_SCHEMA: &str = "bloom.petal.package.v1";
pub const ROUTE_INDEX_SCHEMA: &str = "bloom.petal.route-index.v1";
pub const BUILD_MANIFEST_SCHEMA: &str = "bloom.petal.build-manifest.v1";
pub const PACKAGE_DIGEST_PREFIX: &[u8] = b"bloom.petal.package.v1\0";

/// The `wasm-tools` release this repository builds and checks components with,
/// from `[workspace.metadata.tools]`.
pub const WASM_TOOLS_VERSION: &str = "1.249.0";

/// The reserved route captures for a wallet-scoped route. Bloom only grants a
/// Petal wallet authority on a route that declares these two adjacently, so the
/// names are part of the contract rather than a convention. They were spelled
/// as bare literals in the SDK, the builder and nine sites in Bloom's router
/// before living here.
pub const WALLET_CAPTURE: &str = "[wallet]";
pub const ACCOUNT_INDEX_CAPTURE: &str = "[index]";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HostInterface {
    RouteTypes,
    HttpFetch,
    StoreKv,
    KeyDerive,
    SignSigning,
    TxOutbox,
    ChainRead,
    VfsReadwrite,
    EnvRuntime,
}

impl HostInterface {
    pub const fn capabilities(self) -> &'static [&'static str] {
        match self {
            Self::RouteTypes | Self::EnvRuntime => &[],
            Self::HttpFetch => &["bloom:http"],
            Self::StoreKv => &["bloom:store"],
            Self::KeyDerive => &["bloom:key.derive"],
            Self::SignSigning => &["bloom:sign"],
            Self::TxOutbox => &["bloom:tx.outbox"],
            Self::ChainRead => &["bloom:chain"],
            Self::VfsReadwrite => &["bloom:vfs.read", "bloom:vfs.write"],
        }
    }
}

pub const WIT_FILES: &[(&str, &[u8])] = &[
    ("route.wit", include_bytes!("../wit/route/route.wit")),
    (
        "deps/chain/chain.wit",
        include_bytes!("../wit/route/deps/chain/chain.wit"),
    ),
    (
        "deps/env/env.wit",
        include_bytes!("../wit/route/deps/env/env.wit"),
    ),
    (
        "deps/http/http.wit",
        include_bytes!("../wit/route/deps/http/http.wit"),
    ),
    (
        "deps/key/key.wit",
        include_bytes!("../wit/route/deps/key/key.wit"),
    ),
    (
        "deps/sign-v0.2/sign.wit",
        include_bytes!("../wit/route/deps/sign-v0.2/sign.wit"),
    ),
    (
        "deps/store/store.wit",
        include_bytes!("../wit/route/deps/store/store.wit"),
    ),
    (
        "deps/tx/outbox.wit",
        include_bytes!("../wit/route/deps/tx/outbox.wit"),
    ),
    (
        "deps/vfs/vfs.wit",
        include_bytes!("../wit/route/deps/vfs/vfs.wit"),
    ),
];

pub const RUST_TEMPLATE_FILES: &[(&str, &str)] = &[
    (
        "petal.toml",
        include_str!("../templates/rust-route-petal/petal.toml"),
    ),
    (
        "petal-build.toml",
        include_str!("../templates/rust-route-petal/petal-build.toml"),
    ),
    (
        "README.md",
        include_str!("../templates/rust-route-petal/README.md"),
    ),
    (
        "AGENTS.md",
        include_str!("../templates/rust-route-petal/AGENTS.md"),
    ),
    (
        "route/Cargo.toml",
        include_str!("../templates/rust-route-petal/route/Cargo.toml.template"),
    ),
    (
        "route/src/lib.rs",
        include_str!("../templates/rust-route-petal/route/src/lib.rs"),
    ),
    (
        "route/files/$index.rs",
        include_str!("../templates/rust-route-petal/route/files/$index.rs"),
    ),
    (
        "route/files/status.json.rs",
        include_str!("../templates/rust-route-petal/route/files/status.json.rs"),
    ),
    (
        "route/files/account/$index.rs",
        include_str!("../templates/rust-route-petal/route/files/account/$index.rs"),
    ),
    (
        "route/files/account/[wallet]/$index.rs",
        include_str!("../templates/rust-route-petal/route/files/account/[wallet]/$index.rs"),
    ),
    (
        "route/files/account/[wallet]/[index]/$index.rs",
        include_str!(
            "../templates/rust-route-petal/route/files/account/[wallet]/[index]/$index.rs"
        ),
    ),
    (
        "route/files/account/[wallet]/[index]/address.json.rs",
        include_str!(
            "../templates/rust-route-petal/route/files/account/[wallet]/[index]/address.json.rs"
        ),
    ),
    (
        "scripts/check-route-architecture.sh",
        include_str!("../templates/rust-route-petal/scripts/check-route-architecture.sh"),
    ),
    (
        "scripts/petal.sh",
        include_str!("../templates/rust-route-petal/scripts/petal.sh"),
    ),
    (
        "scripts/build.sh",
        include_str!("../templates/rust-route-petal/scripts/build.sh"),
    ),
    // Kept without the leading dot in this repository, so neither Git nor
    // GitHub applies them here.
    (
        ".gitignore",
        include_str!("../templates/rust-route-petal/gitignore"),
    ),
    (
        ".github/workflows/ci.yml",
        include_str!("../templates/rust-route-petal/github/workflows/ci.yml"),
    ),
    (
        ".github/workflows/release.yml",
        include_str!("../templates/rust-route-petal/github/workflows/release.yml"),
    ),
];

/// The Petal development skill, shipped with the contract so the version a
/// host serves is the version of the contract it runs. It is documentation:
/// it is not part of [`wit_digest`].
pub const PETAL_DEVELOPMENT_SKILL: &str =
    include_str!("../skills/bloom-petal-development/SKILL.md");

/// Where `petal new` writes [`PETAL_DEVELOPMENT_SKILL`], relative to the Petal
/// root, and where `petal package` takes it from. The Agent Skills format
/// names a skill's directory after the skill.
pub const PETAL_DEVELOPMENT_SKILL_PATH: &str = ".agents/skills/bloom-petal-development/SKILL.md";

pub fn wit_digest() -> String {
    let mut hasher = Sha256::new();
    for (path, bytes) in WIT_FILES {
        hasher.update((path.len() as u64).to_le_bytes());
        hasher.update(path.as_bytes());
        hasher.update((bytes.len() as u64).to_le_bytes());
        hasher.update(bytes);
    }
    hex::encode(hasher.finalize())
}

pub fn write_wit_tree(destination: impl AsRef<Path>) -> io::Result<()> {
    let destination = destination.as_ref();
    for (relative, bytes) in WIT_FILES {
        let path = destination.join(relative);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, bytes)?;
    }
    Ok(())
}

pub fn host_interface(import: &str) -> Option<HostInterface> {
    match import {
        "bloom:route/types@0.1.0" => Some(HostInterface::RouteTypes),
        "bloom:http/fetch@0.1.0" => Some(HostInterface::HttpFetch),
        "bloom:store/kv@0.1.0" => Some(HostInterface::StoreKv),
        KEY_DERIVE_INTERFACE => Some(HostInterface::KeyDerive),
        SIGNING_INTERFACE => Some(HostInterface::SignSigning),
        TX_OUTBOX_INTERFACE => Some(HostInterface::TxOutbox),
        "bloom:chain/read@0.1.0" => Some(HostInterface::ChainRead),
        "bloom:vfs/readwrite@0.1.0" => Some(HostInterface::VfsReadwrite),
        "bloom:env/runtime@0.1.0" => Some(HostInterface::EnvRuntime),
        _ => None,
    }
}

pub fn capabilities_for_import(import: &str) -> Option<&'static [&'static str]> {
    host_interface(import).map(HostInterface::capabilities)
}

pub fn capability_for_import(import: &str) -> Option<&'static str> {
    capabilities_for_import(import).and_then(|caps| caps.first().copied())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wit_digest_is_stable_and_complete() {
        assert_eq!(wit_digest().len(), 64);
        assert_eq!(WIT_FILES.len(), 9);
        assert!(WIT_FILES.iter().all(|(_, bytes)| !bytes.is_empty()));
    }

    #[test]
    fn wasm_tools_version_is_the_workspace_pin() {
        let manifest = include_str!("../Cargo.toml");
        let pin = format!("wasm-tools = \"={WASM_TOOLS_VERSION}\"");
        assert!(
            manifest.lines().any(|line| line.trim() == pin),
            "Cargo.toml [workspace.metadata.tools] must pin {pin}"
        );
    }

    #[test]
    fn embeds_the_petal_development_skill() {
        assert!(PETAL_DEVELOPMENT_SKILL.starts_with("---\nname: bloom-petal-development\n"));
        assert!(PETAL_DEVELOPMENT_SKILL.contains("\n## Run it in Bloom\n"));
        assert!(PETAL_DEVELOPMENT_SKILL.contains("\n## Troubleshoot a bare `permission denied`\n"));
        assert!(PETAL_DEVELOPMENT_SKILL.ends_with('\n'));
    }

    /// The Agent Skills spec requires `name` and `description` and allows only
    /// these top-level frontmatter fields; anything else, such as a version,
    /// belongs under `metadata`.
    #[test]
    fn skill_frontmatter_uses_only_spec_fields() {
        const ALLOWED: &[&str] = &[
            "name",
            "description",
            "license",
            "compatibility",
            "metadata",
            "allowed-tools",
        ];
        let frontmatter = PETAL_DEVELOPMENT_SKILL
            .strip_prefix("---\n")
            .and_then(|rest| rest.split_once("\n---\n"))
            .map(|(frontmatter, _)| frontmatter)
            .expect("skill starts with a frontmatter block");
        let mut keys = Vec::new();
        for line in frontmatter.lines() {
            if line.starts_with([' ', '\t']) || line.is_empty() {
                continue;
            }
            let key = line.split_once(':').map_or(line, |(key, _)| key);
            assert!(ALLOWED.contains(&key), "top-level frontmatter field {key}");
            keys.push(key);
        }
        for required in ["name", "description"] {
            assert!(keys.contains(&required), "frontmatter lacks {required}");
        }
    }

    /// A release bumps the skill's version with the workspace's, so a host
    /// serves a skill that names the release it came from.
    #[test]
    fn skill_version_is_the_workspace_version() {
        let version = env!("CARGO_PKG_VERSION");
        let frontmatter = PETAL_DEVELOPMENT_SKILL
            .strip_prefix("---\n")
            .and_then(|rest| rest.split_once("\n---\n"))
            .map(|(frontmatter, _)| frontmatter)
            .expect("skill starts with a frontmatter block");
        let line = format!("  version: \"{version}\"");
        assert!(
            frontmatter.lines().any(|candidate| candidate == line),
            "the skill's metadata.version must be {version}"
        );
    }

    #[test]
    fn writes_the_embedded_tree() {
        let tmp = tempfile::tempdir().unwrap();
        write_wit_tree(tmp.path()).unwrap();
        for (path, bytes) in WIT_FILES {
            assert_eq!(fs::read(tmp.path().join(path)).unwrap(), *bytes);
        }
    }

    #[test]
    fn maps_contract_imports_to_capabilities() {
        assert_eq!(capability_for_import(SIGNING_INTERFACE), Some("bloom:sign"));
        assert_eq!(
            capability_for_import(KEY_DERIVE_INTERFACE),
            Some("bloom:key.derive")
        );
        assert_eq!(
            capability_for_import(TX_OUTBOX_INTERFACE),
            Some("bloom:tx.outbox")
        );
        assert_eq!(host_interface("bloom:tx/outbox@0.1.0"), None);
        assert_eq!(capability_for_import("bloom:tx/outbox@0.1.0"), None);
        assert_eq!(capability_for_import("bloom:env/runtime@0.1.0"), None);
        assert_eq!(
            capabilities_for_import("bloom:vfs/readwrite@0.1.0"),
            Some(&["bloom:vfs.read", "bloom:vfs.write"][..])
        );
        assert_eq!(host_interface("bloom:sign/signing@9.9.9"), None);
        assert_eq!(capability_for_import("unknown:host/api@1.0.0"), None);
    }

    #[test]
    fn signing_contract_exposes_payload_batches_without_browser_launch_secrets() {
        let signing = WIT_FILES
            .iter()
            .find_map(|(path, bytes)| path.ends_with("sign.wit").then_some(*bytes))
            .expect("signing WIT");
        let signing = std::str::from_utf8(signing).expect("signing WIT is UTF-8");
        assert!(signing.contains("sign-payload-batch"));
        assert!(signing.contains("payloads: list<payload-sign-item>"));
        assert!(signing.contains("approval-hint: option<string>"));
        assert!(signing.contains("key-ref-jcs: option<list<u8>>"));
        assert!(!signing.contains("ceremony-url"));
    }

    #[test]
    fn outbox_contract_never_exposes_owner_ceremony_urls() {
        let outbox = WIT_FILES
            .iter()
            .find_map(|(path, bytes)| path.ends_with("outbox.wit").then_some(*bytes))
            .expect("outbox WIT");
        let outbox = std::str::from_utf8(outbox).expect("outbox WIT is UTF-8");
        assert!(outbox.starts_with("package bloom:tx@0.2.0;\n"));
        assert!(outbox.contains("action-id: string"));
        assert!(outbox.contains("expires-ms: u64"));
        assert!(!outbox.contains("ceremony-url"));
    }

    const FROZEN_WIT_SHAPES: &[(&str, &str, &str)] = &[
        (
            "route.wit",
            "package bloom:route@0.1.0;",
            "190c847368aadeb239476ed527e656273d4aba3080750c41d0767393c59f1e7b",
        ),
        (
            "deps/chain/chain.wit",
            "package bloom:chain@0.1.0;",
            "94060f9f1b50cea0f49a4ef43d34d8e41dd8bb2d552934c0a50c62b78df3dcf8",
        ),
        (
            "deps/env/env.wit",
            "package bloom:env@0.1.0;",
            "e6e30d89abd671ef963504123b602c85d0cc7a15da15be9c67b5ae2087b28758",
        ),
        (
            "deps/http/http.wit",
            "package bloom:http@0.1.0;",
            "5ab98cc3c40281306e1d6f252a21e2ba870171afce527fb5e2d89f7c14b53429",
        ),
        (
            "deps/key/key.wit",
            "package bloom:key@0.1.0;",
            "4228cc969e09fdf4bfb7dc7c1b4a94334fe256ec218e4bd9e3323cd6169aec02",
        ),
        (
            "deps/sign-v0.2/sign.wit",
            "package bloom:sign@0.2.0;",
            "c1fc1c684443c5274ab2161e32c56bff80f78ec8133791436accba65192079ec",
        ),
        (
            "deps/store/store.wit",
            "package bloom:store@0.1.0;",
            "763dd14c8c540f3a9c6ec57d5d425de324718da7f56aabf9f761fab84fb688ff",
        ),
        (
            "deps/tx/outbox.wit",
            "package bloom:tx@0.2.0;",
            "e653d4e7d147aaa1a3c2a5e219815f23dd342048ec922cad39c31e8dbe21c1e5",
        ),
        (
            "deps/vfs/vfs.wit",
            "package bloom:vfs@0.1.0;",
            "26ba3e20b8d2f235aeb5817730eab944de2f6589e6f2e7a1a0273be7c7a6abab",
        ),
    ];

    fn verify_frozen_wit_file(
        path: &str,
        bytes: &[u8],
        expected_package: &str,
        expected_sha256: &str,
    ) -> Result<(), String> {
        let text = std::str::from_utf8(bytes)
            .map_err(|err| format!("{path}: WIT file is not valid UTF-8: {err}"))?;
        let first_line = text.lines().next().unwrap_or("");
        if first_line != expected_package {
            return Err(format!(
                "{path}: expected package header {expected_package:?}, got {first_line:?}"
            ));
        }
        let actual_sha256 = hex::encode(Sha256::digest(bytes));
        if actual_sha256 != expected_sha256 {
            return Err(format!(
                "{path} ({expected_package}) changed shape without bumping its WIT version: \
                 expected sha256 {expected_sha256}, got {actual_sha256}"
            ));
        }
        Ok(())
    }

    #[test]
    fn released_wit_files_are_frozen_by_version_and_digest() {
        assert_eq!(
            WIT_FILES.len(),
            FROZEN_WIT_SHAPES.len(),
            "every WIT file in WIT_FILES must have a frozen entry in FROZEN_WIT_SHAPES"
        );
        for ((path, bytes), (frozen_path, expected_package, expected_sha256)) in
            WIT_FILES.iter().zip(FROZEN_WIT_SHAPES.iter())
        {
            assert_eq!(path, frozen_path);
            verify_frozen_wit_file(path, bytes, expected_package, expected_sha256).unwrap();
        }

        // Proves that modifying a released WIT file without changing its package
        // version is caught by the freeze check.
        let (outbox_path, outbox_bytes) = WIT_FILES
            .iter()
            .find(|(path, _)| *path == "deps/tx/outbox.wit")
            .expect("outbox WIT");
        let (_, expected_pkg, expected_hash) = FROZEN_WIT_SHAPES
            .iter()
            .find(|(path, _, _)| *path == "deps/tx/outbox.wit")
            .expect("frozen outbox WIT");
        let mut mutated = outbox_bytes.to_vec();
        mutated.extend_from_slice(b"\n// unversioned shape edit\n");
        let err =
            verify_frozen_wit_file(outbox_path, &mutated, expected_pkg, expected_hash).unwrap_err();
        assert!(
            err.contains("changed shape without bumping its WIT version"),
            "{err}"
        );
    }
}
