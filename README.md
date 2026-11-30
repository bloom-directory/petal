# Bloom Petal

This repository is the release authority for the Bloom Petal component
contract, Rust SDK, route builder, CLI, templates, and conformance fixtures.

The route contract is `bloom:route@0.1.0`. Its canonical WIT is under
`wit/route/`; custody-aware Petals use `bloom:key/derive@0.1.0` and
payload-bearing `bloom:sign/signing@0.2.0`, including atomic ordered batches.

## Workspace

- `bloom-petal-contract` embeds the canonical WIT and exposes contract IDs,
  capability mappings, and a deterministic WIT digest.
- `bloom-petal-sdk` is imported as the Rust crate `petal` by route components.
- `bloom-petal-builder` discovers route files and builds deterministic WebAssembly
  components.
- `bloom-petal-cli` provides `petal build`, `petal check`, `petal package`,
  `petal inspect`, `petal new` and `petal skill`.

## Start a Petal

The SDK, builder and CLI are released together as `vX.Y.Z` tags of this
repository; they are not on crates.io yet. Install the CLI of a release, with
Rust's WebAssembly target, and scaffold:

```sh
rustup target add wasm32-unknown-unknown
cargo install --locked --git https://github.com/bloom-directory/petal --tag v<version> bloom-petal-cli
petal new my-petal ./my-petal
cd my-petal
cargo test --manifest-path route/Cargo.toml
scripts/build.sh
```

The scaffold is a working Petal: a health route and an account route that
reads each Bloom account's own address, with a test, the route architecture
check, CI, a release workflow and the development skill for your coding
agent. Its `route/Cargo.toml` pins the SDK to the tag of the CLI that made it,
and that tag is the only version it names:

- `scripts/petal.sh` runs the `petal` CLI of the SDK commit in
  `route/Cargo.lock`, installing it and the `wasm-tools` it builds with under
  `~/.cache/bloom-petal` on first use, once the tag names that commit. For a
  commit pin, the commit must be on this repository's `master` or a release
  tag. The build script, CI and release workflow use it.
- `petal build`, `check` and `package` refuse a Petal whose lockfile resolves
  the SDK at another version than the CLI's, and print the command that
  installs the right one.

To upgrade, change the tag and refresh the lockfile and the skill:

```sh
cargo update --manifest-path route/Cargo.toml -p bloom-petal-sdk
scripts/petal.sh skill --root .
```

### Until 0.2.0 is tagged

Version 0.2.0 is on `master` and has no tag yet, so the commands above cannot
find `v0.2.0`. Until the tag exists, use a `master` commit in its place:

1. Find the commit, and install the CLI from it:

   ```sh
   git ls-remote https://github.com/bloom-directory/petal refs/heads/master
   cargo install --locked --git https://github.com/bloom-directory/petal --rev <commit> bloom-petal-cli
   ```

2. After `petal new`, replace `tag = "v0.2.0"` in `route/Cargo.toml` with
   `rev = "<commit>"`, all 40 characters, and `@v0.2.0` in
   `.github/workflows/release.yml` with `@<commit>`.

The rest works as described above. To move to a later commit, change both and
run the upgrade commands. When the tag exists, change both back to it.

A packaged Bloom builds, installs and runs any Petal, but signs and derives
keys only for the Petals its installer catalogs.

## Development

With Rust, the `wasm32-unknown-unknown` target, and jq installed:

```sh
scripts/install-tools.sh
scripts/check.sh
cargo run -p bloom-petal-cli -- inspect
```

The installer reads the `wasm-tools` pin from `[workspace.metadata.tools]` in
`Cargo.toml` and matches `wit-bindgen-cli` to the workspace `wit-bindgen`
dependency. It installs with `--locked` and verifies the executables on `PATH`.
Use `scripts/install-tools.sh --wasm-tools-only` when bindings are not needed.
Update the `wasm-tools` pin manually when upgrading it; Dependabot does not
track workspace metadata.

Regenerate the committed Rust bindings after changing WIT or `wit-bindgen`:

```sh
scripts/install-tools.sh
scripts/generate-bindings.sh
```

The generated SDK bindings are derived output. `wit/route` is the only
authoritative WIT tree.

Read the contract and WIT digest from `petal inspect` using the pinned tooling.
Release provenance and checksums must describe the WIT shipped with that release;
a copied digest in authoring documentation is not a compatibility oracle.

## Host error detail

Host calls return the same `SdkError::Host(status)` with or without the
`host-error-detail` feature, and `message()` is unchanged, so existing matches
keep working when the feature is enabled anywhere in the build. Classification
is the same as in earlier releases.

