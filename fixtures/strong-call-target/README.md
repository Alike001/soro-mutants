# CALL-001 routing fixture

The router invokes a dependency by address. The separate ping workspace
member supplies a generated client to configure two instances and inspect
their independent counters. Reversing the addresses must change the reply
from 17 to 23 and increment only the selected counter on each call.
The weak fixture accepts either instance's identical reply of 7.

From the repository root with Rust 1.91.0 installed, run
`cargo test --locked --test call_target_cli -- --include-ignored`.
The locked Soroban SDK 25.3.0 runs should report one surviving substitution
in the weak fixture and one killed substitution in the strong fixture.
