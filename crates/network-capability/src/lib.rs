// SPDX-License-Identifier: AGPL-3.0-or-later
//! Exact-target capability assessment for network hardware and NOS features.
//!
//! Vendor documentation and generic API presence are not qualification. A
//! required capability is Satisfied only when an unexpired, evidence-bound
//! verification exists for the exact target tuple and meets the requested
//! evidence level. This crate compares supplied records; it does not fetch
//! vendor data, hash artifacts, verify signatures or run device tests.

use std::collections::HashSet;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TargetIdentity {
    pub platform_id: String,
    pub vendor: String,
    pub model: String,
    pub board_revision: String,
    pub forwarding_silicon: String,
    pub firmware_version: Option<String>,
    pub nos_name: String,
    pub nos_version: String,
    pub kernel_version: Option<String>,
    pub driver_version: String,
    pub sdk_version: Option<String>,
    pub sai_version: Option<String>,
}

impl TargetIdentity {
    /// Required identity fields must be populated. Optional version fields
    /// are part of exact equality: None is not treated as a wildcard.
    pub fn is_complete(&self) -> bool {
        [
            self.platform_id.as_str(),
            self.vendor.as_str(),
            self.model.as_str(),
            self.board_revision.as_str(),
            self.forwarding_silicon.as_str(),
            self.nos_name.as_str(),
            self.nos_version.as_str(),
            self.driver_version.as_str(),
        ]
        .iter()
        .all(|value| !value.trim().is_empty())
            && [
                self.firmware_version.as_deref(),
                self.kernel_version.as_deref(),
                self.sdk_version.as_deref(),
                self.sai_version.as_deref(),
            ]
            .iter()
            .all(|value| value.is_none_or(|value| !value.trim().is_empty()))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum EvidenceLevel {
    SoftwareLab,
    HardwareInLoop,
    PhysicalDeployment,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CapabilityStatus {
    /// A test produced evidence for this exact target tuple.
    Verified,
    /// Vendor or upstream documentation claims support; not sufficient
    /// to satisfy a required capability.
    Advertised,
    /// Experimental or prototype support without completed qualification.
    Experimental,
    /// Current evidence establishes that this target lacks the feature.
    Unsupported,
    /// No reliable conclusion is available.
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CapabilityRecord {
    pub target: TargetIdentity,
    pub capability_id: String,
    pub status: CapabilityStatus,
    pub evidence_level: Option<EvidenceLevel>,
    pub evidence_digest: Option<String>,
    pub source_reference: Option<String>,
    pub observed_at_unix: Option<u64>,
    pub expires_at_unix: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CapabilityRequirement {
    pub capability_id: String,
    pub minimum_evidence_level: EvidenceLevel,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FindingOutcome {
    Satisfied,
    Unsupported,
    Inconclusive,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssessmentOutcome {
    Satisfied,
    Unsupported,
    Inconclusive,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CapabilityFinding {
    pub capability_id: String,
    pub outcome: FindingOutcome,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CapabilityAssessment {
    pub target: TargetIdentity,
    pub outcome: AssessmentOutcome,
    pub findings: Vec<CapabilityFinding>,
}

fn is_sha256_hex(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn verified_evidence_level(
    record: &CapabilityRecord,
    now_unix: u64,
) -> Result<EvidenceLevel, &'static str> {
    let digest = record
        .evidence_digest
        .as_deref()
        .ok_or("evidence digest is missing")?;
    if !is_sha256_hex(digest) {
        return Err("evidence digest is not a 64-character SHA-256 hex value");
    }
    if !record
        .source_reference
        .as_deref()
        .is_some_and(|value| !value.trim().is_empty())
    {
        return Err("evidence source reference is missing");
    }
    let observed_at = record
        .observed_at_unix
        .ok_or("evidence observation time is missing")?;
    if observed_at > now_unix {
        return Err("evidence observation time is in the future");
    }
    let expires_at = record.expires_at_unix.ok_or("evidence expiry is missing")?;
    if expires_at <= observed_at {
        return Err("evidence expiry does not follow observation time");
    }
    if expires_at <= now_unix {
        return Err("evidence has expired");
    }
    record.evidence_level.ok_or("evidence level is missing")
}

/// Resolve required capabilities against an exact hardware/software tuple.
///
/// Missing, advertised, experimental, stale or mismatched records are
/// Inconclusive. Only explicit, current evidence of non-support produces
/// Unsupported. A verified record must have a well-formed digest and source
/// reference. Artifact content and signatures must be checked by the caller.
pub fn assess(
    target: &TargetIdentity,
    requirements: &[CapabilityRequirement],
    inventory: &[CapabilityRecord],
    now_unix: u64,
) -> CapabilityAssessment {
    if requirements.is_empty() {
        return CapabilityAssessment {
            target: target.clone(),
            outcome: AssessmentOutcome::Inconclusive,
            findings: vec![CapabilityFinding {
                capability_id: "*".into(),
                outcome: FindingOutcome::Inconclusive,
                reason: "no required capabilities were supplied".into(),
            }],
        };
    }

    if !target.is_complete() {
        return CapabilityAssessment {
            target: target.clone(),
            outcome: AssessmentOutcome::Inconclusive,
            findings: requirements
                .iter()
                .map(|requirement| CapabilityFinding {
                    capability_id: requirement.capability_id.clone(),
                    outcome: FindingOutcome::Inconclusive,
                    reason: "target identity tuple is incomplete".into(),
                })
                .collect(),
        };
    }

    let mut seen = HashSet::new();
    let mut findings = Vec::with_capacity(requirements.len());
    for requirement in requirements {
        if requirement.capability_id.trim().is_empty() {
            findings.push(CapabilityFinding {
                capability_id: requirement.capability_id.clone(),
                outcome: FindingOutcome::Inconclusive,
                reason: "required capability identifier is empty".into(),
            });
            continue;
        }
        if !seen.insert(requirement.capability_id.as_str()) {
            findings.push(CapabilityFinding {
                capability_id: requirement.capability_id.clone(),
                outcome: FindingOutcome::Inconclusive,
                reason: "required capability identifier is duplicated".into(),
            });
            continue;
        }

        let matching: Vec<&CapabilityRecord> = inventory
            .iter()
            .filter(|record| {
                record.capability_id == requirement.capability_id && record.target == *target
            })
            .collect();

        if matching.len() > 1 {
            findings.push(CapabilityFinding {
                capability_id: requirement.capability_id.clone(),
                outcome: FindingOutcome::Inconclusive,
                reason: "multiple records exist for the same exact target and capability".into(),
            });
            continue;
        }

        let Some(record) = matching.into_iter().next() else {
            let reason = if inventory
                .iter()
                .any(|record| record.capability_id == requirement.capability_id)
            {
                "capability records exist, but only for a different target tuple"
            } else {
                "no capability record exists for this target"
            };
            findings.push(CapabilityFinding {
                capability_id: requirement.capability_id.clone(),
                outcome: FindingOutcome::Inconclusive,
                reason: reason.into(),
            });
            continue;
        };

        let finding = match record.status {
            CapabilityStatus::Verified | CapabilityStatus::Unsupported => {
                match verified_evidence_level(record, now_unix) {
                    Err(reason) => CapabilityFinding {
                        capability_id: requirement.capability_id.clone(),
                        outcome: FindingOutcome::Inconclusive,
                        reason: reason.into(),
                    },
                    Ok(level) if level < requirement.minimum_evidence_level => CapabilityFinding {
                        capability_id: requirement.capability_id.clone(),
                        outcome: FindingOutcome::Inconclusive,
                        reason: "evidence is below the required evidence level".into(),
                    },
                    Ok(_) if record.status == CapabilityStatus::Verified => CapabilityFinding {
                        capability_id: requirement.capability_id.clone(),
                        outcome: FindingOutcome::Satisfied,
                        reason: "exact target has current evidence at the required level".into(),
                    },
                    Ok(_) => CapabilityFinding {
                        capability_id: requirement.capability_id.clone(),
                        outcome: FindingOutcome::Unsupported,
                        reason:
                            "current evidence establishes that the target lacks this capability"
                                .into(),
                    },
                }
            }
            CapabilityStatus::Advertised => CapabilityFinding {
                capability_id: requirement.capability_id.clone(),
                outcome: FindingOutcome::Inconclusive,
                reason: "vendor or upstream documentation claim is not qualification evidence"
                    .into(),
            },
            CapabilityStatus::Experimental => CapabilityFinding {
                capability_id: requirement.capability_id.clone(),
                outcome: FindingOutcome::Inconclusive,
                reason: "capability is experimental and has not been qualified".into(),
            },
            CapabilityStatus::Unknown => CapabilityFinding {
                capability_id: requirement.capability_id.clone(),
                outcome: FindingOutcome::Inconclusive,
                reason: "capability status is unknown".into(),
            },
        };
        findings.push(finding);
    }

    let outcome = if findings
        .iter()
        .any(|finding| finding.outcome == FindingOutcome::Unsupported)
    {
        AssessmentOutcome::Unsupported
    } else if findings
        .iter()
        .any(|finding| finding.outcome == FindingOutcome::Inconclusive)
    {
        AssessmentOutcome::Inconclusive
    } else {
        AssessmentOutcome::Satisfied
    };

    CapabilityAssessment {
        target: target.clone(),
        outcome,
        findings,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn target() -> TargetIdentity {
        TargetIdentity {
            platform_id: "switch-lab-a".into(),
            vendor: "ExampleVendor".into(),
            model: "Whitebox-48x25G".into(),
            board_revision: "rev-c".into(),
            forwarding_silicon: "asic-x".into(),
            firmware_version: Some("fw-4.2".into()),
            nos_name: "SONiC".into(),
            nos_version: "2026.11".into(),
            kernel_version: Some("6.12".into()),
            driver_version: "driver-3.1".into(),
            sdk_version: Some("sdk-9.0".into()),
            sai_version: Some("sai-1.15".into()),
        }
    }

    fn requirement(level: EvidenceLevel) -> CapabilityRequirement {
        CapabilityRequirement {
            capability_id: "bgp-graceful-restart".into(),
            minimum_evidence_level: level,
        }
    }

    fn verified_record() -> CapabilityRecord {
        CapabilityRecord {
            target: target(),
            capability_id: "bgp-graceful-restart".into(),
            status: CapabilityStatus::Verified,
            evidence_level: Some(EvidenceLevel::HardwareInLoop),
            evidence_digest: Some("a".repeat(64)),
            source_reference: Some("lab-run-2026-001".into()),
            observed_at_unix: Some(100),
            expires_at_unix: Some(300),
        }
    }

    #[test]
    fn exact_current_hardware_evidence_satisfies_requirement() {
        let assessment = assess(
            &target(),
            &[requirement(EvidenceLevel::HardwareInLoop)],
            &[verified_record()],
            200,
        );
        assert_eq!(assessment.outcome, AssessmentOutcome::Satisfied);
    }

    #[test]
    fn advertised_vendor_claim_is_inconclusive() {
        let mut record = verified_record();
        record.status = CapabilityStatus::Advertised;
        record.evidence_level = None;
        record.evidence_digest = None;
        record.observed_at_unix = None;
        record.expires_at_unix = None;
        let assessment = assess(
            &target(),
            &[requirement(EvidenceLevel::SoftwareLab)],
            &[record],
            200,
        );
        assert_eq!(assessment.outcome, AssessmentOutcome::Inconclusive);
    }

    #[test]
    fn unsupported_with_current_evidence_blocks_requirement() {
        let mut record = verified_record();
        record.status = CapabilityStatus::Unsupported;
        let assessment = assess(
            &target(),
            &[requirement(EvidenceLevel::HardwareInLoop)],
            &[record],
            200,
        );
        assert_eq!(assessment.outcome, AssessmentOutcome::Unsupported);
    }

    #[test]
    fn expired_evidence_is_inconclusive() {
        let mut record = verified_record();
        record.expires_at_unix = Some(200);
        let assessment = assess(
            &target(),
            &[requirement(EvidenceLevel::SoftwareLab)],
            &[record],
            200,
        );
        assert_eq!(assessment.outcome, AssessmentOutcome::Inconclusive);
        assert!(assessment.findings[0].reason.contains("expired"));
    }

    #[test]
    fn a_different_nos_version_is_not_a_match() {
        let mut other = target();
        other.nos_version = "2026.10".into();
        let mut record = verified_record();
        record.target = other;
        let assessment = assess(
            &target(),
            &[requirement(EvidenceLevel::SoftwareLab)],
            &[record],
            200,
        );
        assert_eq!(assessment.outcome, AssessmentOutcome::Inconclusive);
        assert!(assessment.findings[0]
            .reason
            .contains("different target tuple"));
    }

    #[test]
    fn evidence_below_requested_level_is_inconclusive() {
        let mut record = verified_record();
        record.evidence_level = Some(EvidenceLevel::SoftwareLab);
        let assessment = assess(
            &target(),
            &[requirement(EvidenceLevel::HardwareInLoop)],
            &[record],
            200,
        );
        assert_eq!(assessment.outcome, AssessmentOutcome::Inconclusive);
    }

    #[test]
    fn duplicate_records_for_exact_target_are_inconclusive() {
        let record = verified_record();
        let assessment = assess(
            &target(),
            &[requirement(EvidenceLevel::SoftwareLab)],
            &[record.clone(), record],
            200,
        );
        assert_eq!(assessment.outcome, AssessmentOutcome::Inconclusive);
    }

    #[test]
    fn malformed_evidence_digest_is_inconclusive() {
        let mut record = verified_record();
        record.evidence_digest = Some("not-a-digest".into());
        let assessment = assess(
            &target(),
            &[requirement(EvidenceLevel::SoftwareLab)],
            &[record],
            200,
        );
        assert_eq!(assessment.outcome, AssessmentOutcome::Inconclusive);
    }

    #[test]
    fn incomplete_target_identity_is_inconclusive() {
        let mut incomplete = target();
        incomplete.model.clear();
        let assessment = assess(
            &incomplete,
            &[requirement(EvidenceLevel::SoftwareLab)],
            &[verified_record()],
            200,
        );
        assert_eq!(assessment.outcome, AssessmentOutcome::Inconclusive);
    }

    #[test]
    fn empty_requirement_set_is_inconclusive() {
        let assessment = assess(&target(), &[], &[verified_record()], 200);
        assert_eq!(assessment.outcome, AssessmentOutcome::Inconclusive);
    }

    #[test]
    fn verified_record_requires_source_reference_and_expiry() {
        let mut record = verified_record();
        record.source_reference = None;
        let assessment = assess(
            &target(),
            &[requirement(EvidenceLevel::SoftwareLab)],
            &[record],
            200,
        );
        assert_eq!(assessment.outcome, AssessmentOutcome::Inconclusive);
    }

    #[test]
    fn duplicate_requirement_is_inconclusive() {
        let requirements = [
            requirement(EvidenceLevel::SoftwareLab),
            requirement(EvidenceLevel::SoftwareLab),
        ];
        let assessment = assess(&target(), &requirements, &[verified_record()], 200);
        assert_eq!(assessment.outcome, AssessmentOutcome::Inconclusive);
        assert!(assessment.findings[1].reason.contains("duplicated"));
    }
}
