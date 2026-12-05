# Query supplier provenance

## Registry supplier selection

The workspace manifest declares compatible Platform, Protocol and Types versions.
Each specialist selects its own capabilities. Platform supplies native reads and
authentication, Protocol supplies bounded wire codecs, and Types supplies the
shared principal type. The lockfile records the exact resolved packages and
registry checksums.
[Workspace manifest](../../Cargo.toml) · [Topology manifest](../../crates/ic-query-topology/Cargo.toml) · [SNS manifest](../../crates/ic-query-sns/Cargo.toml) · [Workspace lockfile](../../Cargo.lock)

## Certificate-time supplier

Platform authenticates subnet certificates under Query’s mainnet root and
subnet binding, time windows and read limits. The progress report specifies
how Query retains signing and delegation times and handles failed observations.
[Subnet progress contract](../design/subnet-progress.md#bounds-and-freshness)

The portable topology corpus records its upstream revision, checksum and
regeneration procedure. The progress fixtures record the source of the direct
and delegated test certificates and their simulator root key.
[Portable corpus provenance](../../crates/ic-query-topology/src/tests/README.md) · [Certificate fixture provenance](../../crates/ic-query-topology/src/subnet/progress/tests/fixtures/README.md)

For the November 2026 supplier migration, the original record identifies the
package versions, archived consumer checks and live observations for that change.
[November migration record](https://github.com/dragginzgame/ic-query/blob/c9cc7918818ec9e34150e5984800acaaa8ae6c88/docs/development/supplier-provenance.md#november-2026-migration-history)

## Tooling provenance

The workspace manifest pins the tooling package. The lockfile identifies its
registry archive, and the snapshot receipt lists the selected entrypoints and
the digest of each installed file. Run `make toko-tooling-check` to verify the
checkout against that selection.
[Workspace manifest](../../Cargo.toml) · [Workspace lockfile](../../Cargo.lock) · [Snapshot receipt](../../.toko-tooling.snapshot)

For installation and updates, follow the setup guide. Historical timing and
validation results are recorded against the tooling and inputs used for those runs.
[Contributor setup](setup.md) · [Historical tooling qualification](https://github.com/dragginzgame/ic-query/blob/c9cc7918818ec9e34150e5984800acaaa8ae6c88/docs/development/supplier-provenance.md#earlier-qualification)
