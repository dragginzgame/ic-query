# Certificate boundary fixtures

Copied unchanged from ic-platform-new commit
`126479e64adfc13fa21aa217caa19a298bcdc19e`,
`crates/ic-platform/tests/fixtures/`: frozen PocketIC root/delegated observations
and their simulator root key. These are public test data, not mainnet trust inputs.
Platform owns fixture acquisition and certificate decoding. The Query test passes
each decoded certificate by reference to Platform’s subnet-time verifier. It
checks the borrowed certificate identity and exact signing time, and verifies
that a different subnet or a damaged signature fails authentication.
