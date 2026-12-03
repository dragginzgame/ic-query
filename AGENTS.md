# AGENTS.md

Apply the installed [Toko Tooling baseline](TOKO-TOOLING.md) and its
revision-bound references. [.toko-tooling.snapshot](.toko-tooling.snapshot)
records the adopted payload; never hand-edit it or managed files under
`vendor/toko-tooling/`. Common engineering rules belong to that baseline.

## Task entrypoints

Start with the contract for the report you are changing:

| Task | Contract |
| --- | --- |
| Identify a canister’s subnet or compare placements | [Canister placement](docs/design/canister-placement.md) · [Placement collection](docs/design/placement-collection.md) |
| Inspect subnet membership, nodes or configuration | [Membership](docs/design/subnet-membership.md) · [Nodes](docs/design/subnet-nodes.md) · [Configuration](docs/design/subnet-configuration.md) |
| Interpret subnet metrics, activity or progress | [Metrics](docs/design/subnet-metrics.md) · [Activity](docs/design/subnet-activity.md) · [Progress](docs/design/subnet-progress.md) |
| Change Cloud Engine or SNS reports | [Marketplace](docs/design/cloud-engine-marketplace.md) · [Engine topology](docs/design/cloud-engine-topology.md) · [SNS migration evidence](docs/design/migration-evidence.md) |

