# Releasing Query

Deploy delivers the current prepared version to GitHub first, then publishes
that same version of each selected crates.io-eligible package. Private packages
finish at GitHub. Start the next version when the next batch of work begins. The
numbered pending changelog entry selects the version before deployment; the
release command must produce exactly that number. For a Git-delivered tag with
publication outstanding, resume its publication at the existing version.

The shared Toko Tooling runners own frozen source capture, version transactions,
commits, annotated tags, atomic pushes and publication attempt records. Query's
`scripts/release.sh` owns group selection, the complete local gate, source-bound
receipts and its fixed direct-delivery policy. Each of topology, sns-migration,
query and cli must be selected explicitly; an absent group cannot publish all packages.

Commit the reviewed implementation and pending notes first. Manifests retain the
last delivered group versions until the runner advances them. From a clean `main`
checkout with GitHub push and crates.io credentials available, select the
affected group and the command matching its prepared changelog version.
For a compatible CLI-only release, run the following command.

```bash
make release-patch RELEASE_GROUP=cli
```

This pushes to `origin/main` and publishes the selected group to crates.io.
After delivery, run `make release-batch-reconcile` with `BATCH` set to the
identifier printed by the runner.

When all four groups need a coordinated patch release, select them in
supplier-first order so the specialist crates are available to the umbrella
and CLI.

```bash
make release-patch RELEASE_GROUPS=topology,sns-migration,query,cli
```

Use separate reconciled batches for mixed increments. Patch, minor and major
releases use the same qualification gate.

Setup fetches missing locked dependencies, prepares the declared host/Rust tools
and metadata editor `ic-build` 0.73.0, then admits their selected payloads. Recovery
checks saved tool selections without installing tools. Explicit Cargo offline
settings remain effective. The qualified group plan selects tooling, links,
formatting, strict Clippy, Rustdoc, tests and affected consumer obligations.
On eligible Linux hosts, canonical candidate product evidence is executed once
and freshly admitted for subsequent groups; current-version CLI process tests
remain separate. Other environments use current-source checks. The
[qualification reference](release-qualification.md#release-validation-selection)
describes the checks and retained evidence.
Metadata checks bind the passed source and exact payload;
publication separately requires a clean source at its annotated group tag and
uses Cargo's normal package verification. Hosted CI remains asynchronous.

The authenticated editor is selected through the shared installer, with no
per-shell path setup. Release metadata includes the group ledger, owned Cargo
manifests and lockfile; the CLI also finalizes the root quick-start heading.
Unrelated dependency updates are excluded.

## Batch recovery

Use the batch identifier printed by the runner as `BATCH`.
`make release-batch-status BATCH=...` shows the attempt's state and
`make release-batch-summary BATCH=...` summarizes its retained journals.
`make release-batch-resume BATCH=...` resumes the attempt. Never start a new
upload after an uncertain result without checking registry state and the retained
publication intent. Batch storage lives under the repository's ignored `target/`
with compact Git recovery records; normal release does not clean it. Reconciliation
only fast-forwards a clean normal checkout. See the pinned
[batch contract](https://github.com/dragginzgame/toko-tooling/blob/a716b501274678a8ebf163ef576bbb549e974acd/docs/releases/release-batches.md).

Linux adapter qualification on 2026-11-16 exercised both actual group metadata
hooks in an isolated repository: untracked-source refusal, failed validation
without a success receipt, successful receipt binding, preparation, staged and
committed payload admission, missing-tag refusal and annotated-tag admission.
The fixture substituted a deterministic product gate to test orchestration;
it did not push or upload and is not product qualification. Each actual release
still runs Query's complete gate and Cargo's package verification. Hosted macOS
execution remains separate evidence.

## Package migration history

The library rename kept the existing group names, ledger paths and prior tags.
The renamed libraries shipped first as `ic-query-topology` 0.110.0 in
`topology` and `ic-query-sns` 0.105.0 in `sns-migration`. The CLI kept its
contract and advanced to 0.105.15. Consumers needed to update their dependency
names and Rust imports. Retained report evidence carried forward.

The umbrella moved from the legacy 0.103.1 API to 0.104.0. That release used a
minor batch in `topology,sns-migration,query` order, followed by reconciliation
and a separate CLI patch batch. See the
[umbrella migration ledger](../../releases/query/CHANGELOG.md) for retired
features, modules and retained-data obligations.
