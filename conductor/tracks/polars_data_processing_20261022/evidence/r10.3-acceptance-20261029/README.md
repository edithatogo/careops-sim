# R10.3 inherited acceptance repairs

Parent base 3172b2f; owner chat 01a1876f-9b26-71e0-b55c-daeb9d9a1335 on the isolated compatibility branch. No native service scope.

The identity module addition shifted the existing ED mutation catalog by one line. The source-bound validator and its tests now use the regenerated catalog and exact shifted disposition identities. Historical-source and catalog rejection assertions remain. No expected simulation output or RNG behavior changed.

The maintenance no-change/silence unit test now uses its existing synthetic clean repository fixture; it no longer presumes the live development checkout already has an accepted dependency pin. Live contract verification remains a separate mandatory gate. All 20 maintenance tests and all 747 Python tests pass on Python 3.15.1. The birthing ordering test uses a fixed array instead of an unnecessary vector; its ordering assertions are unchanged. Focused ordering test and full workspace Clippy pass.

The first actual 116-mutant run yielded 111 caught, 2 reviewed equivalent misses and 3 unviable, but its recorded Cargo executable was Homebrew. The source-bound command guard rejected that receipt. It was not edited or accepted. A second full run uses the explicitly selected Rustup 1.99.1 compiler/Cargo paths and passed the unchanged command/source/catalog validator (exit 0): 111 caught, the same 2 reviewed equivalent misses, 3 unviable and zero timeouts. Catalog and validator summary are retained here; raw local log hashes bind both attempts.

These fixes belong to the advanced source lane. The bounded remote packet deliberately excludes its unrelated identity/birthing implementations, has its own qualification and uses the unchanged remote-baseline mutation binding. Hosted parent acceptance remains separate.

Reviewer follow-up: the clean fixture now contains a real child unittest. The test explicitly invokes `run_extended_tests`, checks its success and execution marker, then separately asserts the scheduler audits are quiet. The scheduler default was already audit-only; no production dispatch behavior changed. All 20 focused maintenance tests pass after this strengthening; unchanged full-suite and mutation evidence is reused.

The parent now pins published `0741026`, whose only difference from tested `7e304c9` is the native-owner workflow. The same renewed207-source-file contract and exact successful588-tests-per-host receipt used by the bounded remote lane are adopted. Runtime tests/benchmarks remain reusable because Rust source, lockfiles and fixtures are unchanged.
