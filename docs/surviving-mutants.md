# Interpreting surviving mutants

The checked-in Soroban admin contract fixtures use identical contract logic
and different tests. Compare them locally to see how a functional test can
pass without establishing that the intended account authorized the call.

From the repository root, install the fixture toolchain and build the CLI:

```sh
rustup toolchain install 1.91.0
cargo build --locked
.github/scripts/check-semantic-fixture.sh weak-auth strong-auth AUTH-001
```

The script runs the clean baseline for each fixture, then runs its tests
against the authorization-removal mutation. Expect `SURVIVED AUTH-001` for
`weak-auth` and `KILLED AUTH-001` for `strong-auth`. Read the test sources
side by side to see the difference:

- [Functional test](../fixtures/weak-auth/src/lib.rs) authorizes mocked calls
  and checks the returned admin address.
- [Authorization regression test](../fixtures/strong-auth/src/lib.rs) mocks the
  expected signer and invocation, then asserts the exact `env.auths()` tree,
  including the signer, contract, function, and arguments.

When reviewing a survivor, first confirm the clean baseline passed and that
the selected tests exercise the affected method. Assert the behavior that
must be preserved, then rerun against the same operator and source scope.
A survivor identifies a change the selected tests did not distinguish.
Assess the contract and its intended authorization policy separately.
