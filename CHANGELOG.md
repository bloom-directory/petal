# Changelog

## 0.2.0

- Release the SDK, builder and CLI together as `vX.Y.Z` tags, starting at
  0.2.0, so every untagged 0.1.0 commit stays distinguishable. A Petal names
  one SDK version, the tag, and everything else follows its lockfile:
  - the builder accepts `tag = "vX.Y.Z"` SDK pins, and `[sdk].tag`, when the
    lockfile records a commit for the tag; branches and other tags are refused;
  - `petal build`, `check` and `package` refuse a lockfile that resolves the
    SDK at another version than the CLI's, and print the command that
    installs the CLI of its release tag; for an SDK before 0.2.0, which has
    no tag, the commit, to check on `master` first;
  - the reusable release workflow takes the CLI from the lockfile's SDK
    commit when `petal-tooling-ref` is omitted, which a Petal can do once its
    SDK is 0.2.0 or later: earlier CLIs lack `petal package --no-build`;
  - because GitHub serves any fork's commit at the repository's URL, the
    release workflow and the scaffold's `scripts/petal.sh` refuse a tag pin
    whose locked commit is not the tag's, and a locked `rev` that is not on
    `master` or a release tag. The release workflow refuses such a
    `petal-tooling-ref` too. It checks every crate the lockfile takes from
    the repository, however the URL is spelled, and with the builder refuses
    a lockfile that records the repository at more than one commit.
    `scripts/petal.sh` checks each tag and commit pin before it first runs a
    cached CLI for it;
  - the release workflow refuses a tag that is not the workspace version;
  - a Petal that pinned a `master` commit before the tag already reports
    0.2.0, so this CLI accepts it and nothing tells it to move. Pin
    `tag = "v0.2.0"` in `route/Cargo.toml` and `@v0.2.0` in
    `.github/workflows/release.yml`, as `petal new` writes, then run
    `cargo update --manifest-path route/Cargo.toml -p bloom-petal-sdk`.
- The reusable release workflow runs no code from the Petal where it builds
  or runs the CLI that packages the release, so the `tooling_commit` in
  `petal-release.json` names the CLI that made the archive, unless the
  caller's own workflow replaces the published files. It chooses the
  tooling commit outside the Petal's checkout, with the Rust toolchain named
  and Python isolated, runs the build command in a job of its own with read
  access only, and packages in a fresh job that builds the CLI before it
  checks out the Petal. That job extracts the build's output with
  `download-artifact` v8, which keeps every entry inside its directory,
  refuses links on the way to `petal/<name>/` and in it, and writes the
  release files outside the checkout. Before, the build command ran in the
  packaging job and could replace the CLI or set the environment of the
  steps after it. The archive takes `petal/<name>/` from the build and every
  other file from the tagged commit, and `package-root` must be a relative
  path inside the checkout.
- `petal new` scaffolds a Petal that builds as it is: the SDK pinned to the
  CLI's tag with `host-error-detail`, an account route using
  `wallet_account` and `address_evm`, a test with `petal::testing`,
  `scripts/petal.sh` and `scripts/build.sh`, which run the CLI of the
  lockfile's SDK commit and install it on first use, CI and release
  workflows, and a `.gitignore`. `scripts/test-scaffold.sh` builds one in CI.
- `petal --version`; `petal inspect` also prints the version, the SDK pin
  and the `wasm-tools` release; `petal skill [--root]` prints or refreshes a
  Petal's development skill, and `build` and `check` warn while it is stale.

