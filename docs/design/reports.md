# IC Query report contracts

IC Query supplies read-only mainnet evidence for Canic placement, cost,
performance, trust, availability and maintenance decisions. A separate specialist
library collects ICRC and SNS evidence for application migrations.

## Report index

| Task | Contracts |
| --- | --- |
| Locate canisters | [Canister placement](canister-placement.md) · [Selected placement collection](placement-collection.md) |
| Inspect registered or observed subnet state | [Inventory](subnet-list.md) · [Observation](subnet-observation.md) · [Configuration](subnet-configuration.md) · [Settings](subnet-settings.md) · [Membership](subnet-membership.md) · [Nodes](subnet-nodes.md) |
| Compare infrastructure or configuration | [Provider and data-center distribution](subnet-distribution.md) · [Two-subnet comparison](subnet-compare.md) · [Configuration changes](subnet-changes.md) |
| Inspect node registration | [Node inventory](node-inventory.md) · [Node changes](node-changes.md) |
| Interpret resource or maintenance evidence | [Metrics](subnet-metrics.md) · [Activity](subnet-activity.md) · [Progress](subnet-progress.md) · [Maintenance](subnet-maintenance.md) |
| Inspect public cloud-engine evidence | [Marketplace prices, available nodes and candidates](cloud-engine-marketplace.md) · [Selected engine topology](cloud-engine-topology.md) |
| Collect migration evidence | [Selected ICRC balances and SNS neurons](migration-evidence.md) |

## Ownership

The optional `topology` and `sns` features on `ic-query` directly re-export
`ic-query-topology` and `ic-query-sns`. Defaults are empty. Each specialist
owns its reports, collection bounds and error projection and can be used
independently. The CLI composes the specialists and owns argument parsing,
process IO, progress and presentation. Report JSON preserves raw values and
identities. Text output owns display conversions.

Topology uses the NNS Registry for infrastructure and identifies certified-state
and marketplace observations separately. Platform owns transport,
authentication and bounded external codecs. Query owns endpoint and root-key
admission, deadlines and report limits. Canic supplies workload assumptions and
owns planning and execution. Application parentage, placement and controller
authority have separate sources. See the [Canic consumption boundary](canic-consumption.md).

SNS migration reads balances from explicitly selected ICRC ledgers and neuron
information from compatible SNS Governance canisters. The destination owns
entitlement and execution. See the [migration evidence contract](migration-evidence.md).

## Report guarantees

- Identify the endpoint, network, source identity and method, and retain observation
  times. Distinguish authenticated queries, certified results and unavailable evidence.
- Preserve exact quantities, units and identifiers in typed reports and schema-1
  JSON. Keep signing and delegation times distinct and bind root-subnet evidence
  to the configured mainnet root.
- State reply, time and collection limits. Expose partial coverage, missing inputs
  and typed failures with their causes. A failed read leaves availability unknown.
- Preserve independently collected inputs and their observation windows. Repeated
  state alone cannot establish continuous uptime or completed maintenance.

Collection limits apply to acquisition. Display sorting, row limits and verbosity
belong to presentation. Reports read on demand. A future cache needs an explicit
identity, storage and recovery contract. Retries require bounded policies driven
by structured failures.

A bare CLI namespace prints its local help and exits successfully. Commands and
generated help entries are alphabetical. Invalid arguments and missing required
leaf selectors produce errors. In text output a blank line separates report
metadata from the following table.

## Open product decisions

| Canic question | Current evidence | What is still needed |
| --- | --- | --- |
| Which of two subnets shares infrastructure? | Provider/data-center distributions and observed overlap, with unknown coverage | Verified failure-domain independence is not established by Registry declarations |
| Can this subnet meet an application's configured requirements? | Membership, configured version, halt flags, registered features/resource limits and raw usage | Application requirements and effective-default resolution; declarations are not usable capacity |
| Is maintenance finished or the subnet continuously available? | Two-round configuration/metrics observations and counter changes | An authoritative running-state source and an explicit observation/availability contract |
| Can TEE protection reduce authentication work? | Registered chip IDs; marketplace chip-derived flags | Verified attestation, measurement policy and a Canic/Auth trust decision; configured SEV alone is insufficient |
| How many engines are needed, or can workloads be consolidated? | Public price declarations, candidate nodes, selected-engine bindings and subnet comparisons | Application demand, service targets, usable capacity and operation feasibility supplied by the planning consumer |
| What SNS evidence is required for migration? | Selected ICRC balances and SNS neuron reads implemented | Additional migration fields and destination entitlement policy remain consumer decisions |

Canic still needs to identify which additional reports, CLI commands or
presentation APIs its planning workflows require. Before replacing an existing
contract, identify any callers, retained reports and caches that need migration
or explicit retirement.

New reports need an identified Canic decision or migration requirement, a source,
bounded collection and an output contract. Changes to public contracts must
account for existing callers and retained evidence. The [release ledgers](../../CHANGELOG.md)
record migration and retirement decisions.
