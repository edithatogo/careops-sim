# B0 phase review and acceptance

Status: **B0.1–B0.4 accepted** at the evidence/profile contract boundary. This phase does not implement the birthing runtime or approve the specification.

- Review base/head: `3dbd89c1e476eb673c9a8f8fcb7b08e57b888241`
- B0.1 source/version evidence inventory: [receipt](../b0.1-primary-perinatal-evidence-20261025/README.md)
- B0.2 generic synthetic profile: [receipt](../b0.2-generic-synthetic-profiles-20261025/README.md)
- B0.3 profile contract acceptance: [receipt](../b0.3-profile-contract-acceptance-20261025/README.md)
- B0.3 review and applied fix: [receipt](../b0.3-profile-contract-review-20261025/README.md)

## Verification

Working directory: repository root. The focused suite used the repo-local Python 3.15.1 venv. No seed applies to contract tests. Exact command logs are retained under `.artifacts/b0-phase-review-20261025/`.

| Command | Exit | Result | Artifact | SHA-256 |
| --- | ---: | --- | --- | --- |
| `.artifacts/b0.3-profile-contract/venv/bin/python -m unittest discover -s tests -p test_birthing_profile_contract.py -v` | 0 | 16 contract tests passed at the B0.3 accepted source head | `.artifacts/b0-phase-review-20261025/focused.log` | `5cd4bbb85312369dc8d9fc6db32222764ea6e5278eea46d843f5af1c8839eb69` |
| `.artifacts/b0.3-profile-contract/venv/bin/python tools/context.py check` | 1 | 17 inherited findings: one Conductor submodule pin drift and 16 missing historical ignored `.artifacts` logs; no B0 receipt links are broken | `.artifacts/b0-phase-review-20261025/context-check.json` | `003f07a25b0414f6f5031092aa5f74cc6664b6afe265c13e9fb7f8805689b66f` |
| `.artifacts/b0.3-profile-contract/venv/bin/python tools/tasks.py build` | 0 | Rebuilt plan-derived catalog | `.artifacts/b0-phase-review-20261025/tasks-build.log` | `e995e397ebfbbf4c14f2bf0fa41652400887c35b3d0948d7e483082f01b49dd6` |
| `.artifacts/b0.3-profile-contract/venv/bin/python tools/tasks.py check` | 0 | 387 task records; prerequisites and DAG valid | `.artifacts/b0-phase-review-20261025/tasks-check.log` | `8b7ae8cd898e3630ef2f355085f5638d796bd5251b033edb4d9d9f26d9952edb` |
| `git diff --check` | 0 | No whitespace errors | `.artifacts/b0-phase-review-20261025/diff-check.log` | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |

B0.3 preserves unknown population composition and event-time inputs, unselected policy targets and clinical criteria, explicit units/provenance, uncertainty, all named unresolved correlations, and identifiability limits. Numeric values remain synthetic fixture controls. No jurisdiction/site target, population estimate, clinical recommendation, hazard, empirical calibration, or operational conclusion is made.

The generated task DAG confirms B1.1 depends on A5.4 and B0.4; both prerequisites are accepted. B1.1 is next. `spec_approved=false` and `implementation_started=false` remain unchanged. B7 still requires A6, and A7.1 remains gated on B7.4.


Source SHA-256s:

- `tests/test_birthing_profile_contract.py` — `7038a19789e15b71953047de583b5cda4fd2ad702c07534c2f397c2f7733ced7`
- `model-inputs/birthing/profiles/generic-synthetic-v1.json` — `7b4226035b70a7d17212552e80429bb99e258f4d269f15e4b97b95ae2e2e3766`
- `conductor/evidence/b0.3-profile-contract-acceptance-20261025/README.md` — `8eb2dc46bc2563e8aa54a382c3b5a052c0a7d35e824459ff16180cf94a118697`
- `conductor/evidence/b0.3-profile-contract-review-20261025/README.md` — `fca5e125d6faa23187a34021510531f2cf685ce5223890960d17a9f09f41230a`