- Helpers each Petal used to copy from another, now in the SDK (#56). No
  WIT change.
  - `petal::not_found`, `denied`, `invalid` and `backend` build the route
    errors `-1` to `-4`, and `petal::host_error(&err)` turns a failed host
    call into one: the code follows Bloom's status and the message is
    `sdk::describe_error`.
  - `sdk::store_get_opt` returns `None` for a missing key, and
    `sdk::store_get_secret` reads the secret namespace, which `store_get`
    reads only at `creds` and under `creds/`. `petal::store::get_json`,
    `put_json`, `put_json_new` and `list_names(prefix, suffix, max_bytes)`
    read, write and list JSON records and return route errors, in the secret
    namespace for `creds` or a key under `creds/`. A record that does not
    decode or encode is an error that names the key and, for a decode, the
    line and column, never serde's text, so no stored value is quoted in an
    error. A listing over
    `list_names`' `max_bytes`, which counts every key under the prefix at
    any depth, is a `-4`; nothing is cut short.
  - `petal::host::Host` has one method per `petal::sdk` host call, and
    `petal::host::BloomHost` calls Bloom. They are in a module, not at the
    root, so a Petal that re-exports `petal::*` beside a `Host` of its own
    still builds. The `petal::store` `_with` helpers and `address_*_from`
    take a `&mut dyn Host` too. `petal::testing::FakeHost` is an in-memory
    host for tests: a store, a secret store and a VFS, scripted HTTP, chain,
    signing, key and outbox replies, and a log of every call. It classifies
    a scripted failure as the SDK classifies Bloom's, runs the checks the SDK
    runs before a signing or outbox call, and applies Bloom's store key rules.
    `petal::testing::bloom_error` builds the same errors for a Petal's own
    test host. A later 0.x release adds a `Host` method only with a default
    body, and keeps `Host` usable as `dyn Host`, so a Petal's own
    `impl Host` keeps building; removing a method or changing its signature
    is a breaking release.
  - `SdkError` converts to `String` as `sdk::describe_error`'s text, so `?`
    passes a failed host call out of a function that returns
    `Result<_, String>`.
  - `sdk::eth_call(chain, to, data)` calls a contract at the latest block
    and decodes the result. Map its failures by hand: the SDK classifies a
    revert reason or RPC message that says `not found`, `denied`,
    `permission` or `invalid` as that status and drops the text, so
    `host_error` gives the wrong code (#25).
  - `petal::units::parse_units` and `format_units` convert token amounts to
    and from base units as decimal strings, for any `uint256`. Neither quotes
    the amount in an error.
  - `petal::validate_record_id` checks an id before it names a store key or
    a path. It refuses an id that starts with `.`, which Bloom's store would
    leave out of its listings.
  - The scaffold's `route/Cargo.toml` is a workspace of its own. It pins the
    SDK once, in `[workspace.dependencies]`, and takes it again under
    `[dev-dependencies]` with the `testing` feature, so its tests run against
    `FakeHost`.
  - The scaffold's `scripts/check-route-architecture.sh` refuses a route
    file that calls `store_get_secret` or names the `creds` key or a key
    under `creds/`, as it refuses the other secret-namespace accessors. It
    searches with `find -L` and `grep`, not `rg`, so it reads every route
    file `petal build` compiles, hidden, ignored and symlinked ones included.
    A Petal keeps its own copy of the script, so add
    `store_get_secret|"creds[/"]` to that check's pattern there, and search
    as this one does.
  - `PetalClaim::sign_request` and `batch_request` take the `&WalletAccount`
    Bloom resolved, `claim.sign_request(&account, …)`, so a claim cannot
    name another wallet by a mistyped string.
  - `petal::testing` is behind a new `testing` feature, enabled under
    `[dev-dependencies]`, and the SDK refuses to build for `wasm32` with it
    on.
  - Breaking, for a Petal that moves to this SDK:
    - `sign_request` and `batch_request` no longer take a wallet id. Pass
      the account from `petal::wallet_account(ctx)` instead of
      `account.wallet()`, a wallet string or a literal such as `"main"`.
      CowSwap and Polymarket call them with a string today.
    - All of `petal::testing`, including `RouteCtx`, `MapVfs`,
      `wallet_account` and `PACKAGE_HASH`, needs the `testing` feature. A
      Petal whose tests use it adds the SDK under `[dev-dependencies]` with
      `features = ["testing"]`. Polymarket and Pendle use it today, as do
      the branches moving NEAR Intents and Enso to this SDK.
    - The root gains `backend`, `denied`, `invalid`, `not_found`,
      `host_error`, `validate_record_id`, `host`, `store` and `units`. A
      Petal that glob-imports `petal::*` beside another glob that exports
      one of these names gets an ambiguity error where it uses the name.
      No first-party Petal does.
  - For a type that adopts `petal::host::Host`: every `Host` is a `VfsRead`,
    so remove the type's own `VfsRead` implementation if it has one.

- `petal::MessageReview` builds the `bloom.message.review.v1` envelope that
  Bloom's v0.5.0 release set requires in `action` before it signs an EIP-712
  or EIP-191 message, and checks it against Broker's limits: size, nesting,
  recursive or oversized types, the values shown to the owner, and message
  fields the type does not declare.
  `sdk::sign_payload` now refuses such a message without that envelope before
  calling Bloom, with an error naming `MessageReview`; from v0.5.0, Machine
  refuses it as a bare `invalid`. Safe confirmations, other suites and
  payloads that do not start with `0x19` are unaffected. Released Bloom
  v0.4.2 accepts the envelope and ignores it.
- Breaking for Petals that move to this SDK:
  - a route that signs an EIP-712 or EIP-191 message without `MessageReview`,
    or with its own record in `action` as CowSwap's does, is refused even on
    Bloom v0.4.2, which signs it today. Adopt `MessageReview` when upgrading;
  - the 0.2.0 CLI refuses a Petal whose lockfile resolves an earlier SDK.
    Build it with the CLI of its own pin, as the error says, until it
    upgrades.
- `sdk::describe_error(&err)` gives the error's message followed by the reason
  `host-error-detail` recorded for it, and is `message()` without the feature.
- Document installing the CLI from a release tag, pinning the SDK to one,
  signing messages, reading Bloom's refusal reasons, and enrolling a signing
  Petal's provenance on a new developer triad.

- Opt-in `host-error-detail`: `sdk::last_host_reason()` returns the host's
  explanation when the latest SDK host call failed. Every host call replaces
  it; a success clears it. Errors keep the bare `SdkError::Host(status)` variant,
  message and classification, so Petals that upgrade behave as before. No WIT
  change is required.
  Hosts remain responsible for removing credentials and internal request data
  before sending explanations; this is not a generic secret redactor.
  A reason is recorded after any recognized status label, paired with the
  classified status, so a `denied:` message that classifies as `NotFound`
  keeps its reason. Match refusal codes such as `APPROVAL_NOT_FOUND` in the
  reason, not the status.
  Local argument validation clears stale reasons. Store and address helpers
  append the current read's reason. From Bloom v0.5.2, `bloom vfs` shows a -2
  message as `permission denied: <message>`, so it reaches the caller; the
  mount shows only EACCES, and earlier Bloom releases dropped it. Keep
  anything private, such as a ceremony link, out of a route error message.

- Establish the canonical `bloom:route@0.1.0` contract.
- Extract the shared Rust SDK and route builder.
- Add the `petal` CLI and Rust Petal scaffold.
- Take generated components' SDK from the route crate's own dependency,
  including renames, workspace inheritance and features. `[sdk]` is optional;
  when set it must match. The route SDK must be an exact pin, and `petal build`,
  `check` and `package` refuse a Petal whose route crate, workspace,
  `[dependencies]` or lockfile pins the SDK or another crate from its
  repository differently, a route crate that makes the SDK optional, a route
  crate or workspace that overrides any crate with `[patch]` or `[replace]`,
  and a lockfile that records a `[replace]` of any crate.
  `PETAL_REQUIRE_LOCKED_SOURCES=1`, which the release workflow sets, also
  refuses a Cargo config patch of the SDK, any Cargo config in the
  checkout and a `rust-toolchain` file that names a toolchain by path, and
  builds only from the tested lockfile: a package moved by a `paths`
  override or a source replacement in Cargo home's config is refused. The
  release workflow builds its tooling outside the Petal's checkout.
- Build components from the route workspace's committed `Cargo.lock`,
  refusing any change to its versions, sources, checksums or dependency
  edges. A new scaffold needs that lockfile before `petal build`.
- Make components reproducible across checkout directories: remap the
  checkout, Cargo home and toolchain paths, reach the route crate through a
  link inside the generated workspace so Cargo's symbol hashes do not depend
  on the checkout's location, strip symbols and use one codegen unit, with the
  release profile set on the Cargo command line and `CARGO_INCREMENTAL=0`.
- Replace the runtime output with a fresh build, moving the replaced output
  under `target/petal-routes/staging/` and removing it again only when it
  holds exactly the components an earlier build recorded writing to that
  output, ignoring Finder's `.DS_Store`. A build that stops with an error
  removes what it staged. `petal check` and `package --no-build` refuse a
  component with no route controller.
- `petal package` rebuilds current sources first, and its archive holds only
  what Bloom installs: `petal.toml`, `README.md`, `AGENTS.md`,
  `petal/<name>/`, `components/`, `modules/`, `wit/` and the development
  skill. It never packages an archive. Package hashes change accordingly.
- Add `petal package --no-build`, which packages the components a Petal's own
  build command produced, with any compile-time values it supplied. The
  release workflow uses it.

