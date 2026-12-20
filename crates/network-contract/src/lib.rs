//! Typed, fail-closed validation for the Network Change Contract proposal.
//!
//! This crate validates contract structure and checks supplied authority,
//! observed-state and capability evidence. It does not parse JSON, verify
//! signatures, canonicalize scope digests, contact devices or execute changes.
//! Those responsibilities belong to explicit adapters and trusted verifiers.

use std::collections::HashSet;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetworkChangeContract {
    pub contract_id: String,
    pub schema_version: String,
    pub created_at_unix: u64,
    pub issuer: Issuer,
    pub authority: Authority,
    pub scope: Scope,
    pub intent: Intent,
    pub preconditions: Preconditions,
    pub risk_bound: RiskBound,
    pub canary: Canary,
    pub rollback: Rollback,
    pub verification: Verification,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Issuer {
    pub principal_id: String,
    pub key_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Authority {
    pub grant_id: String,
    pub scope_digest: String,
    pub expires_at_unix: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scope {
    pub sites: Vec<String>,
    pub devices: Vec<String>,
    pub services: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Intent {
    pub intent_type: String,
    pub payload_digest: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Preconditions {
    pub observed_state_digest: String,
    pub required_capabilities: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RiskBound {
    pub max_devices: usize,
    pub max_sites: usize,
    pub max_affected_services: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Canary {
    pub device_ids: Vec<String>,
    pub promotion_policy_digest: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rollback {
    pub known_good_state_digest: String,
    pub trigger_policy_digest: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Verification {
    pub required_invariants: Vec<String>,
    pub observer_policy_digest: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthorityStatus {
    Verified,
    Rejected,
    Unavailable,
}

/// Facts returned by an external authority verifier.
///
/// The caller must authenticate the grant and establish that its scope digest
/// accurately represents the authorized scope. This crate only compares the
/// returned facts with the contract; it does not perform cryptographic checks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthorityEvidence {
    pub status: AuthorityStatus,
    pub grant_id: String,
    pub scope_digest: String,
    pub valid_until_unix: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidationContext<'a> {
    pub now_unix: u64,
    pub authority: &'a AuthorityEvidence,
    pub observed_state_digest: Option<&'a str>,
    pub available_capabilities: Option<&'a [String]>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValidationStatus {
    Valid,
    Invalid,
    Inconclusive,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidationReport {
    pub status: ValidationStatus,
    pub findings: Vec<String>,
}

fn nonempty(value: &str) -> bool {
    !value.trim().is_empty()
}

fn is_sha256_hex(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn unique_nonempty(values: &[String]) -> bool {
    let mut seen = HashSet::new();
    values
        .iter()
        .all(|value| nonempty(value) && seen.insert(value))
}

fn valid_contract_shape(contract: &NetworkChangeContract, findings: &mut Vec<String>) {
    if !nonempty(&contract.contract_id) || contract.contract_id.len() > 128 {
        findings.push("contract_id is empty or exceeds 128 bytes".into());
    }
    if contract.schema_version != "0.1" {
        findings.push("unsupported schema_version".into());
    }
    if !nonempty(&contract.issuer.principal_id) || !nonempty(&contract.issuer.key_id) {
        findings.push("issuer identity is incomplete".into());
    }
    if !nonempty(&contract.authority.grant_id)
        || !is_sha256_hex(&contract.authority.scope_digest)
    {
        findings.push("authority grant identifier or scope digest is invalid".into());
    }
    if !unique_nonempty(&contract.scope.sites) || contract.scope.sites.is_empty() {
        findings.push("scope sites must be non-empty, unique identifiers".into());
    }
    if !unique_nonempty(&contract.scope.devices) || contract.scope.devices.is_empty() {
        findings.push("scope devices must be non-empty, unique identifiers".into());
    }
    if !unique_nonempty(&contract.scope.services) {
        findings.push("scope services must be unique, non-empty identifiers".into());
    }
    if !nonempty(&contract.intent.intent_type)
        || !is_sha256_hex(&contract.intent.payload_digest)
    {
        findings.push("intent type or payload digest is invalid".into());
    }
    if !is_sha256_hex(&contract.preconditions.observed_state_digest) {
        findings.push("precondition observed-state digest is invalid".into());
    }
    if !unique_nonempty(&contract.preconditions.required_capabilities)
        || contract.preconditions.required_capabilities.is_empty()
    {
        findings.push("required capabilities must be non-empty, unique identifiers".into());
    }
    if contract.risk_bound.max_devices == 0 || contract.risk_bound.max_sites == 0 {
        findings.push("risk bounds must permit at least one device and one site".into());
    }
    if contract.scope.devices.len() > contract.risk_bound.max_devices {
        findings.push("scope exceeds max_devices risk bound".into());
    }
    if contract.scope.sites.len() > contract.risk_bound.max_sites {
        findings.push("scope exceeds max_sites risk bound".into());
    }
    if contract.scope.services.len() > contract.risk_bound.max_affected_services {
        findings.push("scope exceeds max_affected_services risk bound".into());
    }
    if !unique_nonempty(&contract.canary.device_ids) || contract.canary.device_ids.is_empty() {
        findings.push("canary devices must be non-empty, unique identifiers".into());
    }
    if !contract
        .canary
        .device_ids
        .iter()
        .all(|device| contract.scope.devices.contains(device))
    {
        findings.push("canary contains a device outside the authorized scope".into());
    }
    if !is_sha256_hex(&contract.canary.promotion_policy_digest) {
        findings.push("canary promotion policy digest is invalid".into());
    }
    if !is_sha256_hex(&contract.rollback.known_good_state_digest)
        || !is_sha256_hex(&contract.rollback.trigger_policy_digest)
    {
        findings.push("rollback state or trigger-policy digest is invalid".into());
    }
    if !unique_nonempty(&contract.verification.required_invariants)
        || contract.verification.required_invariants.is_empty()
    {
        findings.push("verification invariants must be non-empty and unique".into());
    }
    if !is_sha256_hex(&contract.verification.observer_policy_digest) {
        findings.push("observer policy digest is invalid".into());
    }
}

/// Validate contract shape and the external facts supplied in the context.
///
/// Invalid facts produce Invalid. Missing evidence or an unavailable authority
/// verifier produces Inconclusive. Only complete, matching evidence produces
/// Valid. This function does not authorize or apply a network change.
pub fn validate(
    contract: &NetworkChangeContract,
    context: &ValidationContext<'_>,
) -> ValidationReport {
    let mut invalid = Vec::new();
    let mut inconclusive = Vec::new();

    valid_contract_shape(contract, &mut invalid);

    if contract.created_at_unix > context.now_unix {
        invalid.push("contract creation time is in the future".into());
    }
    if contract.authority.expires_at_unix <= context.now_unix {
        invalid.push("contract authority has expired".into());
    }

    match context.authority.status {
        AuthorityStatus::Verified => {
            if context.authority.grant_id != contract.authority.grant_id {
                invalid.push("verified grant identifier does not match contract".into());
            }
            if context.authority.scope_digest != contract.authority.scope_digest {
                invalid.push("verified grant scope digest does not match contract".into());
            }
            if context.authority.valid_until_unix != contract.authority.expires_at_unix {
                invalid.push("verified grant expiry does not match contract".into());
            }
            if context.authority.valid_until_unix <= context.now_unix {
                invalid.push("verified authority evidence has expired".into());
            }
        }
        AuthorityStatus::Rejected => {
            invalid.push("external authority verifier rejected the grant".into());
        }
        AuthorityStatus::Unavailable => {
            inconclusive.push("external authority verification is unavailable".into());
        }
    }

    match context.observed_state_digest {
        Some(observed) => {
            if !is_sha256_hex(observed) {
                invalid.push("observed-state evidence digest is malformed".into());
            } else if observed != contract.preconditions.observed_state_digest {
                invalid.push("observed state differs from compiled precondition".into());
            }
        }
        None => inconclusive.push("observed-state evidence is unavailable".into()),
    }

    match context.available_capabilities {
        Some(available) => {
            for required in &contract.preconditions.required_capabilities {
                if !available.contains(required) {
                    invalid.push(format!("required capability is unavailable: {required}"));
                }
            }
        }
        None => inconclusive.push("device capability evidence is unavailable".into()),
    }

    if !invalid.is_empty() {
        ValidationReport {
            status: ValidationStatus::Invalid,
            findings: invalid.into_iter().chain(inconclusive).collect(),
        }
    } else if !inconclusive.is_empty() {
        ValidationReport {
            status: ValidationStatus::Inconclusive,
            findings: inconclusive,
        }
    } else {
        ValidationReport {
            status: ValidationStatus::Valid,
            findings: Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn valid_contract() -> NetworkChangeContract {
        NetworkChangeContract {
            contract_id: "ncc-test-001".into(),
            schema_version: "0.1".into(),
            created_at_unix: 1_000,
            issuer: Issuer {
                principal_id: "operator-01".into(),
                key_id: "key-01".into(),
            },
            authority: Authority {
                grant_id: "grant-01".into(),
                scope_digest: "a".repeat(64),
                expires_at_unix: 2_000,
            },
            scope: Scope {
                sites: vec!["site-a".into()],
                devices: vec!["router-a".into(), "router-b".into()],
                services: vec!["payments".into()],
            },
            intent: Intent {
                intent_type: "route-policy-update".into(),
                payload_digest: "b".repeat(64),
            },
            preconditions: Preconditions {
                observed_state_digest: "c".repeat(64),
                required_capabilities: vec!["bgp".into(), "graceful-restart".into()],
            },
            risk_bound: RiskBound {
                max_devices: 2,
                max_sites: 1,
                max_affected_services: 1,
            },
            canary: Canary {
                device_ids: vec!["router-a".into()],
                promotion_policy_digest: "d".repeat(64),
            },
            rollback: Rollback {
                known_good_state_digest: "e".repeat(64),
                trigger_policy_digest: "f".repeat(64),
            },
            verification: Verification {
                required_invariants: vec!["no-route-leak".into(), "service-reachable".into()],
                observer_policy_digest: "1".repeat(64),
            },
        }
    }

    fn authority() -> AuthorityEvidence {
        AuthorityEvidence {
            status: AuthorityStatus::Verified,
            grant_id: "grant-01".into(),
            scope_digest: "a".repeat(64),
            valid_until_unix: 2_000,
        }
    }

    fn capabilities() -> Vec<String> {
        vec!["bgp".into(), "graceful-restart".into()]
    }

    fn context<'a>(
        authority: &'a AuthorityEvidence,
        capabilities: &'a [String],
        observed: &'a str,
    ) -> ValidationContext<'a> {
        ValidationContext {
            now_unix: 1_500,
            authority,
            observed_state_digest: Some(observed),
            available_capabilities: Some(capabilities),
        }
    }

    #[test]
    fn complete_contract_and_evidence_validate() {
        let contract = valid_contract();
        let grant = authority();
        let caps = capabilities();
        let report = validate(
            &contract,
            &context(&grant, &caps, &"c".repeat(64)),
        );
        assert_eq!(report.status, ValidationStatus::Valid);
        assert!(report.findings.is_empty());
    }

    #[test]
    fn unavailable_authority_is_inconclusive() {
        let contract = valid_contract();
        let mut grant = authority();
        grant.status = AuthorityStatus::Unavailable;
        let caps = capabilities();
        let report = validate(
            &contract,
            &context(&grant, &caps, &"c".repeat(64)),
        );
        assert_eq!(report.status, ValidationStatus::Inconclusive);
    }

    #[test]
    fn rejected_authority_is_invalid() {
        let contract = valid_contract();
        let mut grant = authority();
        grant.status = AuthorityStatus::Rejected;
        let caps = capabilities();
        let report = validate(
            &contract,
            &context(&grant, &caps, &"c".repeat(64)),
        );
        assert_eq!(report.status, ValidationStatus::Invalid);
    }

    #[test]
    fn stale_observed_state_is_invalid() {
        let contract = valid_contract();
        let grant = authority();
        let caps = capabilities();
        let report = validate(&contract, &context(&grant, &caps, &"9".repeat(64)));
        assert_eq!(report.status, ValidationStatus::Invalid);
        assert!(report.findings.iter().any(|item| item.contains("observed state")));
    }

    #[test]
    fn unsupported_capability_is_invalid() {
        let contract = valid_contract();
        let grant = authority();
        let caps = vec!["bgp".into()];
        let report = validate(
            &contract,
            &context(&grant, &caps, &"c".repeat(64)),
        );
        assert_eq!(report.status, ValidationStatus::Invalid);
    }

    #[test]
    fn canary_outside_scope_is_invalid() {
        let mut contract = valid_contract();
        contract.canary.device_ids = vec!["unlisted-router".into()];
        let grant = authority();
        let caps = capabilities();
        let report = validate(
            &contract,
            &context(&grant, &caps, &"c".repeat(64)),
        );
        assert_eq!(report.status, ValidationStatus::Invalid);
    }

    #[test]
    fn expired_contract_is_invalid() {
        let mut contract = valid_contract();
        contract.authority.expires_at_unix = 1_400;
        let mut grant = authority();
        grant.valid_until_unix = 1_400;
        let caps = capabilities();
        let report = validate(
            &contract,
            &context(&grant, &caps, &"c".repeat(64)),
        );
        assert_eq!(report.status, ValidationStatus::Invalid);
    }

    #[test]
    fn missing_observation_is_inconclusive() {
        let contract = valid_contract();
        let grant = authority();
        let caps = capabilities();
        let ctx = ValidationContext {
            now_unix: 1_500,
            authority: &grant,
            observed_state_digest: None,
            available_capabilities: Some(&caps),
        };
        let report = validate(&contract, &ctx);
        assert_eq!(report.status, ValidationStatus::Inconclusive);
    }

    #[test]
    fn risk_bound_violation_is_invalid() {
        let mut contract = valid_contract();
        contract.risk_bound.max_devices = 1;
        let grant = authority();
        let caps = capabilities();
        let report = validate(
            &contract,
            &context(&grant, &caps, &"c".repeat(64)),
        );
        assert_eq!(report.status, ValidationStatus::Invalid);
    }
}
