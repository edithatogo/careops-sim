# B0.2 — Generic synthetic versioned profile

**Status:** Accepted at review head `9b12b21` as a generic synthetic profile artifact only. It establishes no clinical defaults, empirical calibration, policy applicability, site profile, runtime implementation, or operational acceptance.
**Date:** 25 October 2026 (Australia/Brisbane).
**Implementation commit:** `145772ab2acc8769070f6870e52cda8aac53a1e3`.
**Review-fix base:** `145772ab2acc8769070f6870e52cda8aac53a1e3`.
**Review-fix packet:** `.artifacts/packets/B0.2.profile-review-fix.json` (SHA-256 `9cc982826ccc30c18a4a471d319f1f479139e0d4258bd3667fbb8406e3caa812`).

## Review finding and resolution

The first review found that the profile labeled its episode count synthetic but did not explicitly preserve missing population-composition distributions. The profile now sets `population.composition_distributions.status` to `unknown`, keeps `values` null, records that no target population/attributes/denominators are configured, and states the source limitation. No demographic or clinical distribution is inferred.

## Deliverable

- Versioned profile: `model-inputs/birthing/profiles/generic-synthetic-v1.json` (SHA-256 `7b4226035b70a7d17212552e80429bb99e258f4d269f15e4b97b95ae2e2e3766`).
- Field guide: `model-inputs/birthing/profiles/README.md` (SHA-256 `a7b035e35cdcd245aaeb3a8717ef98dbd94e208b1f933abcb4a2a2898c17a9de`).
- Original implementation packet: `.artifacts/packets/B0.2.versioned-profiles.json` (SHA-256 `8c1220f78a8ee346e34209d1977f1a6b53e9ee35fdf89f922a30b253c14d4387`), bound to `dbb28c199b4b461918124604c911fa190538c216`.
- Bound inputs: `spec.md` `dac9620976b031f9faf0b7bc08975d2df49556989b23587a11ef10fc68c665eb`; `plan.md` `573d726104b6544b1229e60e6d0d6607167dac29117db71e68df2b9febb8df65`; B0.1 evidence inventory `b44b8130248369b8adb772d5ebda5044acd4fed63414faa0507df37bf052331c`.

The profile provides synthetic episode counts, branch quotas and role counts with units, derivation and fixture-only applicability. Eligibility enables software pathways only; clinical criteria are null/unknown. No jurisdiction or site was selected, so policy targets are an empty list with status `not_selected`. No current policy edition was declared applicable or encoded. Reuse for a jurisdiction or service requires selecting the exact scope and rechecking the current official policy edition and clock semantics. No location is inferred from the host timezone.

Event-time hazards, durations, staffing delays, population composition and correlations remain unknown. Aggregate statistics and normative guidance are not used as person-level hazards or distributions. Synthetic values do not imply prevalence, route frequency, safe staffing, clinical eligibility, prediction, calibration, or acceptance.

## Executed review checks

| Command | Exit | Result |
| --- | ---: | --- |
| `python3.15 -m json.tool model-inputs/birthing/profiles/generic-synthetic-v1.json` | 0 | Profile parses as JSON. |
| `python3.15 -c <review assertions>` | 0 | Population composition is explicitly unknown with null values and provenance gap; policy targets remain unselected and event-time inputs remain unknown. |
| `python3.15 tools/tasks.py packet-check .artifacts/packets/B0.2.profile-review-fix.json` | 0 at bound base | Review-fix packet was valid before edits at base `145772ab2acc8769070f6870e52cda8aac53a1e3`. |
| `git diff --check` | 0 | No whitespace errors reported. |

The original implementation packet passed validation at its bound base before the implementation commit. On later review, its base check correctly reports drift because the implementation commit advanced HEAD; it was not treated as post-commit acceptance evidence. `python3.15 tools/context.py check` exits 1 with 17 repository-integrity findings: one pre-existing Conductor submodule pin drift and 16 missing historical ignored `.artifacts` logs, matching the B0.1 baseline; no B0.2 link is reported broken. No runtime test suite was run for these data/documentation-only changes. B0.3 schema/provenance/range tests remain outstanding.
