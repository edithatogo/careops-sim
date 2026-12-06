# HHS spatial integration evidence

Explicit user assignment: complete HHS Infra Track 4 under provisional criteria,
verify CareOps-Sim integration/recovery and merge completed work. Owner chat
01a187a3-d624-7082-8736-99209fa8720f; consumer base c8ac417; Kairos gitlink
07410266bf54b6f73c59db2f8cbfbc5697c53734. The adapter occupies its own optional
workspace; root Cargo, ED/core sources and pins are unchanged because an active
R11.2 lane owns them. The main local checkout's unrelated divergence is preserved.

## Executed qualification

- Producer Python 3.15.1 generated fictional base, corrected and unavailable
  packages. Rust 1.99.1/Arrow-Parquet 60.0.0 decoded exact IDs, labels, WKB bytes,
  source/revision/frame metadata, correction history and graph topology.
- Nine Rust tests pass with zero skips/retries; include eleven malformed Parquet
  variants, schema/physical flag/frame/identity rejection, corruption, symlink,
  partial transfer, unavailable graph, explicit access policy and disconnection.
- A 3+4 source-unit route returns 3.5 seconds through the actual CareOps Micro
  movement API at explicitly assumed scale 1 and speed 2; reverse traversal agrees.
  Scale 2 returns 7 seconds. Scale/speed/acceptance are explicit, never inferred.
- Failed replacement preserves the active model. Changed-label revision loads,
  and checkpoint restore returns the original revision/null label unchanged.
- `cargo fmt --check`, targeted `cargo clippy --locked --all-targets -- -D warnings`
  passed. LLVM coverage: 95.62% lines overall, 95.42% library and 100% CLI lines.
  Homebrew Rust lacks its bundled llvm-profdata path; explicit compatible LLVM
  23.1.4 tools read the Rust LLVM 23.1.3 profiles successfully. Initial failure
  and successful readback remain in local ignored evidence.

Commands are the README commands plus `cargo llvm-cov --package careops-hhs-spatial
--locked --summary-only` with the adapter manifest and explicitly selected LLVM
binaries. Private detailed logs are under `.artifacts/hhs-spatial`; only fictional
fixtures and this summary belong in source control. No hospital geometry or raw
producer evidence is included. Exact synthetic manifest hashes are retained in
`integrations/hhs-spatial/tests/fixtures/hashes.json`.

## Review and limits

Reviewed the optional dependency boundary, manifest/file checks, Arrow column/null
contracts, geometry preservation, route orientation and explicit policy, immutable
replacement and checkpoint identity. The adapter uses CareOps source through a
normal path dependency, not copied source or a stand-in. WKB remains opaque in
Rust; this adapter does not independently reconstruct geometry or recalibrate
physical units. The accepted producer supplies that provisional geometry contract.
No simulator scheduler, Kairos source/pin, site-resource policy or live UI is
changed. Physical and operational acceptance remain false. The parent scheduler's
other workstreams and acceptance gates are unchanged.
