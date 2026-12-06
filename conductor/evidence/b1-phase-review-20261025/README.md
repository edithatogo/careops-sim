# B1 phase review and closeout

Status: **accepted for bounded synthetic software conformance** at integrated review head `b670d3a7eaa7dc6a43827a1e1b50b2fd75d8e5ce`. B1.1, B1.2, B1.3 and this B1.4 closeout are checked in the plan.

## Scope and review

B1 implements event mechanics and bounded progression independent of service state. The phase review checked requirements B-R2 and CC-04/06/07/08 against the B1.1 fixture contract, B1.2 reducer/hazard-clock receipt and B1.3 bounded trajectory/observation receipt. Task-level reviews are retained in [B1.1](../b1.1-progression-cases-20261025/README.md), [B1.2](../b1.2-progression-runtime-20261025/README.md) and [B1.3](../b1.3-bounded-observations-20261025/README.md). The integrated review re-ran the relevant runtime, compatibility and fixture gates at the accepted source head; implementation source remained unchanged from `aa9f974`.

No new implementation finding remained open. Review coverage includes deterministic competitor selection under reordered insertion, equal-time Core scheduler ordering, stale-generation rejection, horizon censoring, residual hazard rescheduling, bounded multi-event progression, service deadline/state independence, observation projection, and input/window exhaustion.

## Exact-head verification

Working directory: repository root. Accepted source head: `aa9f974d0f5d8c6ed51d66f7fb2b45f4e59c22b2`, carried unchanged through coordinator review commit `b670d3a7eaa7dc6a43827a1e1b50b2fd75d8e5ce`. Rust: `rustc 1.99.1 (58cf8f9c3 2026-10-13)` and Cargo `1.99.1 (5f94df478 2026-08-27)`. Python: repository-local `.artifacts/b0.3-profile-contract/venv/bin/python`, version 3.15.1. No stochastic seed applies to the fixed event-vector assertions.

| Command | Exit | Result | Log | SHA-256 |
| --- | ---: | --- | --- | --- |
| `cargo fmt -p careops-birthing -- --check` | 0 | formatting clean | `.artifacts/b1.4-phase-review/fmt.log` | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| `cargo test -p careops-birthing` | 0 | 4 unit + 17 integration tests passed | `.artifacts/b1.4-phase-review/birthing-tests.log` | `6380affeffe6f959b55b383205f430fbb34dd96fb3a5e91b76af2c0149c6fdba` |
| `cargo test -p careops-core --test pathway_failing_cases_tests --test configurable_pathway_adapter_tests` | 0 | 16 compatibility tests passed | `.artifacts/b1.4-phase-review/core-compat.log` | `3f639c8791e8d059fd31f0e6b0f6661b6e4479e737128c8b35b9745489f3444a` |
| `.artifacts/b0.3-profile-contract/venv/bin/python -m unittest discover -s tests -p test_birthing_progression_cases.py -v` | 0 | 7 fixture-contract tests passed | `.artifacts/b1.4-phase-review/fixture-tests.log` | `676511b48bd37e8fbd3a69a974b27e5c2c98e7c8cbd8429bb63ba3a575d2ab03` |
| `.artifacts/b0.3-profile-contract/venv/bin/python tools/tasks.py check` | 0 | 387 task records; full coverage and prerequisite DAG valid | `.artifacts/b1.4-phase-review/tasks-check.log` | `8b7ae8cd898e3630ef2f355085f5638d796bd5251b033edb4d9d9f26d9952edb` |
| `.artifacts/b0.3-profile-contract/venv/bin/python tools/context.py check` | 1 | 17 inherited findings: Conductor extension pin drift plus 16 missing historical ignored logs; no B1 receipt-link finding | `.artifacts/b1.4-phase-review/context-check.log` | `262fc51f4ce5c3792230f4c5d00b2bc918365241ddab7c953f8b133f65ab3882` |
| `git show --check --oneline --stat HEAD` | 0 | accepted-head commit whitespace check passed | `.artifacts/b1.4-phase-review/commit-check.log` | `fa90ffd7907c53fada9dc025f8f52e3a9f09a8980eb8fc655072ca8f68f00910` |

## Limits and next task

B1 is event-mechanics and synthetic software conformance only. It does not supply clinical rates/stages, empirical event-time distributions, clinical prediction, calibrated policy, site/jurisdiction targets, specification approval or operational acceptance. The currently available paths consume caller-supplied hazard windows rather than estimating them. B2.1 is next: test birth events, multiple infants, correlated records and duplicate rejection. B2 requires A6; A7.1 remains gated on B7.4.
