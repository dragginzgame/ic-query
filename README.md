# IC Query

A Cargo workspace for read-only IC evidence supporting Canic application topology,
uptime and subnet maintenance, with a separately scoped SNS migration library.

## Install

On Linux x86-64 or Apple Silicon, use Rust 1.100.0 or newer, Cargo and network
access. Keep Cargo's installation bin directory on your PATH.

```bash
cargo install ic-query-cli --version 0.105.34 --locked
icq --version
```

Expect `icq 0.105.34`.

## Your first session

Look up the ICP ledger canister's subnet on mainnet. This read is anonymous.

```bash
icq topology canister show ryjl3-tyaaa-aaaaa-aaaba-cai
```

The report shows the ledger principal on the `Canister:` line and its
registered subnet principal on the `Subnet:` line. It also shows the NNS
Registry source, observation time and query signature verification status.
The subnet mapping is routing evidence. See the
[placement contract](docs/design/canister-placement.md) for its guarantees.

## Technical reference

| Package | Responsibility |
| --- | --- |
| `ic-query` | Thin umbrella with optional `topology` and `sns` re-exports |
| `ic-query-topology` | Infrastructure topology, capabilities, resources, costs and changes for Canic decisions |
| `ic-query-sns` | Selected ICRC account balances and bounded SNS neuron evidence for migration |
| `ic-query-cli` (`icq`) | Parsing, process IO and presentation for reports from both specialist libraries |

Depend on either specialist directly using `ic_query_topology` or
`ic_query_sns` in Rust. To access both through the umbrella, add it with both
features from your Cargo project.

```bash
cargo add ic-query --features topology,sns
```

Use `ic_query::topology` and `ic_query::sns`. The umbrella enables neither
feature by default.

Browse the [report index](docs/design/0.104-restart.md#report-index) for source,
coverage and interpretation contracts. Find runnable topology commands in the
[topology usage guide](docs/usage/topology.md) and migration selectors in the
[ICRC and SNS evidence contract](docs/design/migration-evidence.md#cli-and-compatibility).

- [Architecture and open report decisions](docs/design/0.104-restart.md)
- [Canic integration boundary](docs/design/canic-consumption.md)
- [Contributor setup and daily commands](docs/development/setup.md)
- [Release groups and version history](CHANGELOG.md)
- [Legacy umbrella API migration](releases/query/CHANGELOG.md)
- [Hosted release qualification](docs/development/release-qualification.md#latest-release-evidence)
- [CLI release notes and copyable examples](releases/cli/CHANGELOG.md)
- [Local agent instructions](AGENTS.md)

The [legacy repository](https://github.com/dragginzgame/ic-query-legacy) retains
its source, published history, consumer contracts and recovery evidence. Its
implementation and backlog are reference material, not the new project's scope.
