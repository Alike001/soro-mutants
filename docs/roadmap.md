# Roadmap

## Shipped capabilities

The [current operator matrix](../README.md#current-operators) lists every
built-in operator returned by `cargo soro-mutants operators`. The
[operator specification](operators.md) describes recognition boundaries.

The runner ships baseline gating, compile viability checks, deterministic
sharding, changed-file and changed-function filters, parallel jobs, optional
nextest execution, managed-cache cleanup, and an opt-in
[persistent result cache](result-cache.md). Reporting includes text,
versioned JSON, Markdown, HTML, SARIF, GitHub summaries and annotations, and
CI score thresholds. See the [README](../README.md#install-and-cli) for usage.

## Proposed work

- Evaluate new operators only where the expected Soroban behavior can be
  recovered reliably and where weak and strong tests distinguish the change.
- Measure dependency reuse and scratch I/O on larger workspaces. Require
  isolation tests for changes to caching or artifact reuse.
- Grow the corpus with generalized source patterns, explicit expected
  outcomes, and provenance recorded for each contribution.

## Non-goals

Soro Mutants should not become:

- a static vulnerability scanner;
- a replacement for `cargo-mutants`;
- a fuzzing framework;
- a formal verifier;
- a statement that every surviving mutant is exploitable.

Those tools answer different questions and should remain complementary.

## v1.0 release gate

The roadmap is broader than the release blocker set. The objective criteria for declaring v1.0 ready are maintained in [the v1.0 release acceptance checklist](v1-release-checklist.md).
