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

From [Bloom #546](https://github.com/bloom-directory/bloom/pull/546), released
in Bloom v0.5.2, Machine passes a route's -2 message to an agent using IPC as
`permission denied: <message>`; the mount still reports only EACCES. Earlier
releases dropped it. The address helper and conformance fixture use -2 for
denials, so with the feature the host's reason they append reaches that agent.
Bloom also keeps a failed write's message in `petals/<name>/last_error.json`,
one record per Petal that anyone who can read `petals/<name>/` can read, and
logs route errors. Keep anything private, such as a ceremony link, out of
every route error message.

## Shared helpers

A Petal takes these from the SDK instead of copying them from another Petal.
They are contract-level only; protocol types and route policy stay in the
Petal.

- **Route errors.** `petal::not_found`, `denied`, `invalid` and `backend`
  build the `-1` to `-4` responses. `petal::host_error(&err)` turns a failed
  host call into one: the code follows Bloom's status, and the message is
  `sdk::describe_error`'s. With the `host-error-detail` feature it keeps
  the reason after Bloom's `not found:`, `denied:`, `permission denied:` or
  `invalid:` label; without it, only the status. A message that names no
  status, such as `backend: store put: disk full`, is kept whole either way.
  Call it straight after the failing call. The status comes from the SDK's
  reading of Bloom's whole message, so a backend failure whose text says
  `not found`, `denied`, `permission` or `invalid` gets `-1`, `-2` or `-3`
  and keeps only that status. An RPC node's `header not found` becomes
  `-1`, and a disk fault such as
  `backend: store put: Permission denied (os error 13)` becomes `-2`. Map
  such errors yourself where that would mislead, as on a chain read.
- **Store.** `sdk::store_get_opt` reads a key and returns `None` when it is
  missing. `sdk::store_get_secret` reads what `store_put(key, value, true)`
  wrote; `store_get` finds a secret only at `creds` and under `creds/`. Keep
  secrets under `creds/`: `store_del` and `store_list` also reach the secret
  namespace only there, so a secret under another key cannot be deleted or
  listed.
  Deleting a missing key succeeds.
  `petal::store::get_json`, `put_json` and `put_json_new` read and write a
  JSON record and return route errors, and
  `list_names(prefix, suffix, max_bytes)` lists the records directly under
  a prefix; a `suffix` such as `/order.json` lists the directories that hold
  that file. It skips names that are not safe path segments, so a total
  that must count every record uses `store_list`. `max_bytes` counts every
  key under the prefix at any depth, and a larger listing is a `-4`, not a
  shorter list. The key `creds`, and every key under `creds/`, is a
  secret record, as for `store_get`. A record that does not decode is a
  `-4` that names the key and the line and column, never serde's text,
  which can quote a stored value.
- **`sdk::eth_call(chain, to, data)`** calls a contract at the latest block,
  with `to` and `data` only, and returns the bytes the contract returned.
  Map its failures yourself, not with `host_error`: a revert reason or an
  RPC node's text that says `not found`, `denied`, `permission` or `invalid`
  is classified as that status, and its text is lost.
- **`petal::units::parse_units` and `format_units`** convert between an
  amount such as `"1.5"` and base units such as `"1500000"`, as decimal
  strings, for any `uint256`. `parse_units` refuses an amount finer than the
  token's decimals; it never rounds. Neither quotes the amount in an error.
- **`petal::validate_record_id`** checks an id that names a stored record,
  such as a draft, before it goes into a store key or a path.
- **`PetalClaim::sign_request` and `batch_request`** take the
  `&WalletAccount` Bloom resolved: `claim.sign_request(&account, …)`, with
  `account` from `petal::wallet_account(ctx)`. A wallet id string is no
  longer accepted.

### One host interface

Host imports are `unreachable!()` off `wasm32`, so code that calls
`petal::sdk` directly cannot run in a unit test. `petal::host::Host` has one
method per `petal::sdk` call and returns the same `SdkError`. Write domain
code against it. A route file passes `petal::host::BloomHost`:

```rust
pub fn read_draft(
    host: &mut impl petal::host::Host,
    id: &str,
) -> Result<Draft, petal::DispatchResponse> {
    let id = petal::validate_record_id(id).map_err(petal::invalid)?;
    petal::store::get_json_with(host, &format!("drafts/{id}.json"), 64 * 1024)?
        .ok_or_else(|| petal::not_found(format!("no draft {id}")))
}
```

A route under `[wallet]/[index]` calls it. Bloom gives such a route a store
of its own for that account, so the key names neither the wallet nor the
account.

A test passes `petal::testing::FakeHost`. It keeps the store, the secret
store and the VFS in memory, answers HTTP, chain reads, signing and the
outbox with replies the test scripts, and logs every call:

```rust
let mut host = petal::testing::FakeHost::new();
host.with_state("drafts/7.json", br#"{"amount":"5"}"#);
assert_eq!(read_draft(&mut host, "7").unwrap().amount, "5");
assert_eq!(host.calls(), ["store_get_opt drafts/7.json"]);
```

A scripted failure is the message Bloom would send, such as
`host.reply_sign(Err("denied: USER_REJECTED: the owner declined"))`, so the
code under test sees the status it would see in production, and with the
`host-error-detail` feature the reason after the label.
`host.fail_next("store_put", "backend: store put: disk full")` fails the next
call of that method. Name the call that reaches Bloom: `store_get_opt` for a
`store_get`, `chain_read` for an `eth_call`. A Petal that keeps a test host of
its own builds the same errors with `petal::testing::bloom_error(message)`.

The store follows Bloom's key rules, and like Bloom's it cannot keep a key
under another key. `FakeHost` does not check Bloom's policy, such as what
the manifest allows and which chain methods Bloom serves, or all of the
filesystem's behaviour under Bloom's store. Its documentation lists what it
leaves out.

In a function that returns `Result<_, String>`, `?` on a host call works:
the error converts to `sdk::describe_error`'s text.

`petal::testing`, with `FakeHost`, `RouteCtx`, `MapVfs` and
`wallet_account`, exists only with the SDK's `testing` feature. Enable it
under `[dev-dependencies]`, as the scaffold does, so it never compiles into a
component; the SDK refuses to build for `wasm32` with it. Repeat the SDK
under `[dev-dependencies]` with the feature, in the form `[dependencies]`
uses. Where the workspace pins the SDK, as the scaffold does:

```toml
[dev-dependencies]
petal = { workspace = true, features = ["testing"] }
```

Where the route crate pins it itself, use the same pin:

```toml
[dev-dependencies]
petal = { package = "bloom-petal-sdk", git = "https://github.com/bloom-directory/petal", tag = "v0.2.0", features = ["testing"] }
```

Each `petal::store` function has a `_with` form that takes the host, as
above.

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

Between releases `master` keeps the last release's version, so a Petal that
pins a `master` commit passes the check with that release's CLI, and when the
versions differ the check's advice names the release tag, not the commit.
Build such a Petal through the scaffold's scripts, which install the CLI from
its commit. A Petal that pinned a `master` commit before `v0.2.0` was tagged
reports 0.2.0 too: pin `tag = "v0.2.0"` in `route/Cargo.toml` and `@v0.2.0` in
`.github/workflows/release.yml`, as `petal new` writes, then run the
`cargo update` above.

## Releasing the SDK

The workspace version is the release. In the release's own pull request:

1. Bump the version everywhere it appears: `version` under `[package]` and
   `[workspace.package]` in the root `Cargo.toml`, the `=` pins on the
   contract and builder in `crates/petal-builder/Cargo.toml` and
   `crates/petal-cli/Cargo.toml`, and `metadata.version` in the skill, which
   a test checks.
2. Refresh both lockfiles:
   ```sh
   cargo update --workspace
   cargo update --manifest-path fixtures/conformance-route/Cargo.toml -p bloom-petal-sdk
   ```
3. Rename the CHANGELOG's `## Unreleased` to `## <version>`.

Merge, then tag that commit `v<version>` at once: until the tag exists,
`petal new` from `master` writes a tag that is not there. The release workflow
refuses a tag that does not match the version, because `petal new` writes
`v<CLI version>`. A released tag is immutable: Petal lockfiles record the
commit it named, and Petals' release workflows may reference it. Protect `v*`
tags against updates and deletion with a repository ruleset. The next change
after the release opens a new `## Unreleased`.

Between releases `master` keeps the last release's version, so `petal new`
from `master` pins a tag that exists. The CLI's version check then cannot tell
a `master` build from the release: install the CLI by its tag, and build a
Petal pinned to a `master` commit as [Pinning the SDK](#pinning-the-sdk)
says.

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
