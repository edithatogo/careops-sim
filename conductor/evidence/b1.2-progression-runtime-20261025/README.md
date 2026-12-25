# B1.2 progression runtime

Status: **accepted for bounded event-mechanics implementation** at review head `c069b18fedc000cea7010453d60e5eb6498337c9`.

## Scope

The new `careops-birthing` crate provides separate patient and service state, competing event-window resolution, caller-supplied hazard clocks, cumulative-hazard preservation on covariate updates, Core event tie ordering, generation-based stale rejection, horizon censoring and explicit progression/service RNG ownership. Integer event ticks use ceiling for the residual-hazard/rate quotient. Service deadlines remain independent of patient events.

No clinical progression rates, acuity changes, stage transitions, policy targets or profile defaults are supplied. Callers provide rates and covariates. The event reducer records neutral event counts; it does not make clinical predictions. B1.1's deterministic vectors are now exercised through the runtime.

## Review and verification

Reviewed implementation commits `2197d89` and `c069b18`. Review found that an old-generation event with a timestamp before the current tick could be rejected as time regression instead of canceled as stale. The fix filters old generations before active-event timestamp checks and adds regression coverage. Future-generation events and active events in the past reject explicitly.

Working directory: repository root. Rust: `rustc 1.99.1 (58cf8f9c3 2026-10-13)`; Cargo: `1.99.1 (5f94df478 2026-08-27)`. Python contract tests use `.artifacts/b0.3-profile-contract/venv/bin/python`, verified as Python 3.15.1.

| Command | Exit | Result | Artifact (SHA-256) |
| --- | ---: | --- | --- |
| `cargo fmt -p careops-birthing -- --check` | 0 | New crate formatting is clean | `.artifacts/b1.2-runtime/final-fmt.log` (`e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`) |
| `cargo test -p careops-birthing` | 0 | 4 unit and 12 integration tests passed | `.artifacts/b1.2-runtime/final-birthing-tests.log` (`d360c316ea621e0f7eca3a590373e7ad4487bb10e4ee6b5d5bfcd3299f0ff150`) |
| `cargo test -p careops-core --test pathway_failing_cases_tests --test configurable_pathway_adapter_tests` | 0 | 16 existing Core pathway compatibility tests passed | `.artifacts/b1.2-runtime/final-core-compat-tests.log` (`76ceb28f14a4b1180826faad181e8f76a3bc6c783aeec1156865036b413e0b84`) |
| `.artifacts/b0.3-profile-contract/venv/bin/python -m unittest discover -s tests -p test_birthing_progression_cases.py -v` | 0 | 7 fixture-contract tests passed | `.artifacts/b1.2-runtime/final-fixture-tests.log` (`dccbf6f2636771006ea840175aab4da4daab25b5734a3fab1965f3bef7e78f0b`) |
| `.artifacts/b0.3-profile-contract/venv/bin/python tools/tasks.py check` | 0 | 387 task records; prerequisites and DAG valid | `.artifacts/b1.2-runtime/final-tasks-check.log` (`8b7ae8cd898e3630ef2f355085f5638d796bd5251b033edb4d9d9f26d9952edb`) |
| `git show --check --oneline --stat HEAD` | 0 | No commit whitespace errors at review head | `.artifacts/b1.2-runtime/final-commit-check.log` (`a4da77abac1f55c7a4738a1a826f0ac450ed86beb25b45abb0d4f121675ee85e`) |

Source SHA-256:

- `Cargo.toml`: `086da0360cb5743df5bc243b993fb4c5fdd3ccbee6fe42e977770e3917e2e54e`
- `Cargo.lock`: `9ad9d38b8fe43a10a90a02989c1c1adf83607a90d620a64242386398e1a671f3`
- `crates/careops-birthing/Cargo.toml`: `2bd77c99101b12f5c724c133789489f6bbc7a8967110edd6305e223332c455e9`
- `crates/careops-birthing/src/lib.rs`: `369b9d856cd52982e78731bdc59d8efa17f76a965abce8a0842a438becc4654f`
- `crates/careops-birthing/tests/progression_runtime.rs`: `ade325415339bdd91313ae470f82d6f1c2809c7cc134355c4e162ce5848f624b`

## Limits and next step

This is event-mechanics conformance, not a complete birthing trajectory, observation-only policy interface, empirical calibration, clinical validation or operational acceptance. The resolver processes one competing window at a time. B1.3 is next: validate bounded multi-event trajectories and ensure policy decisions use observed state only. B1.4 phase review remains required.
