# B0.1 — Primary perinatal evidence inventory

**Status:** Evidence inventory complete for B0.1. No simulation parameters or profiles are accepted by this receipt.
**Accessed:** 25 October 2026 (Australia/Brisbane).
**Scope:** Public official Australian and Queensland sources; no restricted unit records were requested, received, or analyzed.

## Findings

The sources reviewed provide population collections, public aggregate reports, selected indicators, and normative guidance. They do not provide a public, qualified longitudinal dataset with the individual event times, risk sets, censoring and repeated observations needed to estimate the birthing model's patient-level progression hazards and event-time correlations. AIHW unit-record access is restricted and requires the relevant approvals/permissions; no access is assumed here.

Accordingly, public proportions, counts, guideline thresholds and population rates must not be used as individual time-to-event hazards. Any progression/duration, staffing-delay, service-intervention or correlation input without a separately qualified source remains explicitly **synthetic** or **unknown**. This task does not establish a clinical default, prediction, site profile or operational acceptance.

## Source inventory

| Authoritative source and edition | Scope, unit and public evidence | Use and limits for this model |
| --- | --- | --- |
| [AIHW National Perinatal Data Collection (NPDC)](https://www.aihw.gov.au/about-our-data/our-data-collections/national-perinatal-data-collection), collection metadata v8.0 (page updated 11 Dec 2025); [2023 Quality Statement, METEOR 808591](https://meteor.aihw.gov.au/content/808591) | Population perinatal collection from state/territory birth notifications; temporal coverage listed as 1991–2023. Scope includes live births and stillbirths at 20+ weeks or 400+ g, with Victoria/WA definitional nuances. Public reports/summary tables are available; restricted unit-record access is subject to approval/data-custodian restrictions. Final 2023 data were published 31 July 2025, 19 months after the collection period. | Source for national denominators and aggregate outcome summaries, not an accessed patient event history. The quality statement warns that some ACT 2023 data may be unavailable/incomplete after the new digital-system extraction and advises caution across years/jurisdictions. NPDC stillbirth/neonatal-death fields are preliminary; use NPMDC for more complete mortality reporting. |
| [Australia’s mothers and babies](https://www.aihw.gov.au/reports/mothers-babies/australias-mothers-babies/contents/about) and [data updates](https://www.aihw.gov.au/reports/mothers-babies/australias-mothers-babies/contents/technical-notes/data-updates) | AIHW web report consolidating pregnancy, birth and maternal/baby outcomes from NPDC and related collections. Most report content was updated with 2023 NPDC data in July 2025; the 2023 NPMDC stillbirth/neonatal-death dashboard was first released in February 2026. | National/report-level summaries and selected stratifications. Report updates have distinct dates and underlying collection versions; do not treat the page's latest update as one uniform data edition or as person-level longitudinal data. |
| [National Core Maternity Indicators (NCMI), summary](https://www.aihw.gov.au/reports/mothers-babies/national-core-maternity-indicators/contents/summary) and [about](https://www.aihw.gov.au/reports/mothers-babies/national-core-maternity-indicators/contents/about) | Report updated 24 Oct 2025; 13 currently reported indicators cover data for most women who gave birth in Australia from 2004–2023, across antenatal, labour/birth and outcome topics. | Cohort-defined measures of care activity/outcomes and their trends. Indicator percentages are not individual hazards, transition rates or within-person duration distributions. Cohort definitions and denominator must accompany any later reuse. |
| [Queensland Perinatal Data Collection (QPDC)](https://www.health.qld.gov.au/dsb/collections/pdc), page updated 2 Apr 2026 | Queensland collection covers births in Queensland. The page lists the 2026–2027 PDC Manual as the current “NEW” reference-year manual, alongside prior editions and file formats. | The manual/file format define collection fields and reporting conventions; they are not observed distributions or public microdata. Verify the applicable reference-year manual and any permission before using a field or dataset. |
| [Perinatal Statistics — Queensland 2022](https://www.health.qld.gov.au/dsb/peri), final report released Sep 2024 | Public report tables include counts and proportions with distinct mother/baby denominators, plus antenatal, labour/delivery, transfer and outcome topics. | Queensland aggregate descriptive evidence with a 2022 reference period, not an individual longitudinal path or a current site-level service-time distribution. Keep mother, baby, birth and episode denominators distinct. |
| [National Perinatal Mortality Data Collection (NPMDC)](https://www.aihw.gov.au/about-our-data/our-data-collections/national-perinatal-mortality-data-collection-npmdc), metadata v15.0 (page updated 16 Mar 2026); [2023 quality statement, METEOR 816899](https://meteor.aihw.gov.au/content/816899) | Death-specific collection covering 2013–2023; captures stillbirth/neonatal death timing, causes and investigations. Public summary tables exist. Unit-record access requires ethics approval and/or agreement of relevant data custodians; charges may apply. | Mortality-specific evidence, not the full cohort of labour progression and service interactions. Do not infer denominators, survival hazards or correlations from death-only summaries. |
| [ABS Births, Australia, 2024](https://www.abs.gov.au/statistics/people/population/births-australia/latest-release), released 15 Oct 2025 | 292,318 registered births in reference year 2024. Statistics are based on registration year, not necessarily occurrence year; ABS notes processing-time/backlog changes affect year-to-year comparisons. | Population/registration context only, not a clinical birth episode, mother record, admission or care pathway. Do not merge registration and occurrence denominators without an explicit reconciliation. |
| [Queensland Clinical Guidelines: Maternity and Neonatal](https://www.health.qld.gov.au/qcg/publications), guideline page updated 25 Sep 2026; [QCG current work/update history](https://www.health.qld.gov.au/qcg/news), updated 21 Oct 2026 | Current Queensland normative clinical guidance has guideline-specific amended/review dates; the current-work page records September/October 2026 updates including prolonged/obstructed labour. | Policy context only. It does not establish empirical frequencies or patient hazard curves. B0.2 must select an exact applicable jurisdiction/guideline edition and retain its section/version before encoding any policy target. |

## Evidence interpretation and gaps

- The public materials inspected are primarily counts, proportions, cohort indicators and mortality summaries. Their populations and units differ: pregnancy/mother, birth/baby, registered birth, and death record are not interchangeable.
- Annual population summaries do not expose the individual sequence and observation windows needed for onset-to-transition hazards, competing-risk timing, individual correlations, censoring-aware durations or care-delay distributions. The restricted-data routes are not evidence of access or permission.
- Collection/report versions are not uniform: NPDC's latest listed data end in 2023; ABS 2024 is registration-year data; Queensland's currently listed PDC manual is reference year 2026–27; clinical-guideline editions change independently.
- No values from the earlier illustrative timing/parity examples are promoted to constants. Missing evidence is retained as unknown or as a clearly labeled synthetic scenario assumption; it is not filled with a national average or guideline threshold.
- B0.1 does not choose a population, route mix, staffing ratio, eligibility rule, timing target, hazard, correlation or clinical profile. Those decisions remain for B0.2 with exact profile provenance and applicability.

## B0.2 handoff

Build only versioned, provenance-bearing profile fields whose source, edition, unit, jurisdiction/site applicability and meaning can be verified. Preserve unknown fields and separate observed aggregate summaries from synthetic event-time inputs. Recheck the exact current guideline edition at use. If no authorized longitudinal source supports a duration/hazard, keep it synthetic and document its assumptions and uncertainty; do not describe the profile as empirically calibrated.

## Provenance and execution record

- Source pages were reviewed live on 2026-10-25; no external files were downloaded or archived. Dynamic pages should be reopened and their version/update date rechecked at B0.2.
- Bound task: B0.1.primary-perinatal-evidence; source base commit: 9823aa19e1e78ef6ca139b93277b78d40321b12f; Python: Python 3.15.1; RNG seed: not applicable (no simulation run).
- Bound packet SHA-256: 043816733e488203ddd86d77111d441f6756d317b751fbfd66852712495667da; local packet path: .artifacts/packets/B0.1.primary-perinatal-evidence.json.
- The packet records SHA-256 for each of the 11 bound repository inputs. These hashes bind task contracts and coordination state at preparation; subsequent task-state edits intentionally change some inputs.
- Runtime/unit/integration tests: not run; this evidence-only task changes no runtime or profile code.
- Evidence artifact: this README; SHA-256 will be recorded in the track handoff after the final content write.

### Executed local validation

- python3.15 --version — exit 0: Python 3.15.1.
- python3.15 tools/tasks.py build — exit 0: Built 387 task records.
- python3.15 tools/tasks.py check — exit 0: 387 task records; full coverage, prerequisites and DAG valid.
- git diff --check — exit 0; no output.
- python3.15 tools/context.py check — exit 1 with 17 existing repository-integrity findings: the pinned Conductor submodule revision differs from the recorded revision, and 16 historical evidence links point to absent local .artifacts logs. No B0.1 receipt, registry or resume-state link was reported broken; the task DAG and diff checks pass.

### Bound input SHA-256 values at packet preparation

- AGENTS.md: 59539b2665459bff3ed7a8e8fa835ea1ab6263794e60b7a3a17babc816088ec8
- conductor/tracks/birthing_suite_delivery_20261020/spec.md: dac9620976b031f9faf0b7bc08975d2df49556989b23587a11ef10fc68c665eb
- conductor/tracks/birthing_suite_delivery_20261020/plan.md: 96c19054a72100f7ffa4681e78f8137700f01ed423b530e62b7f4cbb6cd7ce50
- conductor/tracks/birthing_suite_delivery_20261020/test-matrix.md: a74dd69aad568def2e38a26159d03f947374a9b62b85759c7a1ed3ba67a85e67
- conductor/tracks/birthing_suite_delivery_20261020/agent-contract.md: 5b5a72947ed22974d6f2c8caf027af1d812bb7ba9dec2e7d9f32e1d284b33539
- conductor/tracks/birthing_suite_delivery_20261020/handoff.md: 443247d3b626e67fea05e6c13e59718a3a0e313ea5aa3e1b7277ad3b773a8ef8
- conductor/current-state.json: c284beede58b9f29b5f116f4dfc860dedebd7f3432bbd1c663f41edb342b66c8
- conductor/tracks.md: 2b36c604b67a556f8966c186df025f02785c80b626c3b35d9d72740ec03daadb
- conductor/execution/tasks.json: 4ea22f1731a9a0ee5d4bafd0cd862d40f8c7579fbdea0a9f23b5c1e137ad5e02
- conductor/tracks/birthing_suite_delivery_20261020/index.md: 8c772f6538286d24b37f52b2b8e69e7ad01822cf973867da022378d958a53dc8
- conductor/tracks/birthing_suite_delivery_20261020/metadata.json: 320c8aa43c9dc904edda507e58c7dfd28bf27dec7b04df10dd3bcb00a6a184d7
