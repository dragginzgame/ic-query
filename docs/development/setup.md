# Development setup

Run these commands from the checkout root on Linux x86-64 or Apple Silicon.

## Preparation

Use Bash, GNU Make, Git, Perl with core modules and a SHA-256 backend. Install the
exact Rust 1.100.0 toolchain with rustfmt and Clippy from
[rust-toolchain.toml](../../rust-toolchain.toml), then prepare tools and dependencies:

```bash
rustup toolchain install 1.100.0 --profile minimal --component rustfmt --component clippy
make install-tools
make fetch-dependencies
make install-hooks
```

Run `make install-hooks` once in each new clone. It sets repository-local
`core.hooksPath` to the reviewed `vendor/toko-tooling/.githooks` directory.
The pre-commit hook formats selected files and rejects partial staging; the
installer refuses to replace an existing different hook installation.

Preparation uses the network and may use the shared user tool store.
`make install-host-tools` prepares the smaller host-tool set, including `cloc`,
when only LOC reporting is needed. Existing global `toko-cloc` launchers select this checkout's reporter;
without a launcher, use `bash vendor/toko-tooling/scripts/dev/toko-cloc -d 0`.

If preparation fails, start with [setup troubleshooting](#setup-failure-evidence).

## Daily commands

```bash
make help
make deps-list
make test PACKAGE=ic-query-topology
```

`make icq` builds and installs this checkout's CLI in Cargo's installation bin
directory (normally `~/.cargo/bin`), replacing an existing Cargo-installed `icq`.
It uses the development profile and prepared, locked dependencies, then checks
that `icq` is available on PATH. Cargo installation-root overrides are respected;
keep the selected bin directory on PATH. Run `icq --help` or pass report arguments
directly. Cargo may fetch missing locked dependencies; report commands access mainnet.
For an explicitly offline development run, use `CARGO_NET_OFFLINE=true make check`
after preparing dependencies. Ordinary commands preserve caller Cargo settings.

`make deps-list` shows workspace package versions and their release groups.
Run `make deps-update` when intentionally refreshing lockfiles, or
`make deps-update DEPENDENCY_PACKAGE=clap` for one dependency. Review manifest
ranges and the locked selections when planning a supplier update.
See [supplier provenance](supplier-provenance.md).

The tooling source is pinned exactly in the root catalog and inherited as a
dev-dependency by every member, with the prescribed machete exemption. Use the
[tooling selection rule](https://github.com/dragginzgame/toko-tooling/blob/a716b501274678a8ebf163ef576bbb549e974acd/rules/cargo-dependencies.md#toko-tooling-during-dependency-updates)
if a supported check reports the unused marker. To adopt a new tooling release,
update the pin and lockfile, run `make toko-tooling-preview` and review the
selection before running `make toko-tooling-update`. See the
[snapshot update guide](https://github.com/dragginzgame/toko-tooling/blob/3521358185ba74fd0679450c09b3904315e9ef19/docs/adoption/consuming-snapshots.md#cargo-selection-and-installation).

## Focused validation and qualification

```bash
make qualify-cli
make clippy PACKAGE=ic-query-topology
make rustdoc PACKAGE=ic-query-topology
make test PACKAGE=ic-query-cli
make fmt-check
make doc-links-check
make toko-tooling-check
```

Use the affected package or CLI test target during ordinary development.
`make check` / `make ci` are aggregate gates: snapshot/Cargo admission, local links,
formatting, Clippy, Rustdoc and tests. `PACKAGE=name` narrows Cargo compilation,
documentation and test selection; formatting and documentation-link checks remain
repository-wide. All four packages are covered by the default aggregate, including
the umbrella's empty, topology-only, SNS-only and combined feature configurations.
With `PACKAGE=name`, only that package's Rust gates run; use `qualify-umbrella`
explicitly when changing its feature combinations.
Warnings are errors in the Rust gates. `make fmt` applies the shared formatter.

### Release validation selection

Use the [release guide](releases.md) for delivery and the
[qualification reference](release-qualification.md#release-validation-selection)
for affected groups, validation receipts and hosted evidence.

## Optional ICP CLI for source review

The manual cloud-engine source-review commands use ICP CLI 1.9.0 or newer.
The shared installer pins 1.9.0 on Linux x86-64 and Apple Silicon. Run these
commands from the checkout root to install, verify and select it for this shell.

```bash
make install-ic-tools IC_TOOLS=icp
make ic-tools-check IC_TOOLS=icp
export PATH="$PWD/.tools/ic/bin:$PATH"
icp --version
```

## Setup failure evidence

- If tools are missing or the snapshot check fails, run `make tools-check` and
  `make toko-tooling-check` to identify the failing selection. Use the preparation
  commands above to install missing tools.
- If `icq` is missing after `make icq`, add the Cargo installation bin directory
  to PATH and run `icq --version`.
- For failed CI setup, open the sanitized artifact linked in the job summary.
  See [what the collector retains](release-qualification.md#setup-failure-evidence).

## Certificate-time supplier

See the [registry supplier selection](supplier-provenance.md#registry-supplier-selection)
for current dependency ownership and the certificate-time migration record.

## Tooling provenance

See the [snapshot and tooling records](supplier-provenance.md#tooling-provenance)
for the verified tooling release and qualification history.
