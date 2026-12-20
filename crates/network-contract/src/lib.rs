// SPDX-License-Identifier: AGPL-3.0-or-later
//! Typed, fail-closed validation for the Network Change Contract proposal.
//!
//! This crate validates contract structure and checks supplied authority,
//! observed-state and capability evidence. It does not parse JSON, verify
//! signatures, canonicalize scope digests, contact devices or execute changes.
//! Those responsibilities belong to explicit adapters and trusted verifiers.

use std::collections::{BTreeMap, BTreeSet, HashSet};

use network_capability::{
    AssessmentOutcome, CapabilityAssessment, CapabilityFinding, FindingOutcome,
};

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
    /// Digest of the canonical, per-device capability assessment set.
    pub capability_assessment_digest: String,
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
    pub capability_assessments: Option<&'a [CapabilityAssessment]>,
    pub capability_assessment_digest: Option<&'a str>,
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
    if !nonempty(&contract.authority.grant_id) || !is_sha256_hex(&contract.authority.scope_digest) {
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
    if !nonempty(&contract.intent.intent_type) || !is_sha256_hex(&contract.intent.payload_digest) {
        findings.push("intent type or payload digest is invalid".into());
    }
    if !is_sha256_hex(&contract.preconditions.observed_state_digest) {
        findings.push("precondition observed-state digest is invalid".into());
    }
    if !is_sha256_hex(&contract.preconditions.capability_assessment_digest) {
        findings.push("precondition capability-assessment digest is invalid".into());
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
    if contract.authority.expires_at_unix <= contract.created_at_unix {
        invalid.push("contract authority expiry must follow contract creation".into());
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

    match context.capability_assessment_digest {
        Some(digest) if digest == contract.preconditions.capability_assessment_digest => {}
        Some(_) => {
            invalid.push("capability-assessment digest does not match contract precondition".into())
        }
        None => inconclusive.push("capability-assessment digest is unavailable".into()),
    }

    match context.capability_assessments {
        Some(assessments) => {
            // Index once: validation must scale with the supplied evidence set,
            // not rescan all assessments for every scoped device.
            let scoped_devices: BTreeSet<&str> =
                contract.scope.devices.iter().map(String::as_str).collect();
            let mut assessment_index: BTreeMap<&str, Vec<&CapabilityAssessment>> =
                BTreeMap::new();

            for assessment in assessments {
                let device_id = assessment.target.platform_id.as_str();
                if !scoped_devices.contains(device_id) {
                    invalid.push(format!(
                        "capability assessment contains out-of-scope device: {device_id}"
                    ));
                }
                assessment_index
                    .entry(device_id)
                    .or_default()
                    .push(assessment);
            }

            for device_id in &contract.scope.devices {
                let Some(matching) = assessment_index.get(device_id.as_str()) else {
                    inconclusive.push(format!(
                        "capability assessment is missing for scoped device: {device_id}"
                    ));
                    continue;
                };
                if matching.len() != 1 {
                    inconclusive.push(format!(
                        "multiple capability assessments exist for scoped device: {device_id}"
                    ));
                    continue;
                }

                let assessment = matching[0];
                if !assessment.target.is_complete() {
                    inconclusive.push(format!(
                        "capability assessment target identity is incomplete: {device_id}"
                    ));
                    continue;
                }

                match assessment.outcome {
                    AssessmentOutcome::Unsupported => {
                        invalid.push(format!(
                            "one or more required capabilities are unsupported on device: {device_id}"
                        ));
                    }
                    AssessmentOutcome::Inconclusive => {
                        inconclusive.push(format!(
                            "capability assessment is inconclusive for device: {device_id}"
                        ));
                    }
                    AssessmentOutcome::Satisfied => {
                        let mut finding_index: BTreeMap<&str, Vec<&CapabilityFinding>> =
                            BTreeMap::new();
                        for finding in &assessment.findings {
                            finding_index
                                .entry(finding.capability_id.as_str())
                                .or_default()
                                .push(finding);
                        }

                        for required in &contract.preconditions.required_capabilities {
                            match finding_index.get(required.as_str()) {
                                None => inconclusive.push(format!(
                                    "required capability {required} is absent from the assessment for device {device_id}"
                                )),
                                Some(findings) if findings.len() != 1 => inconclusive.push(format!(
                                    "required capability {required} has duplicate findings on device {device_id}"
                                )),
                                Some(findings) => match findings[0].outcome {
                                    FindingOutcome::Satisfied => {}
                                    FindingOutcome::Unsupported => invalid.push(format!(
                                        "required capability {required} is unsupported on device {device_id}"
                                    )),
                                    FindingOutcome::Inconclusive => inconclusive.push(format!(
                                        "required capability {required} is inconclusive on device {device_id}"
                                    )),
                                },
                            }
                        }
                    }
                }
            }
        }
        None => inconclusive.push("per-device capability assessments are unavailable".into()),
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

/// Lifecycle state for a single Network Change Contract.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContractState {
    Draft,
    Validated,
    Authorized,
    Staged,
    Canary,
    RollingOut,
    Verifying,
    Committed,
    RollingBack,
    RolledBack,
    Aborted,
}

/// Fresh evidence required to authorize a lifecycle transition.
///
/// Every value is optional deliberately: missing evidence is distinguishable
/// from a negative observation. A caller must refresh these facts immediately
/// before each transition; stale booleans are not durable authorization.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TransitionEvidence {
    pub validation: Option<ValidationStatus>,
    pub authority_current: Option<bool>,
    pub preconditions_current: Option<bool>,
    pub rollback_ready: Option<bool>,
    pub canary_verified: Option<bool>,
    pub rollout_complete: Option<bool>,
    pub verification_complete: Option<bool>,
    pub known_good_state_available: Option<bool>,
    pub rollback_verified: Option<bool>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransitionError {
    InvalidTransition,
    MissingEvidence(&'static str),
    RejectedEvidence(&'static str),
}

fn require_true(value: Option<bool>, name: &'static str) -> Result<(), TransitionError> {
    match value {
        Some(true) => Ok(()),
        Some(false) => Err(TransitionError::RejectedEvidence(name)),
        None => Err(TransitionError::MissingEvidence(name)),
    }
}

/// Apply one guarded lifecycle transition.
///
/// This is a pure state-transition guard. It does not persist an audit log,
/// authenticate the evidence, communicate with devices, or perform a change.
/// The caller must bind evidence to the current contract and append the
/// accepted transition to a durable, tamper-evident event log.
///
/// Rollback is intentionally based on the contract's previously authorized
/// rollback plan and availability of the known-good state. It does not require
/// a still-live change grant: a grant expiring during a failed rollout must
/// not prevent a bounded, pre-authorized restoration.
pub fn transition_state(
    current: ContractState,
    next: ContractState,
    evidence: &TransitionEvidence,
) -> Result<ContractState, TransitionError> {
    use ContractState::*;

    match (current, next) {
        (Draft, Validated) => match evidence.validation {
            Some(ValidationStatus::Valid) => Ok(Validated),
            Some(ValidationStatus::Invalid) => {
                Err(TransitionError::RejectedEvidence("contract validation"))
            }
            Some(ValidationStatus::Inconclusive) | None => Err(TransitionError::MissingEvidence(
                "complete contract validation",
            )),
        },
        (Validated, Authorized) => {
            require_true(evidence.authority_current, "current authorized grant")?;
            Ok(Authorized)
        }
        (Authorized, Staged) => {
            require_true(evidence.authority_current, "current authorized grant")?;
            require_true(
                evidence.preconditions_current,
                "current observed preconditions",
            )?;
            require_true(evidence.rollback_ready, "pre-authorized rollback readiness")?;
            Ok(Staged)
        }
        (Staged, Canary) => {
            require_true(evidence.authority_current, "current authorized grant")?;
            require_true(
                evidence.preconditions_current,
                "current observed preconditions",
            )?;
            require_true(evidence.rollback_ready, "pre-authorized rollback readiness")?;
            Ok(Canary)
        }
        (Canary, RollingOut) => {
            require_true(evidence.authority_current, "current authorized grant")?;
            require_true(
                evidence.canary_verified,
                "successful independent canary verification",
            )?;
            Ok(RollingOut)
        }
        (RollingOut, Verifying) => {
            require_true(evidence.authority_current, "current authorized grant")?;
            require_true(evidence.rollout_complete, "complete bounded rollout")?;
            Ok(Verifying)
        }
        (Verifying, Committed) => {
            require_true(evidence.authority_current, "current authorized grant")?;
            require_true(
                evidence.verification_complete,
                "complete independent post-change verification",
            )?;
            Ok(Committed)
        }
        (Staged | Canary | RollingOut | Verifying, RollingBack) => {
            require_true(evidence.rollback_ready, "pre-authorized rollback plan")?;
            require_true(
                evidence.known_good_state_available,
                "known-good state availability",
            )?;
            Ok(RollingBack)
        }
        (RollingBack, RolledBack) => {
            require_true(
                evidence.rollback_verified,
                "independent rollback verification",
            )?;
            Ok(RolledBack)
        }
        (Draft | Validated | Authorized | Staged, Aborted) => Ok(Aborted),
        _ => Err(TransitionError::InvalidTransition),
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
                capability_assessment_digest: "2".repeat(64),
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

    fn capability_target(device_id: &str) -> network_capability::TargetIdentity {
        network_capability::TargetIdentity {
            platform_id: device_id.into(),
            vendor: "ExampleVendor".into(),
            model: "Router-A".into(),
            board_revision: "rev-a".into(),
            forwarding_silicon: "cpu-forwarding".into(),
            firmware_version: Some("fw-1.0".into()),
            nos_name: "FRR".into(),
            nos_version: "10.7.1".into(),
            kernel_version: Some("6.12".into()),
            driver_version: "linux-netdev".into(),
            sdk_version: None,
            sai_version: None,
        }
    }

    fn capability_assessments(
        graceful_restart_status: network_capability::CapabilityStatus,
    ) -> Vec<CapabilityAssessment> {
        use network_capability::{assess, CapabilityRecord, CapabilityRequirement, EvidenceLevel};

        ["router-a", "router-b"]
            .into_iter()
            .map(|device_id| {
                let target = capability_target(device_id);
                let requirements = vec![
                    CapabilityRequirement {
                        capability_id: "bgp".into(),
                        minimum_evidence_level: EvidenceLevel::SoftwareLab,
                    },
                    CapabilityRequirement {
                        capability_id: "graceful-restart".into(),
                        minimum_evidence_level: EvidenceLevel::SoftwareLab,
                    },
                ];
                let records = vec![
                    CapabilityRecord {
                        target: target.clone(),
                        capability_id: "bgp".into(),
                        status: network_capability::CapabilityStatus::Verified,
                        evidence_level: Some(EvidenceLevel::HardwareInLoop),
                        evidence_digest: Some("a".repeat(64)),
                        source_reference: Some(format!("{device_id}-bgp-fixture")),
                        observed_at_unix: Some(1_000),
                        expires_at_unix: Some(3_000),
                    },
                    CapabilityRecord {
                        target: target.clone(),
                        capability_id: "graceful-restart".into(),
                        status: graceful_restart_status,
                        evidence_level: Some(EvidenceLevel::HardwareInLoop),
                        evidence_digest: Some("b".repeat(64)),
                        source_reference: Some(format!("{device_id}-gr-fixture")),
                        observed_at_unix: Some(1_000),
                        expires_at_unix: Some(3_000),
                    },
                ];
                assess(&target, &requirements, &records, 1_500)
            })
            .collect()
    }

    fn context<'a>(
        authority: &'a AuthorityEvidence,
        assessments: &'a [CapabilityAssessment],
        assessment_digest: &'a str,
        observed: &'a str,
    ) -> ValidationContext<'a> {
        ValidationContext {
            now_unix: 1_500,
            authority,
            observed_state_digest: Some(observed),
            capability_assessments: Some(assessments),
            capability_assessment_digest: Some(assessment_digest),
        }
    }

    fn good_transition_evidence() -> TransitionEvidence {
        TransitionEvidence {
            validation: Some(ValidationStatus::Valid),
            authority_current: Some(true),
            preconditions_current: Some(true),
            rollback_ready: Some(true),
            canary_verified: Some(true),
            rollout_complete: Some(true),
            verification_complete: Some(true),
            known_good_state_available: Some(true),
            rollback_verified: Some(true),
        }
    }

    #[test]
    fn lifecycle_requires_each_ordered_gate() {
        let evidence = good_transition_evidence();
        let mut state = ContractState::Draft;
        for next in [
            ContractState::Validated,
            ContractState::Authorized,
            ContractState::Staged,
            ContractState::Canary,
            ContractState::RollingOut,
            ContractState::Verifying,
            ContractState::Committed,
        ] {
            state = transition_state(state, next, &evidence).expect("guarded transition");
        }
        assert_eq!(state, ContractState::Committed);
    }

    #[test]
    fn lifecycle_rejects_skipped_authorization() {
        let evidence = good_transition_evidence();
        assert_eq!(
            transition_state(ContractState::Draft, ContractState::Staged, &evidence),
            Err(TransitionError::InvalidTransition)
        );
    }

    #[test]
    fn inconclusive_validation_cannot_advance() {
        let evidence = TransitionEvidence {
            validation: Some(ValidationStatus::Inconclusive),
            ..TransitionEvidence::default()
        };
        assert_eq!(
            transition_state(ContractState::Draft, ContractState::Validated, &evidence),
            Err(TransitionError::MissingEvidence(
                "complete contract validation"
            ))
        );
    }

    #[test]
    fn invalid_validation_cannot_advance() {
        let evidence = TransitionEvidence {
            validation: Some(ValidationStatus::Invalid),
            ..TransitionEvidence::default()
        };
        assert_eq!(
            transition_state(ContractState::Draft, ContractState::Validated, &evidence),
            Err(TransitionError::RejectedEvidence("contract validation"))
        );
    }

    #[test]
    fn stale_preconditions_block_staging() {
        let evidence = TransitionEvidence {
            authority_current: Some(true),
            preconditions_current: Some(false),
            rollback_ready: Some(true),
            ..TransitionEvidence::default()
        };
        assert_eq!(
            transition_state(ContractState::Authorized, ContractState::Staged, &evidence),
            Err(TransitionError::RejectedEvidence(
                "current observed preconditions"
            ))
        );
    }

    #[test]
    fn unverified_canary_cannot_promote() {
        let evidence = TransitionEvidence {
            authority_current: Some(true),
            canary_verified: Some(false),
            ..TransitionEvidence::default()
        };
        assert_eq!(
            transition_state(ContractState::Canary, ContractState::RollingOut, &evidence),
            Err(TransitionError::RejectedEvidence(
                "successful independent canary verification"
            ))
        );
    }

    #[test]
    fn incomplete_verification_cannot_commit() {
        let evidence = TransitionEvidence {
            authority_current: Some(true),
            verification_complete: None,
            ..TransitionEvidence::default()
        };
        assert_eq!(
            transition_state(
                ContractState::Verifying,
                ContractState::Committed,
                &evidence
            ),
            Err(TransitionError::MissingEvidence(
                "complete independent post-change verification"
            ))
        );
    }

    #[test]
    fn preauthorized_rollback_does_not_depend_on_live_grant() {
        let evidence = TransitionEvidence {
            rollback_ready: Some(true),
            known_good_state_available: Some(true),
            authority_current: Some(false),
            ..TransitionEvidence::default()
        };
        assert_eq!(
            transition_state(
                ContractState::RollingOut,
                ContractState::RollingBack,
                &evidence
            ),
            Ok(ContractState::RollingBack)
        );
    }

    #[test]
    fn rollback_requires_independent_verification() {
        let evidence = TransitionEvidence {
            rollback_verified: Some(false),
            ..TransitionEvidence::default()
        };
        assert_eq!(
            transition_state(
                ContractState::RollingBack,
                ContractState::RolledBack,
                &evidence
            ),
            Err(TransitionError::RejectedEvidence(
                "independent rollback verification"
            ))
        );
    }

    #[test]
    fn committed_state_is_terminal() {
        let evidence = good_transition_evidence();
        assert_eq!(
            transition_state(
                ContractState::Committed,
                ContractState::RollingBack,
                &evidence
            ),
            Err(TransitionError::InvalidTransition)
        );
    }

    #[test]
    fn complete_contract_and_evidence_validate() {
        let contract = valid_contract();
        let grant = authority();
        let assessments = capability_assessments(network_capability::CapabilityStatus::Verified);
        let report = validate(
            &contract,
            &context(&grant, &assessments, &"2".repeat(64), &"c".repeat(64)),
        );
        assert_eq!(report.status, ValidationStatus::Valid);
        assert!(report.findings.is_empty());
    }

    #[test]
    fn unavailable_authority_is_inconclusive() {
        let contract = valid_contract();
        let mut grant = authority();
        grant.status = AuthorityStatus::Unavailable;
        let assessments = capability_assessments(network_capability::CapabilityStatus::Verified);
        let report = validate(
            &contract,
            &context(&grant, &assessments, &"2".repeat(64), &"c".repeat(64)),
        );
        assert_eq!(report.status, ValidationStatus::Inconclusive);
    }

    #[test]
    fn rejected_authority_is_invalid() {
        let contract = valid_contract();
        let mut grant = authority();
        grant.status = AuthorityStatus::Rejected;
        let assessments = capability_assessments(network_capability::CapabilityStatus::Verified);
        let report = validate(
            &contract,
            &context(&grant, &assessments, &"2".repeat(64), &"c".repeat(64)),
        );
        assert_eq!(report.status, ValidationStatus::Invalid);
    }

    #[test]
    fn stale_observed_state_is_invalid() {
        let contract = valid_contract();
        let grant = authority();
        let assessments = capability_assessments(network_capability::CapabilityStatus::Verified);
        let report = validate(
            &contract,
            &context(&grant, &assessments, &"2".repeat(64), &"9".repeat(64)),
        );
        assert_eq!(report.status, ValidationStatus::Invalid);
        assert!(report
            .findings
            .iter()
            .any(|item| item.contains("observed state")));
    }

    #[test]
    fn unsupported_capability_is_invalid() {
        let contract = valid_contract();
        let grant = authority();
        let assessments = capability_assessments(network_capability::CapabilityStatus::Unsupported);
        let report = validate(
            &contract,
            &context(&grant, &assessments, &"2".repeat(64), &"c".repeat(64)),
        );
        assert_eq!(report.status, ValidationStatus::Invalid);
    }

    #[test]
    fn missing_per_device_capability_assessment_is_inconclusive() {
        let contract = valid_contract();
        let grant = authority();
        let all = capability_assessments(network_capability::CapabilityStatus::Verified);
        let partial = vec![all[0].clone()];
        let report = validate(
            &contract,
            &context(&grant, &partial, &"2".repeat(64), &"c".repeat(64)),
        );
        assert_eq!(report.status, ValidationStatus::Inconclusive);
        assert!(report
            .findings
            .iter()
            .any(|finding| finding.contains("router-b")));
    }

    #[test]
    fn inconclusive_capability_assessment_blocks_validation() {
        let contract = valid_contract();
        let grant = authority();
        let assessments = capability_assessments(network_capability::CapabilityStatus::Advertised);
        let report = validate(
            &contract,
            &context(&grant, &assessments, &"2".repeat(64), &"c".repeat(64)),
        );
        assert_eq!(report.status, ValidationStatus::Inconclusive);
    }

    #[test]
    fn duplicate_per_device_assessments_are_inconclusive() {
        let contract = valid_contract();
        let grant = authority();
        let all = capability_assessments(network_capability::CapabilityStatus::Verified);
        let duplicated = vec![all[0].clone(), all[0].clone(), all[1].clone()];
        let report = validate(
            &contract,
            &context(&grant, &duplicated, &"2".repeat(64), &"c".repeat(64)),
        );
        assert_eq!(report.status, ValidationStatus::Inconclusive);
    }

    #[test]
    fn out_of_scope_device_assessment_is_invalid() {
        let contract = valid_contract();
        let grant = authority();
        let mut assessments =
            capability_assessments(network_capability::CapabilityStatus::Verified);
        let mut rogue = assessments[0].clone();
        rogue.target.platform_id = "router-rogue".into();
        assessments[0] = rogue;
        let report = validate(
            &contract,
            &context(&grant, &assessments, &"2".repeat(64), &"c".repeat(64)),
        );
        assert_eq!(report.status, ValidationStatus::Invalid);
    }

    #[test]
    fn mismatched_capability_assessment_digest_is_invalid() {
        let contract = valid_contract();
        let grant = authority();
        let assessments = capability_assessments(network_capability::CapabilityStatus::Verified);
        let report = validate(
            &contract,
            &context(&grant, &assessments, &"9".repeat(64), &"c".repeat(64)),
        );
        assert_eq!(report.status, ValidationStatus::Invalid);
    }

    #[test]
    fn canary_outside_scope_is_invalid() {
        let mut contract = valid_contract();
        contract.canary.device_ids = vec!["unlisted-router".into()];
        let grant = authority();
        let assessments = capability_assessments(network_capability::CapabilityStatus::Verified);
        let report = validate(
            &contract,
            &context(&grant, &assessments, &"2".repeat(64), &"c".repeat(64)),
        );
        assert_eq!(report.status, ValidationStatus::Invalid);
    }

    #[test]
    fn expired_contract_is_invalid() {
        let mut contract = valid_contract();
        contract.authority.expires_at_unix = 1_400;
        let mut grant = authority();
        grant.valid_until_unix = 1_400;
        let assessments = capability_assessments(network_capability::CapabilityStatus::Verified);
        let report = validate(
            &contract,
            &context(&grant, &assessments, &"2".repeat(64), &"c".repeat(64)),
        );
        assert_eq!(report.status, ValidationStatus::Invalid);
    }

    #[test]
    fn missing_observation_is_inconclusive() {
        let contract = valid_contract();
        let grant = authority();
        let assessments = capability_assessments(network_capability::CapabilityStatus::Verified);
        let assessment_digest = "2".repeat(64);
        let ctx = ValidationContext {
            now_unix: 1_500,
            authority: &grant,
            observed_state_digest: None,
            capability_assessments: Some(&assessments),
            capability_assessment_digest: Some(&assessment_digest),
        };
        let report = validate(&contract, &ctx);
        assert_eq!(report.status, ValidationStatus::Inconclusive);
    }

    #[test]
    fn risk_bound_violation_is_invalid() {
        let mut contract = valid_contract();
        contract.risk_bound.max_devices = 1;
        let grant = authority();
        let assessments = capability_assessments(network_capability::CapabilityStatus::Verified);
        let report = validate(
            &contract,
            &context(&grant, &assessments, &"2".repeat(64), &"c".repeat(64)),
        );
        assert_eq!(report.status, ValidationStatus::Invalid);
    }
}
