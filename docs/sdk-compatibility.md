# Compile-only SDK compatibility

CI checks the same representative fixtures against two exact Soroban SDK pins.

| Soroban SDK pin | Rust | Fixture operators |
| --- | --- | --- |
| `25.2.0` | `1.91.0` | AUTH-001, EVENT-001, STORAGE-001, TOKEN-001 |
| `25.3.0` | `1.91.0` | AUTH-001, EVENT-001, STORAGE-001, TOKEN-001 |

Other SDK releases, older Rust toolchains for these SDK fixtures, and WASM
deployment targets are outside this matrix. The CLI's standalone MSRV check
is independent of these fixture checks.

The default manifests and lockfiles use SDK 25.3.0. In a disposable checkout,
run the other lane from the repository root:

```sh
rustup toolchain install 1.91.0
bash .github/scripts/select-compile-fixture-sdk.sh 25.2.0
cargo +1.91.0 test --locked --test compile_viability_fixtures -- --ignored --test-threads=1
```

Expect four passing tests. Each checks that discovery emits at least one
mutant and that every selected mutant reaches test execution without a
compile failure or timeout.