With the feature, `petal::sdk::last_host_reason()` returns the host's
explanation of the latest SDK host call, when that call failed with a host
message of the form `denied: <reason>`, `permission denied: <reason>`,
`not found: <reason>` or `invalid: <reason>`. The status is the error's
classification, which reads the whole message and can differ from the label:
a `denied:` message whose text contains `not found` is `NotFound`. To react to
a specific refusal, match the code in the reason, such as
`APPROVAL_NOT_FOUND`, not the status. Machine reports that code with messages
such as `denied: APPROVAL_NOT_FOUND: approval does not exist`, which are
`Denied`. The reason belongs to that call, not to the error value: every host
call replaces it, and a success or an error the SDK builds itself clears it.
Read it right after the failing call. No WIT change is required.
`petal::sdk::describe_error(&err)` gives the error's message followed by that
reason, such as `invalid: <reason>` rather than `invalid`, and is `message()`
without the feature.

Detail is limited to 512 Unicode characters; control, bidi-control and
zero-width characters become spaces and a truncated explanation ends with `…`.
Hosts must supply caller-safe messages; length limits cannot redact unknown
credentials. Machine keeps secrets in request URLs out of HTTP errors from
[Bloom #364](https://github.com/bloom-directory/bloom/pull/364), released in
Bloom v0.4.2. A Petal that makes HTTP requests should enable the feature only
against that release or later.

For the transport regression, run
`sh scripts/check-component-errors.sh "$MACHINE_CHECKOUT"` against a committed
Machine checkout. It builds the opted-in conformance component and checks two
distinct synthetic refusals through the actual Machine VM. It grants no signing
authority. The existing CI workflow exposes this check through manual dispatch
with one full `machine_ref`; ordinary CI also builds the opted-in component.

Current Machine converts a route's -2 response to message-less PermissionDenied,
so an agent using IPC still sees only "permission denied". The address helper
and conformance fixture use -2 for denials; VM-level evidence does not prove
IPC propagation. Machine's owner must confirm which exact-signing explanations
are safe to expose before a consumer routes them through another error code.

## Message review

A payload whose first byte is `0x19`, signed with
`secp256k1-keccak256-recoverable`, is an EIP-712 typed-data or EIP-191
personal message. From Bloom's v0.5.0 release set (Bloom #224, Broker #103),
Machine signs one only with a `bloom.message.review.v1` envelope as the sign
request's `action`, on the exact single-payload path. Broker rebuilds the
preimage from the envelope, refuses it unless its SHA-256 and Keccak hashes
match the payload, and shows the owner every typed field. Machine refuses a
message in a batch, except under Polymarket's own operation classes, and Safe
confirmations carry Safe's own envelope instead.

`petal::MessageReview::eip712(typed_data)` and
`petal::MessageReview::personal(text)` build the envelope and check it
against Broker's limits: its size, its nesting, recursive or oversized types,
the number of values it shows the owner, and message fields the type does not
declare. `sdk::sign_payload` refuses a message without one before calling
Bloom, with an error that names `MessageReview`, instead of Machine's bare
`invalid`. The SDK has no EIP-712 encoder or Keccak, so it checks neither
that each value fits its type nor that the typed data hashes to the payload:
test that with the Petal's EIP-712 library.

`personal(text)` takes the exact signed text. The envelope carries text, so
Bloom signs only a UTF-8 personal message; when a dapp passes `personal_sign`
a `0x`-prefixed hex string, decode it and pass the text.

## Pinning the SDK

A Petal pins the SDK in the route crate's Cargo dependencies, including renamed
or workspace-inherited dependencies. Generated components use that same source
and feature selection. `[sdk]` in `petal-build.toml` is optional transitional
validation: remove it, or keep it equal to the route dependency.

The route SDK must be an exact pin:

- a release `tag` such as `"v0.2.0"`, which the lockfile pins to the commit
  it named, as `petal new` writes:
  ```toml
  petal = { package = "bloom-petal-sdk", git = "https://github.com/bloom-directory/petal", tag = "v0.2.0" }
  ```
  GitHub serves a commit from any fork of this repository at its URL, so the
  lockfile alone does not prove the commit is the tag's. The scaffold's
  `scripts/petal.sh` and the release workflow check it before they install a
  CLI from that commit;
- a git `rev` that is a full 40-character commit. The scaffold's
  `scripts/petal.sh` and the release workflow take it only if it is on this
  repository's `master` or a release tag;
- a version requirement such as `=0.2.0`, once the SDK is on a registry;
- or a local `path`.

A branch, or a tag that is not `v` and a semantic version, is refused. Then
`petal build`, `petal check` and `petal package` refuse a Petal when:

- any SDK dependency of the route crate, in any dependency table or inherited
  from its workspace, differs from the route SDK pin, or `[sdk]` is set and
  differs from it;
- for a git pin, another crate from the SDK's repository, such as
  `bloom-petal-contract`, is pinned at a different revision, in the route crate
  or in `[dependencies]` of `petal-build.toml`;
- the lockfile resolves any of them from another source or revision, or
  records more than one commit for the SDK's repository, whose crates Cargo
  builds from a single commit;
- the route crate makes the SDK optional, directly or on an entry that
  inherits it, since generated components always enable it;
- the route crate or its workspace overrides any crate with `[patch]` or
  `[replace]`, which generated route components ignore;
- the lockfile records a `[replace]` of any crate, for the same reason.

The component build starts from the route workspace's committed lockfile and
resolves wrapper packages without accepting dependency graph changes. The
route workspace is the one Cargo finds for the route crate, which in a monorepo
can sit above the Petal root. Missing locked sources may be fetched; provision
them first to use Cargo's offline mode. Declare any additional wrapper
dependencies in the route workspace so route tests and generated components
exercise the same graph.

To upgrade, change the route SDK pin (and any remaining transitional pins),
then refresh the lockfile:

```sh
cargo update --manifest-path route/Cargo.toml -p bloom-petal-sdk
```

A local checkout can still be tested through a `[patch]` in
`.cargo/config.toml`, as this repository's consumer CI does. Cargo reads that
file from the directory `petal` runs in, not from `--root`, so run `petal`
from the Petal root for the patch, or any rustflags there, to apply. The pin
check accepts a lockfile that resolves the SDK to a local path only while
Cargo, run from that same directory, resolves the SDK to a local path, as such
a patch does wherever its config sets it, including through `include`, a
parent directory or Cargo home.

`PETAL_REQUIRE_LOCKED_SOURCES=1`, which the release workflow sets, refuses
that exception. It also refuses any Cargo config in the directory `petal`
runs in or its parents, apart from Cargo home's own: a committed config can
move a package, wrap or replace rustc, or change the linker, flags or
environment, and the lockfile shows none of it. For the same reason it
refuses a `rust-toolchain` file there that names a toolchain by path; a
channel is accepted. The component build then checks Cargo's metadata as
well. It may use only the generated wrappers, the lockfile's path packages
from the directories the route workspace declares, and the packages the
lockfile takes from git or a registry, read from the folder Cargo keeps for
that source in Cargo home. Cargo home itself is trusted, but a `paths`
override, or a source replacement such as a vendored directory, is refused
there. The release workflow runs no code from the Petal where it builds or
runs the CLI that packages it: it runs the Petal's build command in a job
of its own, and packages in a fresh job that builds the CLI before checking
out the Petal. The build command must run `petal build` without changing
Cargo's environment, since `petal package --no-build` cannot tell how the
components it packages were built.

The CLI must be the SDK's version: `petal build`, `check` and `package`
refuse a lockfile that resolves the SDK at another version, and say how to
install the matching CLI. The scaffold's scripts and the reusable release
workflow take the CLI from the SDK commit in the lockfile, so a Petal that
uses them pins nothing else. A Petal's own install scripts and an explicit
`petal-tooling-ref` are not checked against the commit; keep them equal or
remove them.

## Releasing the SDK

The workspace version is the release: bump it in `Cargo.toml`, merge, then
tag that commit `v<version>`. The release workflow refuses a tag that does not
match the version, because `petal new` writes `v<CLI version>`. A released tag
is immutable: Petal lockfiles record the commit it named, and Petals' release
workflows may reference it. Protect `v*` tags against updates and deletion
with a repository ruleset.

Version 0.2.0 is on `master` without a tag while Petals move to it by commit.
Until it is tagged, every `master` commit at 0.2.0 passes the CLI's version
check as the same SDK. Tag a commit at 0.2.0, then move `master` to the next
version in the next commit.

## Packaging a Petal

Build current route sources and create a platform-neutral runtime archive:

```sh
petal package \
  --root . \
  --out dist/example-v0.1.0.petal.tar.gz
```

`petal package` rebuilds current sources and checks every generated component
before writing the archive. It cannot silently package an older build. A
rebuild sees only the current environment, so a Petal whose build command
supplies compile-time values, such as a key read with `option_env!`, runs that
command and then `petal package --no-build`, which checks the components it
produced and packages them as they are. The release workflow does this. It
refuses a component with no route controller, but cannot tell that sources
changed after the build, so run it straight after the build command. Machine
composition and installation still apply the host's authoritative checks. The
archive uses sorted strict ustar entries, normalized ownership, permissions and
timestamps, and a gzip header with a zero timestamp. Repeating the command over
the same clean package tree produces identical bytes. It refuses to overwrite
an existing output. It includes `petal.toml`, `README.md`, `AGENTS.md` and
the runtime tree `petal/<name>/`. When present, it also includes the pinned
development skill that `petal new` writes to
`.agents/skills/bloom-petal-development/SKILL.md`, and the optional
`components/`, `modules/` and `wit/` directories of Bloom's package format;
route sidecars compose from `components/` and `modules/`. Each is taken only
under exactly that name and must be a directory, and links and other
non-regular files are refused.
Bloom refuses any other entry under `petal/`, such as a `.DS_Store`, so the
archive leaves it out. An archive is never packaged, and the output may not be
written inside a packaged tree. The configured output must be `petal/<name>`.
Unrelated development files do not change runtime identity; code, capabilities
and runtime documents do. This deliberately changes older source-tree package
hashes: publish a new immutable package and preserve its predecessor lineage.
Machine assigns a separate final identity when composing the installed package.

Component builds remap the checkout, Cargo home and Rust toolchain source
paths, omit symbol names and use one codegen unit at compile time. Multiple
units produced path-dependent empty-function ordering on Rust 1.99.1 even after
remapping. Cargo also hashes a path package's location into its symbol
names, as an absolute path unless the package is inside the workspace, and
those names order some functions. The generated workspace therefore reaches
the checkout through a link, `target/petal-routes/workspace/source`, so the
route crate and its path dependencies are inside it. Two different checkout
directories with identical compiler and locked inputs then produce the same
components. Without Unix links, path packages are reached directly and
components can differ between checkouts. The link points at the deepest
directory holding the Petal and the path dependencies it builds with, so a
path dependency outside the Petal makes the directory names below that point
part of the components. The builder passes its
release profile on the Cargo command line and sets `CARGO_INCREMENTAL=0`,
which override `[profile.release]` and `build.incremental` in Cargo config
and `CARGO_PROFILE_RELEASE_*` variables; a per-package override, such as
`[profile.release.package."*"]`, still applies to the packages it names.

Each build moves the output it replaces to
`target/petal-routes/staging/<name>-<process>-<time>.previous` rather than
deleting it outright. It then removes that copy when it holds exactly the
components an earlier build, for any Petal name, recorded writing to that
output, since such a copy holds only builder output. The builder records each
output's components under `target/petal-routes/reports/` and also checks
`target/petal-routes/build-report.json`, which describes the latest build and
which older builders also write. Finder's `.DS_Store` goes with the copy.
Otherwise, for example when the copy holds a file the builder did not write,
a component changed since, or a link, the builder keeps it there and says so;
delete it when you no longer need it. A build that stops with an error removes
what it staged; one that is killed can leave its directory under
`target/petal-routes/staging/`.

The builder adds its flags to `CARGO_BUILD_RUSTFLAGS`, after any value set
there, and Cargo appends that to the configured `build.rustflags`. When a
remapped path contains whitespace, the flags go in a `--config` array
instead, which Cargo cannot merge into a string `build.rustflags` from Cargo
config; the build then stops before compiling and says to set it as an array
or build from paths without whitespace. With
`RUSTFLAGS` or `CARGO_ENCODED_RUSTFLAGS` set, Cargo ignores configured
rustflags and the builder adds its flags to `CARGO_ENCODED_RUSTFLAGS`.
Otherwise explicit target-specific Cargo rustflags keep their normal
precedence, which drops these flags; include equivalent path remapping if you
set them. Other paths, such as a path dependency on a local SDK checkout, are
not remapped.

Petal repositories should publish with the reusable workflow documented in
[`docs/releasing-petals.md`](docs/releasing-petals.md). The Petal repository
owns its release assets; Bloom only downloads and verifies them during setup.

## Distribution

The Rust packages are not on crates.io yet: Petals take the SDK from a
release tag of this repository. crates.io is the intended terminal channel
(ADR 0001), at coordinated exact versions. GitHub Releases carry the WIT
archive, contract provenance, the Petal development skill, checksums and the
source archive.

`scripts/release-check.sh` runs the release gates and assembles the canonical
WIT archive, contract provenance, the Petal development skill, and SHA-256
checksums under `dist/`. Assembling them needs git 2.40 or later, for
`git archive --mtime`. A pushed version tag publishes those artifacts through
GitHub Releases. Once the packages go to crates.io, they publish in
dependency order: contract, SDK, builder, CLI.

### Economic effects for reusable signing

`petal::effects::Effects` builds the existing effects-v1 signing claim from the
exact ordered payloads, trusted route context and typed raw-token debits,
destinations and fees. For example:

```rust,ignore
let effects = petal::effects::Effects::new(
    "evm-137",
    petal::effects::PermissionEffect::None,
).with_debits(vec![petal::effects::Debit {
    asset: petal::effects::Asset {
        chain: "evm-137".into(),
        asset: collateral_contract.into(),
    },
    amount: gross_signed_debit.to_string(),
}]);
let claim = effects.batch_claim(ctx, operation_class, crypto_suite, &payloads)?;
```

The protocol adapter derives these facts from the prepared signing bytes. The
builder provides canonical serialization and stable payload/route bindings; it
is not a verifier or an authorization. Machine binds the real spending account,
and Broker independently checks the supported protocol and reviewed allowance.
Unverified formats and continuing permissions retain their existing approval
requirements. Use `RequiresSeparateApproval` for credential creation, token
allowances, delegation or other changes that authorize later actions.

Keep approval state, deduplication, ambiguous-signature recovery and accounting
in Machine/Broker/Signer. Petal-side hints remain advisory and must never replace
those authorities. The route WIT and signing request ABI are unchanged.

### Prepared signing contract

`bloom:prepared-sign/signing@0.1.0` is a separately versioned import; the
existing `bloom:sign/signing@0.2.0` remains available. A component using the
new import requires a host implementing it and the `bloom:sign` capability;
there is no fallback to legacy signing. The separate `bloom:prepared-sign/status@0.1.0` import requires
`bloom:sign.status` and does not confer signing capability. `sign` and read-only `status` take
UTF-8 JSON and return JSON. Their authoritative DTOs, validation, and
cryptographic suite identifiers live in `bloom_petal_contract::prepared`.
Status uses the authenticated executing route namespace.

Version 1 bounds the encoded request and response to 1 MiB, signing preimages
and review artifacts to 64 KiB each, operation class and review format to
128 bytes, operation keys to 256 bytes, and bounded declarations to 32
entries. ERC asset identities use lowercase 20-byte hex addresses, networks
use canonical `evm-<decimal chain id>`, and quantities and token IDs are
canonical decimal uint256 strings. `Unspecified` is the default and differs
from an explicit `None`. Declarations are not proof of economic effects.
The host must validate the DTO, independently recompute the suite-specific hash,
and derive identity and policy from authenticated context. For Ed25519 the
hash binds the message with SHA-256; the signature is over the message itself.

### Prepared signing helpers

Enable the SDK's `evm` feature for `signing::eip712_action` and
`signing::erc20_spend`. The former derives the payload and review from the
same typed data; the latter declares raw token units. Petals still construct
protocol messages, calculate their complete debit (including fees), and
validate returned signatures for their protocol.

`Attempt::open(&mut CtxHost(ctx), scope, build)` freezes a prepared action and
its Petal-owned context together. `sign_or_resume` retries the same Machine
operation and returns its signature. `approval_read` supplies a read-only
`approval.json` projection. Routes using attempts need `bloom:store` as well
as their signing/status capability; `.caps(...)` replaces the default list.

Use a stable scope unique to the package, wallet and logical operation. Each
scope belongs to exactly one signing route: Machine binds operations to the
route ID, so sharing a scope between signing routes does not deduplicate them.
A separate status route may read the scope. Always submit using the returned
attempt's context. Concurrent builders use
the first stored action, not their own losing proposal. Machine remains the
only outcome authority. Petals retain venue submission/reconciliation state.

`renew` requires a terminal expired/cancelled operation, or a zero-spend
refresh after signing. It never renews pending, ambiguous or unstarted
attempts. Records are create-only, with at most 32 generations per scope.
Package upgrades refuse in-flight spending continuation; reconcile before
creating a new logical action. Lost Petal records are not a supported recovery
path, and replayed signatures do not prevent venue-level duplicate submission.
A typed `NotFound` status means unstarted; backend/decode errors never do.

### Certified zero-spend classes

A package may opt specific signing classes into zero-spend consent with
`[sign].zero_spend_classes = ["app.login"]`. Every class must also appear in
`allowed_intents`, with `economic_effects_schema = 1`. The builder and package
checks reject missing consent prerequisites and duplicate or unknown classes.
Machine binds this declaration into installed route provenance. An individual
action must still explicitly declare `Spend::None`; omitting spend does not
make it zero spend. Coverage depends on an active grant and its rate cap.
