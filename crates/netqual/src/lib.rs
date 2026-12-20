// SPDX-License-Identifier: AGPL-3.0-or-later
//! Fail-closed qualification gates for network-device benchmark observations.
//!
//! This crate evaluates measurements collected by an external harness. It does
//! not generate packets, configure devices, validate hardware calibration, or
//! certify hardware. The caller is responsible for authenticating evidence and
//! validating the provenance represented by the context fields.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Thresholds {
    pub min_goodput_bps: u64,
    pub max_frame_loss_ppm: u64,
    pub max_p99_latency_ns: u64,
    pub min_duration_seconds: u64,
    pub min_samples: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunContext {
    pub device_id: String,
    pub hardware_sku: String,
    pub firmware_digest: String,
    pub config_digest: String,
    pub topology_digest: String,
    pub traffic_tool_build: String,
    pub generator_saturated: bool,
    pub receiver_saturated: bool,
    pub clocks_synchronized: bool,
    pub telemetry_complete: bool,
    pub calibration_valid: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Observation {
    pub duration_seconds: u64,
    pub samples: u64,
    pub tx_frames: u64,
    pub rx_frames: u64,
    pub rx_goodput_bps: u64,
    pub p99_latency_ns: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Status {
    Pass,
    Fail,
    Inconclusive,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Evaluation {
    pub status: Status,
    /// Loss rounded upward to whole parts per million. None means the
    /// observation was not complete enough to evaluate.
    pub measured_loss_ppm: Option<u64>,
    pub reasons: Vec<String>,
}

fn is_sha256_hex(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn required_context_is_valid(context: &RunContext) -> bool {
    !context.device_id.trim().is_empty()
        && !context.hardware_sku.trim().is_empty()
        && !context.traffic_tool_build.trim().is_empty()
        && is_sha256_hex(&context.firmware_digest)
        && is_sha256_hex(&context.config_digest)
        && is_sha256_hex(&context.topology_digest)
}

/// Evaluate one observation against an explicit threshold set.
///
/// Evidence gaps take precedence over performance results. An incomplete or
/// internally inconsistent run is Inconclusive, never Pass.
pub fn evaluate(
    thresholds: &Thresholds,
    context: &RunContext,
    observation: &Observation,
) -> Evaluation {
    let mut evidence_gaps = Vec::new();

    if !required_context_is_valid(context) {
        evidence_gaps.push("missing or invalid run provenance".to_string());
    }
    if context.generator_saturated {
        evidence_gaps.push("traffic generator saturated".to_string());
    }
    if context.receiver_saturated {
        evidence_gaps.push("receiver saturated".to_string());
    }
    if !context.clocks_synchronized {
        evidence_gaps.push("clocks not synchronized".to_string());
    }
    if !context.telemetry_complete {
        evidence_gaps.push("required device telemetry incomplete".to_string());
    }
    if !context.calibration_valid {
        evidence_gaps.push("traffic or timestamp calibration invalid".to_string());
    }
    if observation.duration_seconds < thresholds.min_duration_seconds {
        evidence_gaps.push("minimum test duration not met".to_string());
    }
    if observation.samples < thresholds.min_samples {
        evidence_gaps.push("minimum sample count not met".to_string());
    }
    if observation.tx_frames == 0 {
        evidence_gaps.push("no transmitted frames recorded".to_string());
    }
    if observation.rx_frames > observation.tx_frames {
        evidence_gaps.push("receiver frame count exceeds transmitted frame count".to_string());
    }

    if !evidence_gaps.is_empty() {
        return Evaluation {
            status: Status::Inconclusive,
            measured_loss_ppm: None,
            reasons: evidence_gaps,
        };
    }

    let lost_frames = observation.tx_frames - observation.rx_frames;
    // Round upward so any non-zero loss remains visible below one whole ppm.
    // This prevents a zero-loss threshold from passing a run that dropped frames.
    let numerator = (lost_frames as u128) * 1_000_000_u128;
    let denominator = observation.tx_frames as u128;
    let loss_ppm = ((numerator + denominator - 1) / denominator) as u64;

    let mut failures = Vec::new();
    if observation.rx_goodput_bps < thresholds.min_goodput_bps {
        failures.push(format!(
            "goodput below threshold: {} < {} bps",
            observation.rx_goodput_bps, thresholds.min_goodput_bps
        ));
    }
    if loss_ppm > thresholds.max_frame_loss_ppm {
        failures.push(format!(
            "frame loss above threshold: {} > {} ppm",
            loss_ppm, thresholds.max_frame_loss_ppm
        ));
    }
    if observation.p99_latency_ns > thresholds.max_p99_latency_ns {
        failures.push(format!(
            "p99 latency above threshold: {} > {} ns",
            observation.p99_latency_ns, thresholds.max_p99_latency_ns
        ));
    }

    let status = if failures.is_empty() {
        Status::Pass
    } else {
        Status::Fail
    };
    Evaluation {
        status,
        measured_loss_ppm: Some(loss_ppm),
        reasons: failures,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn thresholds() -> Thresholds {
        Thresholds {
            min_goodput_bps: 9_000_000_000,
            max_frame_loss_ppm: 0,
            max_p99_latency_ns: 10_000,
            min_duration_seconds: 60,
            min_samples: 1_000,
        }
    }

    fn context() -> RunContext {
        RunContext {
            device_id: "dut-01".into(),
            hardware_sku: "reference-router-a".into(),
            firmware_digest: "a".repeat(64),
            config_digest: "b".repeat(64),
            topology_digest: "c".repeat(64),
            traffic_tool_build: "traffic-tool-build-001".into(),
            generator_saturated: false,
            receiver_saturated: false,
            clocks_synchronized: true,
            telemetry_complete: true,
            calibration_valid: true,
        }
    }

    fn observation() -> Observation {
        Observation {
            duration_seconds: 120,
            samples: 10_000,
            tx_frames: 10_000_000,
            rx_frames: 10_000_000,
            rx_goodput_bps: 9_500_000_000,
            p99_latency_ns: 5_000,
        }
    }

    #[test]
    fn complete_observation_passes() {
        let result = evaluate(&thresholds(), &context(), &observation());
        assert_eq!(result.status, Status::Pass);
        assert_eq!(result.measured_loss_ppm, Some(0));
        assert!(result.reasons.is_empty());
    }

    #[test]
    fn insufficient_goodput_fails() {
        let mut measured = observation();
        measured.rx_goodput_bps = 8_000_000_000;
        let result = evaluate(&thresholds(), &context(), &measured);
        assert_eq!(result.status, Status::Fail);
        assert!(result
            .reasons
            .iter()
            .any(|reason| reason.contains("goodput")));
    }

    #[test]
    fn any_loss_fails_a_zero_loss_threshold() {
        let mut measured = observation();
        measured.rx_frames -= 1;
        let result = evaluate(&thresholds(), &context(), &measured);
        assert_eq!(result.status, Status::Fail);
        assert_eq!(result.measured_loss_ppm, Some(1));
    }

    #[test]
    fn incomplete_telemetry_is_inconclusive() {
        let mut run = context();
        run.telemetry_complete = false;
        let result = evaluate(&thresholds(), &run, &observation());
        assert_eq!(result.status, Status::Inconclusive);
        assert_eq!(result.measured_loss_ppm, None);
    }

    #[test]
    fn missing_digest_is_inconclusive() {
        let mut run = context();
        run.config_digest = "unknown".into();
        let result = evaluate(&thresholds(), &run, &observation());
        assert_eq!(result.status, Status::Inconclusive);
    }

    #[test]
    fn saturated_generator_is_inconclusive() {
        let mut run = context();
        run.generator_saturated = true;
        let result = evaluate(&thresholds(), &run, &observation());
        assert_eq!(result.status, Status::Inconclusive);
    }

    #[test]
    fn inconsistent_frame_counters_are_inconclusive() {
        let mut measured = observation();
        measured.rx_frames = measured.tx_frames + 1;
        let result = evaluate(&thresholds(), &context(), &measured);
        assert_eq!(result.status, Status::Inconclusive);
    }

    #[test]
    fn insufficient_duration_is_inconclusive() {
        let mut measured = observation();
        measured.duration_seconds = 1;
        let result = evaluate(&thresholds(), &context(), &measured);
        assert_eq!(result.status, Status::Inconclusive);
    }
}
