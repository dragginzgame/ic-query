//! Feature-selected access to IC Query's independent report libraries.
//!
//! Defaults are empty. Enable `topology`, `sns`, or both. These are direct
//! re-exports: report types, query policy and implementation belong to the
//! specialist crates. This crate adds no transport, state or policy.
//!
//! Enable `topology` for canister placement, subnet observations and comparisons,
//! node registration and cloud-engine reports. Enable `sns` for balances on
//! selected ICRC ledgers and neuron evidence from compatible SNS Governance
//! canisters.

/// IC infrastructure evidence for Canic decisions.
///
/// ```
/// fn same_type(report: ic_query::topology::placement::PlacementReport)
///     -> ic_query_topology::placement::PlacementReport {
///     report
/// }
/// ```
#[cfg(feature = "topology")]
pub use ic_query_topology as topology;

/// Selected ICRC balances and SNS neuron migration evidence.
///
/// Balance reports also support ICRC ledgers outside SNS deployments.
///
/// ```
/// fn same_type(report: ic_query::sns::balance::BalanceReport)
///     -> ic_query_sns::balance::BalanceReport {
///     report
/// }
/// ```
#[cfg(feature = "sns")]
pub use ic_query_sns as sns;
