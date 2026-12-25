# B1.3 bounded trajectories and observation-only policy view

Status: **accepted for bounded synthetic software conformance** at coordinator head `aa9f974d0f5d8c6ed51d66f7fb2b45f4e59c22b2`.

## Scope

`run_bounded_trajectory` processes caller-supplied competing-event windows under an explicit horizon and event-window budget. It updates the episode tick and returns an explicit stop reason for horizon censoring, budget exhaustion or input-window exhaustion. The policy callback receives a `PolicyObservation` projection of observed state. The view does not expose service deadlines, future event candidates, hazard clocks or thresholds.

The focused runtime tests cover a two-event trajectory while the service remains waiting, independence from service deadlines, horizon stopping before later event windows, observation-only policy inputs, deterministic replay and input exhaustion. Values are synthetic software controls, not clinical parameter estimates or recommendations. No project-owned source outside `crates/careops-birthing/src/lib.rs` and `crates/careops-birthing/tests/progression_runtime.rs` changed in the implementation commit.

## Verification at accepted head

Working directory: repository root. Rust toolchain: `rustc 1.99.1` / `cargo 1.99.1`. Python fixture tests used the repository-local interpreter `.artifacts/b0.3-profile-contract/venv/bin/python` (Python 3.15.1).

| Command | Exit | Result | Output SHA-256 |
| --- | ---: | --- | --- |
| `cargo fmt -p careops-birthing -- --check` | 0 | formatting clean | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| `cargo test -p careops-birthing` | 0 | 4 unit and 17 integration tests passed | `0ebd46cd1632321ae77205f4983e05204be1e94db976d03c34f74a6d0412586f` |
| `cargo test -p careops-core --test pathway_failing_cases_tests --test configurable_pathway_adapter_tests` | 0 | 16 compatibility tests passed | `b694baa4ef9a74e038987f8608f42b94b5c157a3e9019fbaac51fb1b1ddd53fe` |
| `.artifacts/b0.3-profile-contract/venv/bin/python -m unittest discover -s tests -p test_birthing_progression_cases.py -v` | 0 | 7 fixture-contract tests passed | `5efca2bda931df3b4d7ba378693f0b2167dbdb5f841f89600b08864bb1890c2c` |
| `.artifacts/b0.3-profile-contract/venv/bin/python tools/tasks.py check` | 0 | 387 task records; prerequisite and DAG checks passed | `8b7ae8cd898e3630ef2f355085f5638d796bd5251b033edb4d9d9f26d9952edb` |
| `git show --check --oneline --stat HEAD` | 0 | commit whitespace check passed | `a9f9155b61c5fedef35d39affa228cb2e541f53586e0a374ee70bf53e6853350` |

Source SHA-256 at accepted head:

- `crates/careops-birthing/src/lib.rs`: `b10bb854b2a7f57ffde12d41c856500b947b1400ae7e73cb3c49d10257e87d0a`
- `crates/careops-birthing/tests/progression_runtime.rs`: `1de4ef6cb075ed25d7cdc4256fe1544da9c617c868c49ee010b73808fe25cb3a`

## Review boundary and next step

The bounded runner consumes supplied windows; this receipt does not establish empirical event distributions, calibration, clinical prediction, jurisdiction/site policy, specification approval or operational acceptance. The observation projection is a software interface boundary, not proof of a clinically appropriate decision policy. B1.4 performs the phase-level review and verification.
