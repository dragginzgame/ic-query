# Query supplier provenance

Use the [setup guide](setup.md) to prepare the current checkout. This page retains the supplier adoption and tooling records for their stated revisions.

## Certificate-time supplier

The selected delivery is topology 0.108.0 and CLI 0.105.10 to crates.io
and GitHub. Registry inspection on 2026-11-16 confirmed non-yanked Platform
0.34.7, Protocol 0.2.6 and Types 0.21.2. That delivery selected these registry versions;
no sibling checkout is required. The unchanged SNS shell is outside this batch.

Query and the CLI share published Types 0.21.2 with Protocol and certificate
authentication. Legacy Types 0.20.4, Platform 0.33.7, Agent and their identity/class
bridges are retired. The optional canister-signature and native-signed features
are not selected. The thiserror requirement remains compatible at 2.0.18.

The current hard cut adapts the supplier's delivered patch and 313-frame corpus
at revision `53efb18ccd31f4ed7ec6f611488fe27820fbd0ef`, resolving the fixture gap
in [Platform #10](https://github.com/dragginzgame/ic-platform/issues/10).
Query owns the fixed endpoint, pinned mainnet root/subnet, 20-second whole-read
deadline, 1 MiB message limit and 300-second ingress expiry. Platform authenticates
under explicit 300-second past/60-second future windows for certificate and
delegation timestamps. Redirects, proxies and transport retries are disabled.
Progress retains its stricter 4096-node final verification budget and distinct
signing/delegation times. Other native reads allow 16384 tree nodes, depth 64,
128 KiB delegation bytes and 4096 canister ranges. Retained reports stay schema 1;
public Rust supplier/error identities require consumer migration at topology 0.108.0.

On 2026-11-16 the hard cut passed 187 topology/CLI tests (139 topology, 22 CLI
unit and 26 process), strict all-target Clippy and Rustdoc with denied warnings
on Linux x86-64. Both package archives were created with `cargo package --locked
--offline --allow-dirty --no-verify`; inspection confirmed the topology archive
includes the corpus, replay helper and pinned root. Archive creation is not
archive build verification or publication. The product graph selects exactly
one Platform/Protocol/Types cohort and no Agent; no private fixture or direct
Query Candid dependency remains. Upstream transport dependencies remain owned
by Platform. The pinned root was byte-compared with the previous transport's
mainnet trust key. A live node-signature-verified query resolved the ICP ledger to
the NNS subnet at Unix second 1794861868, without claiming result certification.
Two live root-subnet progress observations advanced by 873878127 nanoseconds;
both passed certificate-time admission. These are bounded smoke observations,
not uptime evidence. Formatting, local links and tooling admission also passed.
macOS and publication qualification remain separate.

The following validation and probe records describe earlier selections, not the
current hard-cut qualification.

The registry adoption passed the complete local Linux validation stages on
2026-11-16: strict all-target Clippy, Rustdoc, 184 tests, formatting, local
documentation links and snapshot/Cargo admission. This qualifies the registry
graph and offline report contracts; hosted macOS checks and live network reads
remain separate evidence. Registry metadata contained no external path suppliers.
That validation used Host Text 0.76.0 and Toko Tooling 0.44.5. The subsequent
requested tooling adoption selects Host Text 0.77.2 and Toko Tooling 0.44.8;
its focused CLI and tooling checks are separate from that earlier release gate.
The adoption passed all 48 CLI unit/process tests, strict all-target CLI Clippy,
formatting, documentation links and snapshot/Cargo admission on Linux x86-64.
The supported updater also admitted the selected host and Rust developer tools.

Prepared topology 0.108.0 and CLI 0.105.10 archives passed a combined
`cargo publish --dry-run --locked --allow-dirty -p ic-topology -p ic-query-cli`
on 2026-11-16, including verification of the CLI against the packaged topology
crate. Final-version CLI process tests and documentation admission also passed.
No upload or Git delivery occurred in that earlier preparation. The current
[release adapter](releases.md) now exposes the required shared release and
publication entrypoints; final source and archive admission occur during delivery.

The subsequent registry update to Platform 0.34.6, Protocol 0.2.5 and Types
0.21.2 passed all 184 topology/CLI tests, strict all-target Clippy, formatting,
documentation links and snapshot/Cargo admission on Linux x86-64 on 2026-11-16.
Only these three supplier packages changed in the lockfile. Adoption remains
partial: legacy Platform 0.33.7 still supplies transport, remaining readers and
fixture encoding, and the portable-fixture issue below remains open.

The earlier Platform 0.34.5 / Protocol 0.2.4 hard-cut probe compiled topology
and the CLI against registry packages on Linux x86-64, with one Types 0.21.1 and
no Agent or legacy Platform edge. It adapted the supplier's
[consumer patch and qualification](https://github.com/dragginzgame/ic-platform/blob/1e92703bc803b81dbe1e3d815fd1077d440d62b4/docs/qualification/query-hard-cut.md)
in disposable validation storage only; the working implementation is not migrated.
The supplier patch requires its unpublished `engine-view-consumer` fixture crate
for availability, prices, engine and placement tests. Removing that sibling
dependency makes test compilation fail with unresolved fixture imports. Completing
the cut requires portable fixture inputs or a published supplier fixture API,
tracked in [Platform #10 — Provide portable fixtures for Query's registry-only Platform hard cut](https://github.com/dragginzgame/ic-platform/issues/10),
then qualification here; the supplier's passing local-path run does not establish
registry-only consumer qualification. Do not retain the legacy dev dependency,
import a direct Candid dependency or remove regression coverage to bypass this gap.

The earlier local identity migration passed 184 workspace tests and strict all-target Clippy
on Linux x86-64. The supplier's subsequent 0.34.1 version alignment is requalified
through focused progress tests and Rustdoc. This does not qualify the moving
sibling checkout on macOS or for delivery. Existing report schemas and raw
principal bytes are preserved; Rust identity consumers must align Types and rebuild.
Live read-only checks with local Platform 0.34.1 resolved the ICP ledger to the
NNS subnet and authenticated two advancing NNS state times on 2026-11-16. These
check the legacy Registry/new certificate boundaries, not all live report sources.

## Tooling provenance

Independent groups own their release notes in `releases/<group>/CHANGELOG.md`;
root `CHANGELOG.md` is the navigation index and includes a short `▶️ Try it`
section identifying the affected CLI group/version. Keep setup, runnable commands
and expected results directly in that root quick start, with detailed examples
in the [CLI ledger](../../releases/cli/CHANGELOG.md), using actual public IDs.
This follows the installed baseline and its pinned
[group changelog policy](https://github.com/dragginzgame/toko-tooling/blob/5dd76be2840958cdb8c00f7d34f0a40e4a9e718c/rules/changelogs.md#release-group-changelogs-and-shared-history).

The current checkout selects Toko Tooling **0.47.0**. The exporter verified
the crates.io archive against the lockfile and refreshed the 0.46.10 snapshot.
`make deps-list` lists the four product groups from the root workspace.
The publication adapter resolves relative evidence paths independently of
`CDPATH`. A local CLI `publish-check` with a conflicting directory in `CDPATH`
wrote selection evidence under the checkout and stopped at source admission.
The release-dispatch fixture checks that Cargo receives the caller's network
setting without added offline flags. The native reuse fixture checks
that the stage runner refuses a network mode supplied only by the stage or one
that conflicts with the caller. The
[Wasm gate review](../../TOKO-TOOLING.md#wasm-target-guards) found no
target guards in Query's Rust source, Cargo manifests or build configuration.
The existing `cfg` predicates select unit-test modules and the umbrella's
optional exports. The workspace Clippy table allows the blank line required
after the mainnet read adapter headers. The current archive SHA-256 is:

```text
acd5426e8fe16b4e8c36ae3134a807f29d2b6a245ef06bae1b4efb39a3a7149a
```

On 2026-11-21, `make qualify-release-reuse` passed on Linux using the working
lockfile in `target/reuse-qualification/sequence.zJzRTN`. The fixture rejected
a stage-only Cargo network setting before product admission, then admitted the
original caller environment. Topology executed product validation and SNS,
umbrella and CLI reused it. The recovery checks and final readmission passed.

The [receipt](../../.toko-tooling.snapshot) records the selected roots and
all required executable companions: baseline, canonical root files, CI tool
installer, documentation link checker, download-cache action, common Make
interface and Cargo dependency Make interface. The common interface brings the
LOC reporter. Reference documents and producer regression suites stay upstream.
The current selection includes the pre-commit hook and 85 installed payload files,
including `SetupDiagnostics.pm`, the explicitly selected Rust toolchain preparation
helper and its workspace-version reader companion.
Release/publication runners and source/receipt admission remain selected.
The unused standalone package-provenance entrypoint was retired through the
authenticated exporter after tracing Make, CI, hooks, scripts, documentation and
shared companion declarations. Publication still uses `scripts/release.sh
publication` for source/tag admission, then the shared Cargo publication adapter
and runner for locked package verification and upload. No new duplicate archive
check was added. This resolves
[Query #5](https://github.com/dragginzgame/ic-query/issues/5).
The earlier 0.45.0 exporter updated grouped candidate preparation, Cargo metadata
admission and the shared proof runner. Invocation-local TOML reuse compares full
input bytes; fresh graph checks remain around mutations. Streaming input hashes
and reduced canonical serialization preserve proof custody. Detailed runner
spans now separate observation, lookup and custody work. These are the supplier
changes requested in Tooling #390 and Tooling #391. Query adds no local
cache or alternate metadata/proof implementation.
Local adoption checks passed snapshot/member/lock admission, installed tool
checks, documentation links and all 31 release-wiring assertions. The native
four-group fixture at `target/reuse-qualification/sequence.6Mr23i/` passed with
126/55/52/50s validation intervals (topology/SNS/umbrella/CLI): topology executed
the product checks and the other groups reused its proof with unchanged candidate
identity. This run used the working lockfile's Platform 0.34.15 and bytes 1.12.2;
it is not a controlled comparison with the earlier Platform 0.34.14 profile or
an actual deployment measurement. Metadata delivery was simulated locally.
The setup/recovery portion resumed in the same fixture after the sandbox refused
the shared tool-store installation lock; broader filesystem access admitted that
setup without repeating the completed group sequence. It passed prepared-tool
and check-only recovery, isolated CLI selection, missing/tampered evidence
refusal, seal-output recovery, corrupted-proof re-execution, environment
invalidation and failed-product refusal/recovery. Final complete admission reused
the original product proof in 46s. No tag, push or registry upload ran.
The new flow guidance matches the development, CI, release, publication and
recovery ownership table in the [qualification reference](release-qualification.md#release-validation-selection).
Versions 0.44.10–0.44.11 introduced setup-failure diagnostics and repository-qualified
issue references. See the [setup failure evidence](release-qualification.md#setup-failure-evidence)
for Query's diagnostic coverage and its limits.
Version 0.45.3 reduces repeated canonical JSON processing in the shared runner:
unchanged observer output can reuse its parsed inventory within an invocation,
while every observation still resolves and hashes the listed files. Proof lookup
matches the freshly computed canonical context bytes and validates the remaining
envelope, avoiding a second decode of that context. New spans separate observer
commands, inventory parsing and listed-file hashing. The existing Cargo sealer
also receives the supplier's stricter record admission; Query does not select
the new generic non-Cargo mode or add a local proof cache.

The shared batch summary reads retained journals without replaying a release:

```bash
make release-batch-summary BATCH=batch-1DEFBf5T
```

This requires that named batch's local retained evidence. The adoption check
reproduced 601.9s versus 603.7s for its preceding matching batch and verified the
intent and timing journal hashes were unchanged. Older journals lack the new
Cargo package-count observations, so the summary correctly reports those counts
as unrecorded. This is historical readback, not a 0.45.3 deployment benchmark.

Local 0.45.3 adoption qualification on 2026-11-18 passed snapshot/tool admission,
documentation links, workflow lint, all 32 diagnostic assertions and all 31
release-wiring assertions. Native fixture `sequence.US8m4y` passed the four groups
in 126/43/41/40s with one execution and three reuses of the same candidate proof.
It also passed isolated CLI dispatch, missing/tampered evidence refusal,
seal-output recovery, corrupted-proof re-execution, environment invalidation,
failed-product recovery and setup/check-only recovery. Final complete admission
reused the proof in 38s. Metadata delivery and installation effects were simulated;
no publication ran. The fixture used the existing working selections of Platform
0.34.16 and smallvec 1.16.6, with package-cache waits observed, so these are not
controlled comparisons with the published 0.45.0 batches.

The SNS reuse sample took 13.96s for product admission. Its initial/final observer
commands took 0.95/0.95s, listed-file hashing 5.32/5.27s, inventory JSON processing
0.91/0.003s and proof lookup 0.028s. These nested intervals demonstrate the new
timing breakdown and retained hashing; they do not establish a deployment speedup.
The supplier's exact-byte JSON reuse operates inside the shared runner, with no
Query-owned cache or weakened admission boundary.
The baseline also clarifies asynchronous hosted
CI for delivery, one-tier qualification package layout and independent compatible
thiserror selection. Query has no separate qualification packages, and its
thiserror requirement is compatible rather than an exact fleet-wide hold.
Version 0.44.9 makes named-supplier adoption cover product, dev/build and
qualification callers by default. Query's maintained manifests and lockfile
were inventoried; no independent qualification workspace exists. Platform
adoption was partial at that revision; the current hard cut above adopts the
fixture delivery from Platform #10.
The working-tree update to Platform 0.34.5, Protocol 0.2.4 and Toko Tooling
0.44.9 passed 184 topology/CLI tests, strict all-target topology Clippy,
formatting, documentation links and snapshot/Cargo admission on Linux x86-64.
It still selects Platform 0.33.7 for transport, remaining readers and fixture
encoding; the earlier registry-only hard-cut probe is separate evidence.
The LOC reporter now defaults to repository totals: `toko-cloc` and `toko-cloc -d 0`
produce the same report; use `toko-cloc -d 1` to expand crates and `-d 2` for
top-level modules. Named crate/module selections expand immediate children at `-d 1`.
Local verification compared both default-depth outputs byte-for-byte successfully.
This checkout has no imports or
snapshot selection for the retired Python evidence API, so no caller migration
is needed. The exporter refreshed the receipt and admitted installed host/Rust
tools. The Cargo pin, lockfile and receipt identify the authenticated release.
Version 0.44.2 adds the baseline's focused post-push review before the next
increment. Use the delivered commits and directly affected callers, retain
existing validation evidence and record actionable findings in existing owning
records. It adds no separate audit framework or automatic follow-up push.
Version 0.44.3 changes only the selected LOC reporter and classifier; the baseline
is unchanged from 0.44.2. Its depth correction leaves JSON counts unchanged.
Version 0.44.4 adds package-directory/name alignment and copyable long-command
continuations to the baseline; executable payload files are unchanged. All three
maintained packages already match their directories, the root is virtual, and
the CLI examples follow the continuation convention. No package moves or product
API changes were required. The supported updater refreshed the authenticated
snapshot and admitted the installed host and Rust tools.

See the revision-pinned
[consumer adoption guide](https://github.com/dragginzgame/toko-tooling/blob/a716b501274678a8ebf163ef576bbb549e974acd/docs/adoption/consuming-snapshots.md)
and [Make interface](https://github.com/dragginzgame/toko-tooling/blob/a716b501274678a8ebf163ef576bbb549e974acd/docs/adoption/make-interface.md).
Refresh through the authenticated exporter with the complete retained entrypoint
set and review its preview. Never edit managed files or the receipt by hand.
