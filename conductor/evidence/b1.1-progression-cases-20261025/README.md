# B1.1 progression case vectors

Status: **accepted for B1.1 case-vector authoring only** at coordinator review head `7f4319c7bae6d33e1ce81d19b8db3d8d28a10a27`. This receipt does not claim runtime implementation or acceptance.

## Scope and identity

- Task: B1.1, Generic birthing suite delivery.
- Base commit: `71b886f27606289f2eb9009ee2275f5e7dde6ec7`.
- Contract: B-R2 and CC-04, CC-06, CC-07 and CC-08.
- Inputs: the accepted B0 generic synthetic profile is explicitly not used to derive any event time, rate, distribution or target.
- Fixture: [birthing progression cases](../../../tests/fixtures/birthing_progression_cases.json).
- Contract tests: [test_birthing_progression_cases.py](../../../tests/test_birthing_progression_cases.py).

The eight deterministic cases span nominal, induction and protracted labels during waiting and transit; each includes progression, intervention and deterioration candidates. Expected traces declare the winning event, unchanged service state, stale sibling invalidation, and explicit event draw owner. Separate controls cover equal-time scheduler ordering without clinical precedence and right-censoring before any candidate. Ticks are test-only ordering values. The fixture consumes no randomness; its draw-owner fields define the production subsystem boundary for B1.2 to qualify.

## Verification

Working directory: repository root. Python interpreter: `.artifacts/b0.3-profile-contract/venv/bin/python`, verified as Python 3.15.1. No simulation seed or clinical input applies.

| Command | Exit | Result | Artifact (SHA-256) |
| --- | ---: | --- | --- |
| `.artifacts/b0.3-profile-contract/venv/bin/python -m unittest discover -s tests -p test_birthing_progression_cases.py -v` | 0 | 7 fixture-contract tests passed, including negative controls and insertion-order check | `.artifacts/b1.1-progression-cases/focused.log` (`d20d7bc4b1fc9ba832b4319165e579ee20c6a533f6fc516edc9050233092f87e`) |
| `git diff --check` | 0 | No whitespace errors | `.artifacts/b1.1-progression-cases/diff-check.log` (`e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`) |

Source SHA-256:

- `tests/fixtures/birthing_progression_cases.json`: `94c091377faff81612ddf0b27ee3f1daaab8479db2675c9be707e794a048c151`
- `tests/test_birthing_progression_cases.py`: `096189cd8d60b02f035eaffa38212f530386170a37d60b5cf2d1cf968ca19ca0`

## Coordinator review

Reviewed the exact commit and fixture contract against B-R2 and CC-04/06/07/08. The vectors cover all three labour-pattern labels in waiting and transit, use core event ordering only for the equal-time control, preserve service state, and explicitly bind event kinds to subsystem draw ownership. No empirical or policy values are read from B0. The seven focused tests and task-catalog check pass. The broad context checker exits 1 with 17 inherited findings: the Conductor extension pin mismatch and 16 absent historical ignored logs; it reports no B1.1 evidence-link failure.

Decision: accept B1.1 for case-vector authoring. The case contract tests validate the authored vectors, not simulation behavior. Runtime behavior remains a required B1.2 deliverable.

## Limits and next step

These tests verify the completeness and determinism of the authored case vectors. They do not execute or fail against a birthing simulation: the `careops-birthing` runtime crate and its runner do not yet exist. B1.2 must bind these vectors to the production state/event model, demonstrate behavior-focused runtime failures before implementation, then pass the same cases after implementation. Do not treat this receipt as runtime, clinical, calibration, policy, specification-approval or operational acceptance.
