# B0.3 profile contract — review and fix receipt

Review outcome: **pass after fix** at coordinator head `056670b5bdd70d1fcd757a9ad94e0c488c87897f`. B0.3 is accepted; B0.4 phase closeout remains pending.

- Reviewed implementation commit: `83391b1227f67a1970f605095e39f80fdb092e3c`
- Review-fix packet: `B0.3.profile-review-fixes.2` at base `83391b1227f67a1970f605095e39f80fdb092e3c`
- Review-fix commit: `056670b5bdd70d1fcd757a9ad94e0c488c87897f`
- Packet SHA-256: `860f154d89552a98824daba45027a29574b38ae6d59330371ac62b1671c9eca2`
- Focused test source SHA-256: `7038a19789e15b71953047de583b5cda4fd2ad702c07534c2f397c2f7733ced7`
- Generic profile SHA-256 (unchanged): `7b4226035b70a7d17212552e80429bb99e258f4d269f15e4b97b95ae2e2e3766`

## Finding and correction

The first review pass found that the B0.3 assertions accepted any nonempty unresolved-correlation list and any nonempty future-policy provenance list. A listed correlation or required provenance field could therefore be removed without failing tests. The contract now requires all four named correlations and all eight required future-policy provenance elements, and a negative test deletes one of each to verify rejection. No profile data, runtime, policy choice, or clinical semantics changed.

## Executed checks

Working directory: repository root; Python: repo-local `.artifacts/b0.3-profile-contract/venv/bin/python` (3.15.1); seed: not applicable. Logs under `.artifacts/b0.3-profile-review-fixes/`.

| Command | Exit | Result | Log SHA-256 |
| --- | ---: | --- | --- |
| `.artifacts/b0.3-profile-contract/venv/bin/python -m unittest discover -s tests -p test_birthing_profile_contract.py -v` | 0 | 16 focused tests passed including the new deletion control | `08473d288bb40c1c9a9cf0ca90cba53b97ea8779b7802da2757dd93eadda2f93` |
| `.artifacts/b0.3-profile-contract/venv/bin/python tools/tasks.py check` | 0 | 387 task records; prerequisites and DAG valid | `8b7ae8cd898e3630ef2f355085f5638d796bd5251b033edb4d9d9f26d9952edb` |
| `git diff --check` | 0 | git diff --check passed | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |

Bound input hashes:

- `AGENTS.md` — `59539b2665459bff3ed7a8e8fa835ea1ab6263794e60b7a3a17babc816088ec8`
- `conductor/tracks/birthing_suite_delivery_20261020/spec.md` — `dac9620976b031f9faf0b7bc08975d2df49556989b23587a11ef10fc68c665eb`
- `conductor/tracks/birthing_suite_delivery_20261020/plan.md` — `19dc6cdfd9ee7b89e061bd67f06c94831567995d8ada0fc6278809daf6e0a719`
- `conductor/tracks/birthing_suite_delivery_20261020/test-matrix.md` — `a74dd69aad568def2e38a26159d03f947374a9b62b85759c7a1ed3ba67a85e67`
- `model-inputs/birthing/profiles/README.md` — `a7b035e35cdcd245aaeb3a8717ef98dbd94e208b1f933abcb4a2a2898c17a9de`
- `model-inputs/birthing/profiles/generic-synthetic-v1.json` — `7b4226035b70a7d17212552e80429bb99e258f4d269f15e4b97b95ae2e2e3766`

The fixture remains explicitly synthetic. No distribution, clinical target, eligibility criterion, staffing recommendation, event-time hazard or calibration claim is inferred. The unchanged profile hash is recorded above.
