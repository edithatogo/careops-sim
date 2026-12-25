# B0.3 profile contract tests — implementation receipt

Status: `ready_for_review`; B0.3 is not accepted and its plan checkbox remains open.

- Task/packet: `B0.3` / `B0.3.profile-contract`
- Date: 2026-10-25 (Australia/Brisbane)
- Source base: `389605efa3b6dc7b782169e54d077773c6ac13e7`
- Bound packet SHA-256: `520d20ae3d2a6ea8014d1551e6e75ba13466eb074d407560d942c8c298df9957` (local packet `.artifacts/packets/B0.3.profile-contract.json`)
- Python: `${PRIVATE_VOLUME}/appdata/local-dotdir/share/uv/python/cpython-3.15.1-macos-aarch64-none/bin/python3.15` — Python 3.15.1
- Focused test file SHA-256: `b340a36a255a08b3a99a45661b221fb05539eb9f6c88d1b237e29b9951cb247e`
- Unchanged profile SHA-256: `7b4226035b70a7d17212552e80429bb99e258f4d269f15e4b97b95ae2e2e3766`

The tests check exact top-level v1 shape, version, numeric units/evidence/source/applicability, nonnegative fixture counts, route-quota conservation, the source inventory provenance hash, unknown population composition and event-time inputs, unknown staffing rules and clinical criteria, unselected policy targets, uncertainty, unresolved correlations, identifiability, and prohibited interpretations. Fifteen cases include negative controls for invalid version/shape, altered provenance, negative counts, inconsistent totals, missing provenance, wrong units, and erased unknown/correlation limits. No profile values, runtime code, dependencies, or task registry were changed.

## Executed checks

Working directory: repository root; seed: not applicable (contract tests only). Logs are local ignored artifacts under `.artifacts/b0.3-profile-contract/`.

| Command | Exit | Result | Log SHA-256 |
| --- | ---: | --- | --- |
| `.artifacts/b0.3-profile-contract/venv/bin/python -m unittest discover -s tests -p test_birthing_profile_contract.py -v` | 0 | 15 focused unittest cases passed | `21fbfa63e64add909dfd874f3c037e63eabc9704454b9a1a9a8a4469a51afbbb` |
| `.artifacts/b0.3-profile-contract/venv/bin/python tools/tasks.py check` | 0 | 387 task records; prerequisites and DAG valid | `8b7ae8cd898e3630ef2f355085f5638d796bd5251b033edb4d9d9f26d9952edb` |
| `git diff --check` | 0 | git diff --check passed | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |

Bound input SHA-256s:

- `AGENTS.md` — `59539b2665459bff3ed7a8e8fa835ea1ab6263794e60b7a3a17babc816088ec8`
- `conductor/tracks/birthing_suite_delivery_20261020/spec.md` — `dac9620976b031f9faf0b7bc08975d2df49556989b23587a11ef10fc68c665eb`
- `conductor/tracks/birthing_suite_delivery_20261020/plan.md` — `19dc6cdfd9ee7b89e061bd67f06c94831567995d8ada0fc6278809daf6e0a719`
- `conductor/tracks/birthing_suite_delivery_20261020/test-matrix.md` — `a74dd69aad568def2e38a26159d03f947374a9b62b85759c7a1ed3ba67a85e67`
- `conductor/tracks/birthing_suite_delivery_20261020/agent-contract.md` — `5b5a72947ed22974d6f2c8caf027af1d812bb7ba9dec2e7d9f32e1d284b33539`
- `model-inputs/birthing/profiles/README.md` — `a7b035e35cdcd245aaeb3a8717ef98dbd94e208b1f933abcb4a2a2898c17a9de`
- `model-inputs/birthing/profiles/generic-synthetic-v1.json` — `7b4226035b70a7d17212552e80429bb99e258f4d269f15e4b97b95ae2e2e3766`
- `tests/test_ed_profile_pack_schema.py` — `1bf420734bdab8d5746546da2a3e946e4b87d206cb42ab16229eeabf02a5d352`

The B0.2 receipt documents inherited context-check findings (pinned Conductor submodule drift and missing historical ignored logs). This B0.3 attempt did not rerun that broad check. The task catalog and changed-file whitespace checks passed.

Coordinator review and integrated-head verification are required before acceptance. These contract tests do not establish runtime, empirical, clinical, jurisdictional, or operational validity.
