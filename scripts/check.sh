#!/bin/sh
set -eu

root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
cd "$root"

scripts/test-install-tools.sh
cargo fmt --all -- --check
cargo test --workspace
cargo test --workspace --all-features
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo build --locked -p bloom-petal-sdk --features host-error-detail --target wasm32-unknown-unknown
# `petal::testing` is for host-side tests and must not compile into a component.
# The build must fail with the SDK's own refusal, not for any other reason.
if testing_build=$(cargo build --locked -p bloom-petal-sdk --features testing --target wasm32-unknown-unknown 2>&1); then
  echo "check: the SDK built for wasm32 with its testing feature" >&2
  exit 1
fi
case $testing_build in
  *"bloom-petal-sdk's \`testing\` feature is for host-side tests"*) ;;
  *)
    printf '%s\n' "$testing_build" >&2
    echo "check: the wasm32 build with the testing feature failed for another reason" >&2
    exit 1
    ;;
esac
wasm-tools component wit wit/route >/dev/null
for package in wit/route/deps/*; do
  wasm-tools component wit "$package" >/dev/null
done
scripts/generate-bindings.sh
git diff --exit-code -- crates/petal-sdk/src/route_file.rs
cargo test --locked --manifest-path fixtures/conformance-route/Cargo.toml
cargo run --quiet -p bloom-petal-cli -- build --config fixtures/petal-build.toml
cargo run --quiet -p bloom-petal-cli -- check --config fixtures/petal-build.toml
test "$(wasm-tools component wit fixtures/components/static.txt.wasm | grep -c 'import bloom:sign/signing@0.2.0' || true)" = 0
test "$(wasm-tools component wit fixtures/components/sign.wasm | grep -c 'import bloom:sign/signing@0.2.0' || true)" = 1
scripts/test-release-artifacts.sh
sh scripts/test-scaffold.sh
sh scripts/test-component-reproducibility.sh "$(mktemp -d "${RUNNER_TEMP:-${TMPDIR:-/tmp}}/petal-repro.XXXXXX")"
