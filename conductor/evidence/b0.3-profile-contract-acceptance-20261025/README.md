# B0.3 generic birthing profile contract — acceptance receipt

**Accepted:** B0.3 contract-test scope only. B0.4 phase review remains open.

- Acceptance source/review head: `056670b5bdd70d1fcd757a9ad94e0c488c87897f`
- Acceptance packet: `B0.3.profile-contract-acceptance`; packet SHA-256 `99b87ef5da66d868e7a5076fd97691141c4ebdd40bb6f5afdd480276c785a05e`
- Implementation receipt SHA-256: `bdec9df6c8815eec8cf1e77988eaeac1bfac0af342d1a7627bb920c1cf16cddd`
- Review/fix receipt SHA-256: `fca5e125d6faa23187a34021510531f2cf685ce5223890960d17a9f09f41230a`
- Test file SHA-256: `7038a19789e15b71953047de583b5cda4fd2ad702c07534c2f397c2f7733ced7`
- Unchanged generic profile SHA-256: `7b4226035b70a7d17212552e80429bb99e258f4d269f15e4b97b95ae2e2e3766`

The accepted B0.3 work adds 16 focused Python 3.15.1 tests for versioned structural shape, units, numeric provenance/ranges, route conservation, source-inventory hash provenance, and explicit unknown population composition, event-time inputs, staffing rules, clinical criteria, policy targets, uncertainty and unresolved correlations. Negative controls cover invalid fields, negative values, inconsistent totals, missing provenance and erased evidence limits. A review fix made all four unresolved correlations and all eight future-policy provenance requirements exact assertions.

No profile or runtime code changed. This acceptance does not approve the Birthing specification, select a jurisdiction/site policy, establish empirical calibration, clinical validity or operational readiness. `spec_approved` and `implementation_started` remain false. B0.4 is next.

## Executed evidence

Working directory: repository root; interpreter: repo-local `.artifacts/b0.3-profile-contract/venv/bin/python` (Python 3.15.1); seed: not applicable. Test log is preserved at `.artifacts/b0.3-profile-review-fixes/focused.log`.

| Command | Exit | Output evidence |
| --- | ---: | --- |
| `.artifacts/b0.3-profile-contract/venv/bin/python -m unittest discover -s tests -p test_birthing_profile_contract.py -v` | 0 | `.artifacts/b0.3-profile-review-fixes/focused.log; sha256=08473d288bb40c1c9a9cf0ca90cba53b97ea8779b7802da2757dd93eadda2f93` |
| `.artifacts/b0.3-profile-contract/venv/bin/python tools/tasks.py build` | 0 | `Built 387 task records
; sha256=e995e397ebfbbf4c14f2bf0fa41652400887c35b3d0948d7e483082f01b49dd6` |
| `.artifacts/b0.3-profile-contract/venv/bin/python tools/tasks.py check` | 0 | `387 task records: full coverage, prerequisites and DAG valid
; sha256=8b7ae8cd898e3630ef2f355085f5638d796bd5251b033edb4d9d9f26d9952edb` |
| `git diff --check` | 0 | `empty stdout; sha256=e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |

The task catalog rebuilt to 387 records; its dependency check passed. The accepted B0.3 entry has dependency B0.2; B0.4 remains unchecked. B1.1 requires both B0.4 and A5.4.


Repository integrity diagnostic: `python3.15 tools/context.py check` exited 1 with 17 inherited findings (the recorded Conductor submodule pin drift and 16 unavailable historical ignored `.artifacts` logs). It reported no broken link for the B0.3 receipts. This broad baseline issue is recorded but does not block the scoped B0.3 task acceptance.
