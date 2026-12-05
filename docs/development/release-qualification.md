# Query release qualification

Use the [release guide](releases.md) to deliver a release and the [setup guide](setup.md) for daily checks.

## Latest release evidence

Hosted CI passed for CLI 0.105.34 on 2026-12-04 at commit
`c9cc7918818ec9e34150e5984800acaaa8ae6c88`. The scaffold job and both native
jobs (Ubuntu 24.04 on x86-64 and macOS 15 on Apple Silicon) succeeded.
[Hosted CI run for CLI 0.105.34](https://github.com/dragginzgame/ic-query/actions/runs/47324839501)

### December 3 batch and archive verification

Batch `batch-dhIk9qPt` published topology 0.110.17, SNS 0.105.17, umbrella
0.104.17 and CLI 0.105.33 on 2026-12-03. The batch completed at
`c14e46f80e03841d061ebface94c1528a0734ce5` in 626.2 seconds. Linux product
validation ran once and was admitted for the other three groups. Each
downloaded crate matched its registry checksum and annotated GitHub tag commit.
The built CLI reports `icq 0.105.33`. Hosted checks for that release commit
passed on Linux x86-64 and Apple Silicon.
[Hosted CI run](https://github.com/dragginzgame/ic-query/actions/runs/47184360485)

## Release validation selection

[Query #3 — Select affected Query packages and consumers](https://github.com/dragginzgame/ic-query/issues/3)
is addressed by the local selector over Tooling's shared baseline, plan and
evidence helpers. The [stage roster](../../ci/release-validation.json) is used
once by `make check`, by native CI (without the separate scaffold checks), and
by release selection. Group membership remains in the Cargo release policy.

| Isolated implementation change / selected group | Required Rust checks |
| --- | --- |
| CLI | CLI Clippy, Rustdoc, unit and process tests |
| Umbrella | Empty, topology, SNS and combined feature checks; combined lint, docs and re-export doctests |
| Topology | Topology, CLI and umbrella checks |
| SNS migration | SNS, CLI and umbrella checks |
| Shared, unclassified or unavailable baseline | Complete roster |

Selection includes **all** changed paths since the selected group's previous
annotated ancestor tag, plus the group's own checks. A specialist change broadens
a CLI release even when it has not been released separately. Manifests, locks,
tooling, workflow/recipe changes, design/setup documentation and unknown paths
select the full roster. Release notes and the root README do not broaden Rust
selection. The selector refuses an unmapped stage or group; new obligations must
update the mapping and its fixtures. Baseline availability alone grants no reuse.

| Flow | Owner, guarantee and trigger |
| --- | --- |
| Development | `make clippy/rustdoc/test PACKAGE=name` selects the edited package; `make check` checks the complete roster |
| Changed release wiring | `make qualify-release-validation` exercises Query mappings and actual Make/Cargo argv with simulated Cargo effects; also selected in scaffold CI |
| Repository CI | Scaffold owns formatting, docs, secret scanning and wiring fixtures; `make validate-native` runs every product stage on both supported hosts |
| Release/batch | `scripts/release.sh verify` selects from the previous group tag, admits Linux candidate product proofs where eligible, and writes a source/group-bound receipt |
| Publication | Existing group/tag/source admission and selected-package archive verification, upload and registry provenance remain fresh |
| Recovery | Completed same-source validation is re-admitted from its original runner records; missing proof output can be reconstructed without executing Cargo again |

Release evidence lives under `target/validation/release.*`, referenced by protected
`.git/release-state` receipts. Keep these records with the release attempt.
The shared verifier rejects missing, changed, failed or interrupted group evidence.
The receipt binds the complete proof and logs across the separately admitted
version-preparation transaction. Original full-gate receipts retain their old
meaning for pre-selection source commits. A failed/incomplete gate starts a new
retained attempt; an already executed product proof may satisfy the new attempt
only after shared exact-input admission. New source selects a fresh plan and
preserves the previous attempt.
A completed gate whose evidence is damaged refuses rather than silently
replacing its proof or rerunning expensive work.

On Linux with the admitted system GCC tool closure, Tooling's canonical editor
prepares a disposable source containing the
intended final versions from the numbered group drafts. Query runs the selected
Rust checks as one product set in that source. A later group can reach the exact
same candidate bytes after earlier groups have shipped, and reuse the original
execution proof. Source, selected targets, dependencies, compiler/native inputs,
executable bytes, bounded environment or host changes invalidate the match.
Different selections execute separately; a full-set proof is not relabelled as
an independently executed subset. This avoids repeated native-input observation
for each small package stage without adding a local proof cache or version editor.

The candidate release plan now retains that selection in `obligations.json` and
projects it into `validate-common`, one `validate-products` admission and, when
selected, `validate-current-cli`. Tooling checkpoints both the obligation map and
the projected execution policy. The combined product proof is sealed once per
group; it is not resealed for each specialist/umbrella label. Full development,
native CI and non-candidate fallback still use the original complete stage roster.
Existing completed release evidence retains its original meaning.

Setup fetches missing locked dependencies and checks the selected tool payloads.
Candidate dependencies are prepared before reusable evidence is sealed. Explicit
`CARGO_NET_OFFLINE` settings are preserved during setup and product execution.
Fresh tool preparation installs only after a failed availability check; recovery
keeps tool admission check-only. Group boundaries still recheck tools, source
and metadata: no batch marker or cached success bypasses those admissions.

Use `make qualify-release-reuse` for the focused native recovery fixture. macOS runs ordinary release validation. When CLI checks are selected, run process tests against the actual intermediate version.

## Setup failure evidence

CI wraps setup commands with [the local collector](../../scripts/ci/setup-diagnostics.pl).
Both scaffold and native jobs prepare host tools first, then expose
`.tools/host/bin` on the invoking step's `PATH` for `yq` and `jq`. They call the
snapshot-owned `prepare-rust-toolchain.sh --toolchain-file rust-toolchain.toml`
through that collector. Channel, profile, components and optional targets come
from the TOML file, without a second workflow selection. Local workflow lint,
all 32 diagnostic assertions and simulated rustup calls from both actual step
bodies passed; a simulated status 29 retained diagnostics and remained failed.
This does not establish a new hosted setup result.

Toko Tooling's `SetupDiagnostics` helper captures command output, sanitizes
excerpts and preserves the original failing status. Successful runs print only
the phase and success status. Failure artifacts retain a command excerpt of at
most 99 lines and 32,000 bytes plus a truncation notice. Query selects at most
eight attempt logs from its dedicated runner tool and security directories,
including hidden attempts. Each log reads at most 16 KiB and traversal stops at
1000 entries per root. The helper omits oversized lines, known credentials,
sensitive fields, URL credentials and query strings, and private-key blocks.
Query excludes symlinks, caches, tool payloads and environment dumps.

Each job uploads only the sanitized evidence directory on setup failure, retains
it for seven days and links the artifact in its summary. Missing evidence and
collection/upload failures are reported separately from the original setup error.
The focused offline fixtures exercise hidden logs, sanitization, bounded output,
missing logs, collector failure and original exit status:

```bash
perl scripts/ci/test-setup-diagnostics.pl
actionlint .github/workflows/ci.yml
```
