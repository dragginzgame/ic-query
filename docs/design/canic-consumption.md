# Consuming topology evidence in Canic

Canic consumes Query's topology library. At the inspected Canic revision
`650c89827f2026890bd45fee92a7acae8ac81849`, Cargo.lock selects registry
`ic-query-topology` 0.110.17. For a later Canic revision, check its manifest and
lockfile before assessing Rust compatibility.
[Inspected Canic lockfile](https://github.com/dragginzgame/canic/blob/650c89827f2026890bd45fee92a7acae8ac81849/Cargo.lock)

### Migration history

The collection shipped in Query topology 0.106.1, the placement adapter in
Canic 0.210.0, and the two-subnet adapter in Canic 0.211.0. The original Canic
adapter used Query Git revision `0a3eca919f05d777798406087049cc51ab7ae2a8`.

Topology 0.108.0 moved principals to published Types and changed native
transport and codec error payloads and cloud-engine class identities. It
removed unreachable identity errors and added `ReadError::ClockRange`.
That release required callers to rebuild and check exhaustive Rust matches.
Its JSON contract and retained evidence carried forward.

## What the current consumer owns

Read-only inspection of the local sibling `/home/adam/projects/canic` on
2026-11-15 found Canic's App → Fleets → Canisters model
and explicit network/identity bindings in `canic-host/src/config/mod.rs`.
Its CLI topology module renders declared parent/child application relationships;
those relationships are distinct from subnet placement, controllers and shared
provider/data-center infrastructure. Query must not interpret them as equivalent.

That inspection used commit `df9321fc17c99c93e07d631173200a99c2a890bc` and
included local Store bootstrap edits. The observed Store path retained an
approved Root subnet and checked placement after creation. Inspect the relevant
Canic revision before citing its current operation-bound checks.

Query's `placement::fetch` uses Registry `get_subnet_for_canister` with verified
query signatures and `result_certified = false`. It is diagnostic routing
evidence, not a substitute for Canic's operation-bound placement checks. Before
replacing any existing consumer read, compare the exact source, proof, network,
identity binding, deadline and retained-authority contracts. Do not infer
equivalence from both operations returning a subnet ID.

## First integration: explicit mainnet diagnostics

The existing reports can support an explicitly requested diagnostic view:

1. Canic selects the fleet and admits its network. Query currently accepts mainnet
   only. Local or custom-network fleets must remain unsupported by this adapter;
   never send their canister IDs to mainnet as a fallback.
2. Canic supplies one explicit bound canister ID or two selected candidate subnet
   IDs. Unbound slots remain unbound. Query does not load `canic.json`, inspect
   journals, discover application children or infer fleet ownership.
3. Use `placement::fetch` for the Registry mapping, or `subnet::compare::fetch`
   for selected candidate configuration/distribution/metrics evidence. These
   methods already own read limits, partial outcomes and source claims.
4. Preserve the complete typed reports and their independent times/versions.
   Canic may display them beside the application tree, but must not turn them
   into controller relationships, deployment approval or a claim of current
   convergence. A successful CLI exit or complete collection is not suitability.

For Rust integration, depend on the published `ic-query-topology` package and
consume its typed reports. For CLI integration, pass `--json` to the selected
`icq` report command and handle stdout and the exit status independently.

### Using the existing CLI today

After [installing this checkout's CLI](../development/setup.md), an operator can
inspect an explicitly selected mainnet canister and then compare selected subnets:

```bash
icq topology canister show ryjl3-tyaaa-aaaaa-aaaba-cai --json
icq topology subnet compare \
  tdb26-jop6k-aogll-7ltgs-eruif-6kk7m-qpktf-gdiqx-mxtrf-vb5e6-eqe \
  brlsh-zidhj-3yy3e-6vqbz-7xnih-xeq2l-as5oc-g32c4-i5pdn-2wwof-oae \
  --overlap-details
```

These public IDs demonstrate syntax; they are not inferred Canic fleet bindings
or recommended deployment targets. Select the real fleet's bound mainnet ID and
candidate subnets explicitly. The comparison does not consume the first command's
output, and no automatic placement or candidate selection occurs.

For structured comparison evidence, replace `--overlap-details` with `--json`.
Preserve stdout even when comparison exits 1: it can contain partial evidence.
Exit 0 means collection succeeded, not that either candidate meets application
requirements. Exit 2 reports invalid CLI arguments. A consumer must also handle
process/IO failures and must not assume every failure contains a report.

Review provider and data-center coverage before interpreting shared counts, then
consider raw resource observations alongside application demand. When the decision
needs registered resource limits, Query's `icq topology subnet compare --settings`
adds two independent Registry reads and increases the asynchronous bound from
160 to 200 seconds. The declarations describe configured limits. Headroom and
suitability require separate planning inputs. See the
[settings comparison contract](subnet-compare.md#optional-registered-settings).

## Partial results and retained evidence

For pair comparison, inspect distribution and metrics outcomes independently.
An unavailable distribution makes overlap unavailable. A partial distribution
can still show observed shared identities, with unknown coverage for each kind.
An unavailable metric must not erase successfully collected infrastructure data.
Registry-version agreement does not create an atomic snapshot, and zero shared
identities does not establish independent failure domains.

Canic owns any persistence and freshness policy. Current Query report types
serialize evidence but do not provide a validated retained-report loader.
Do not deserialize an old JSON file into authority or discard source metadata
because its fields resemble a live result. A retained-report adapter needs its
own bounded input, schema/identity checks, age policy and retirement contract.
Query adds no storage or background watcher for this integration.

## Fleet placement diagnostic

Canic 0.210.0 delivered `canic fleet placements` as a one-shot diagnostic.
It uses Canic's configuration resolution to select one configured mainnet fleet.
The report preserves each slot's name, role, parent and configured canister ID.
Unbound slots remain visible in the report and require no lookup.

The Host adapter validates syntax, uniqueness and the 32-ID limit before any
lookup. For a valid nonempty selection, it calls `placement::collection::fetch`
once within Query's shared 60-second deadline. Canic retains the typed collection
alongside its slot mapping and owns the text and JSON envelope and partial exit
status. An all-unbound fleet returns local slot declarations. Failed rows leave
placement unknown.

The diagnostic reads configured bindings only. Canic retains responsibility for
signers, journals, deployment approval and Store's operation-bound checks.
[Canic placement adapter](https://github.com/dragginzgame/canic/blob/650c89827f2026890bd45fee92a7acae8ac81849/crates/canic-host/src/placements/mod.rs)

## Explicit two-subnet diagnostic

The `canic fleet compare-subnets LEFT RIGHT` diagnostic, delivered in Canic
0.211.0, uses the same configured app/fleet selection and mainnet admission. The operator selects both
candidates explicitly; Canic neither derives them from fleet bindings nor claims
that either belongs to the fleet. Its Host wrapper retains the complete Query
comparison report under `observation`, alongside app and fleet labels.

The CLI shows resources, configuration, independent coverage/version/time and
observed provider/data-center overlap in bordered tables. `--json` retains the
original evidence, failures and shared identities. Partial or all-failed collection
emits evidence with exit 1; complete collection exits 0 without suitability or
capacity ranking. Query's existing 160-second asynchronous bound and 774-logical-call
maximum are reused, without extra reads or new supplier dependencies. No journal,
signer, automatic candidate selection, watch mode or deployment action is involved.

## Later integration choices

Before adding automatic refresh or broader candidate selection, define its
consumer inputs and whether its refresh budget accommodates the existing pair
comparison (up to 160 asynchronous seconds).
The [selected placement collection](placement-collection.md) now admits 1–32
explicit IDs with per-canister outcomes and a shared 60-second deadline. Canic
must still select bound mainnet identities; Query does not discover the fleet.
Do not hide unbounded fanout inside a fleet refresh or use a universal query plugin.

Before adding registered settings to Canic's two-subnet diagnostic, confirm the
caller needs those declarations and can accommodate the longer collection.
Retain each settings outcome with its own record mutation version and observation
time.