For another report, use the [design index](docs/design/0.104-restart.md) to locate
its contract. For CLI usage, start with the [first session](README.md#your-first-session).
The [changelog](CHANGELOG.md) records delivered changes.

Add reports only for concrete Canic decisions with a source contract. Preserve source,
coverage, units and partial outcomes. Keep predecessor source, caches and release state
outside this checkout.

## Predecessor research

Start with the current report contract and its tests. When they fully specify
the behavior under change, use them to implement and qualify the change.

Research the predecessor when current evidence leaves a behavior or invariant
unresolved, or when the change proposes to carry forward legacy behavior or a
legacy regression. Inspect the relevant implementation, regressions and history
read-only at a pinned revision of
[ic-query-legacy](https://github.com/dragginzgame/ic-query-legacy).

Reuse an existing research record when it cites the predecessor revision and
covers the same behavior, assumptions and regression cases. Inspect the missing
parts when the change raises a new question or the assumptions have shifted.
Record the exact revision and relevant source or test links for new research.
Identify the invariant and changed assumptions, carry applicable regressions
into their current owner, and explain exclusions. Keep reused solutions within
current Canic/SNS scope and published Platform boundaries. Qualify the new
implementation against the current contract.

## Product purpose

Read the affected [comparison](docs/design/subnet-compare.md),
[maintenance](docs/design/subnet-maintenance.md) or
[progress](docs/design/subnet-progress.md) contract before changes. Preserve
independent sources, coverage, observation windows, signing/delegation times and
root-subnet binding. Comparisons do not establish capacity/merge feasibility;
configuration agreement or repeated state is not uptime or maintenance completion.

Canic owns execution. Query supplies read-only evidence for application placement, cost,
performance, trust, availability and maintenance. Keep node, operator, provider, data-center,
subnet and cloud-engine views under topology. State workload assumptions and failures.
Registered hardware cannot establish attestation, failed reads cannot establish downtime,
and inventory alone cannot establish capacity. TEE presence gives no authentication or cost guarantee.

Use the NNS Registry for infrastructure. Exclude Node Rewards (including performance proxies),
NNS governance and network-wide canister or holder exploration. Retain only reads required
by Canic decisions or the separate SNS migration contract.

## SNS migration support

SNS migration belongs in the separate `ic-query-sns` crate in this
repository. The `ic-query-topology` crate must contain no SNS module, feature or
dependency on that crate. Each library selects its own Platform capabilities;
neither depends on the other. A CLI may explicitly compose both.

Read only balances from explicitly selected ICRC ledgers and neuron information
from compatible SNS Governance canisters. This supports application migration
research, not token transfers, neuron management or destination entitlements.
Dragginz and Toko are examples, not deployment restrictions. Broader SNS proposals,
voting, swaps, treasury analytics, framework upgrades and explorer functionality
remain excluded. Further capabilities need an explicit report contract.
Preserve exact values, identities, observation times and coverage under the
[migration evidence contract](docs/design/migration-evidence.md). Speculation about
SNS longevity or Foundation changes is not an established external fact.

## Product boundaries

- `ic-query` names the repository, virtual Cargo workspace and thin umbrella
  crate. Its empty defaults and optional `topology`/`sns` features select direct
  re-exports only; it owns no query policy, transport or shared implementation.
  `ic-query-topology` and `ic-query-sns` own independent report contracts.
  `ic-query-cli` (`icq`) composes them through compile-time command adapters when
  reports exist. Specialist libraries must not depend on each other, the umbrella
  or the CLI. The CLI may continue to depend on specialists directly.
- A future NNS capability would need a separately approved specialist crate and
  CLI adapter; it does not expand topology's scope. Do not add dynamic plugin
  loading, speculative feature flags or a generic query-core library. Extract
  shared helpers only for demonstrated common contracts not supplied by Platform.
- Query is read-only. No token transfers, neuron management, proposals,
  deployment, signing-key custody or arbitrary method invocation.
- The libraries own reports and query policy; the CLI owns
  parsing, process IO, progress and pure human-facing presentation. The library
  must not select process output sinks or depend on CLI presentation.
- Use Platform's published native read, external DTO and bounded codec capabilities.
  The replacement supplier is now `dragginzgame/ic-platform` (formerly
  `ic-platform-new`); direct capability requests to that owner.
  Manifests own compatible supplier floors and locks own qualified selections.
  Keep exact pins only for documented constraints, including the tooling bundle.
  Public principals share canonical Types with Protocol and authentication; do
  not restore Agent or legacy identity/class bridges. Published suppliers must
  be qualified before delivery; local sibling paths are development-only.
  Portable test frames and provenance stay beside their owners.
  Platform owns authentication; Query owns endpoint/root-key admission, limits,
  deadlines and error projection. Do not add direct Agent, Candid or CDK packages.
- Keep endpoint, provenance, completeness and certification claims explicit.
  JSON preserves raw values; presentation owns display conversions.
- Query-owned product schemas remain `1` before 1.0. Retained evidence and
  external consumer obligations survive a hard cut; identify explicit reset
  and retirement actions before replacing a contract.
- Retain the 0.104 baseline. An incompatible CLI replacement after the existing
  0.104 releases requires a later minor; do not describe it as a patch.

## Delivery and publication

In IC Query, a maintainer request to “push” product changes authorizes version preparation,
release notes, GitHub delivery and crates.io publication for the affected, qualified groups.
Honor narrower requests. Publish migration reports in `sns-migration`. Use a patch for
compatible follow-ups and a minor for incompatible pre-1.0 contracts. Never reuse a
delivered version. Qualify available registry dependencies before publication. Coordinate
Canic’s Rust type migration with its owner. Consumer edits and supplier publication
require separate authority.

## Local development

Review changed responsibilities and their callers for duplicate owners, unused mechanisms
and conflicting contracts. Keep repairs and checks within the authorized scope.

CLI tables use published `ic-host-text` bordered rendering for visible column
delimiters, terminal escaping and Unicode-width alignment. Keep row selection
and value semantics in the CLI; JSON retains raw report values.

Keep the root changelog as the index of release groups and CLI quick starts. Put detailed
notes in the group ledger. For each changed `icq` command, include a runnable fenced Bash
example in `releases/cli/CHANGELOG.md` with prerequisites and actual public IDs. Apply the
same convention in handoffs. Wrap long commands at argument boundaries with a trailing backslash.

[Setup](docs/development/setup.md) owns preparation, focused checks and the
aggregate `make check` gate. CLI process qualification lives beside the CLI;
add a separate `qualification/` workspace only when real test-only packages need
it. Current release and archive qualification are owned by the setup/release
guides; do not revive the initial blanket publication deferral.

Support Linux x86-64 and macOS ARM64. The
[setup guide](docs/development/setup.md#focused-validation-and-qualification)
records the successful hosted checks and their source commit; keep qualification
claims bounded to the contracts and inputs actually checked.
