// SPDX-License-Identifier: AGPL-3.0-or-later
//! Dependency-free scale benchmark for the pure network-plan compiler.
//!
//! Examples:
//!   cargo run --release -p network-plan --bin scale-bench --
//!   cargo run --release -p network-plan --bin scale-bench -- --include-stress
//!
//! This benchmarks synthetic intent compilation on this host. It does not
//! measure BGP, packet forwarding, Containerlab, an ASIC, or a physical DUT.

use std::error::Error;
use std::io;
use std::net::Ipv4Addr;
use std::time::Instant;

use network_capability::{
    assess, CapabilityRecord, CapabilityRequirement, CapabilityStatus, EvidenceLevel,
    TargetIdentity,
};
use network_contract::{
    Authority, AuthorityEvidence, AuthorityStatus, Canary, Intent, Issuer, NetworkChangeContract,
    Preconditions, RiskBound, Scope, ValidationContext, Verification,
};
use network_plan::{
    compile, BgpRole, LinkEndpoint, LinkIntent, LoopbackPool, NetworkIntent,
    RouteOriginAuthorization, RouterIntent,
};

#[derive(Debug)]
struct Options {
    counts: Vec<usize>,
    repetitions: usize,
}

fn parse_options() -> Result<Options, String> {
    let mut counts = vec![3, 10, 100, 1_000];
    let mut repetitions = 30usize;
    let mut include_stress = false;
    let mut args = std::env::args().skip(1);

    while let Some(argument) = args.next() {
        match argument.as_str() {
            "--counts" => {
                let raw = args
                    .next()
                    .ok_or("--counts requires comma-separated values")?;
                counts = raw
                    .split(',')
                    .map(|value| {
                        value
                            .parse::<usize>()
                            .map_err(|_| format!("invalid router count: {value}"))
                    })
                    .collect::<Result<Vec<_>, _>>()?;
            }
            "--repetitions" => {
                repetitions = args
                    .next()
                    .ok_or("--repetitions requires an integer")?
                    .parse()
                    .map_err(|_| "invalid repetition count".to_string())?;
            }
            "--include-stress" => include_stress = true,
            "--help" | "-h" => {
                println!(
                    "usage: scale-bench [--counts 3,10,100,1000] [--repetitions 30] [--include-stress]"
                );
                std::process::exit(0);
            }
            unknown => return Err(format!("unknown argument: {unknown}")),
        }
    }

    if counts.is_empty() || counts.iter().any(|count| !(3..=10_000).contains(count)) {
        return Err("router counts must be between 3 and 10000".into());
    }
    if repetitions == 0 || repetitions > 10_000 {
        return Err("repetitions must be between 1 and 10000".into());
    }
    if include_stress {
        counts.extend([5_000, 10_000]);
    }
    counts.sort_unstable();
    counts.dedup();

    Ok(Options {
        counts,
        repetitions,
    })
}

fn target(device_id: &str) -> TargetIdentity {
    TargetIdentity {
        platform_id: device_id.into(),
        vendor: "LuminousBenchmark".into(),
        model: "Synthetic-FRR-Target".into(),
        board_revision: "software-only".into(),
        forwarding_silicon: "not-applicable".into(),
        firmware_version: None,
        nos_name: "FRR".into(),
        nos_version: "10.7.1".into(),
        kernel_version: Some("not-executed".into()),
        driver_version: "not-executed".into(),
        sdk_version: None,
        sai_version: None,
    }
}

fn build_case(
    count: usize,
) -> (
    NetworkIntent,
    NetworkChangeContract,
    Vec<network_capability::CapabilityAssessment>,
    AuthorityEvidence,
    String,
    String,
) {
    let site_id = "site-benchmark".to_string();
    let service_id = "routed-fabric".to_string();
    let requirements = [
        "bgp",
        "bgp-rfc8212-explicit-policy",
        "bgp-rfc9234-role-otc",
        "bgp-peer-specific-prefix-policy",
        "bgp-ingress-max-prefix-force",
    ]
    .into_iter()
    .map(|capability_id| CapabilityRequirement {
        capability_id: capability_id.into(),
        minimum_evidence_level: EvidenceLevel::SoftwareLab,
    })
    .collect::<Vec<_>>();

    let mut routers = Vec::with_capacity(count);
    let mut device_ids = Vec::with_capacity(count);
    let mut assessments = Vec::with_capacity(count);
    for index in 0..count {
        let device_id = format!("router-{index:05}");
        let asn = 4_200_000_000u32 + index as u32;
        let router_id = Ipv4Addr::from(0xC612_0001u32 + index as u32);
        let loopback = Ipv4Addr::from(0xC000_0001u32 + index as u32);
        let device_target = target(&device_id);

        routers.push(RouterIntent {
            device_id: device_id.clone(),
            site_id: site_id.clone(),
            hostname: format!("r{index}"),
            autonomous_system: asn,
            router_id,
            loopback,
        });
        device_ids.push(device_id.clone());

        let records = requirements
            .iter()
            .map(|requirement| CapabilityRecord {
                target: device_target.clone(),
                capability_id: requirement.capability_id.clone(),
                status: CapabilityStatus::Verified,
                evidence_level: Some(EvidenceLevel::SoftwareLab),
                evidence_digest: Some("a".repeat(64)),
                source_reference: Some(format!("synthetic-benchmark-{index}")),
                observed_at_unix: Some(100),
                expires_at_unix: Some(10_000),
            })
            .collect::<Vec<_>>();
        assessments.push(assess(&device_target, &requirements, &records, 200));
    }

    // A ring gives every router two interfaces, unique /30 links, and a
    // deterministic connected graph with a preinstalled alternate path.
    let mut links = Vec::with_capacity(count);
    for index in 0..count {
        let next = (index + 1) % count;
        let network = 0x0A00_0000u32 + (index as u32 * 4);
        let local = Ipv4Addr::from(network + 1);
        let remote = Ipv4Addr::from(network + 2);
        links.push(LinkIntent {
            a: LinkEndpoint {
                device_id: device_ids[index].clone(),
                interface: "eth1".into(),
                address: local,
                prefix_len: 30,
            },
            b: LinkEndpoint {
                device_id: device_ids[next].clone(),
                interface: "eth2".into(),
                address: remote,
                prefix_len: 30,
            },
            a_role: BgpRole::Peer,
            b_role: BgpRole::Peer,
        });
    }

    let payload_digest = "c".repeat(64);
    let capability_assessment_digest = "e".repeat(64);
    let observed_state_digest = "d".repeat(64);
    let intent = NetworkIntent {
        intent_id: format!("synthetic-ring-{count}"),
        intent_type: "routed-fabric".into(),
        payload_digest: payload_digest.clone(),
        site_ids: vec![site_id.clone()],
        service_ids: vec![service_id.clone()],
        loopback_pools: vec![
            LoopbackPool {
                network: Ipv4Addr::new(192, 0, 0, 0),
                prefix_len: 16,
            },
            LoopbackPool {
                network: Ipv4Addr::new(198, 19, 0, 0),
                prefix_len: 16,
            },
        ],
        route_origins: routers
            .iter()
            .map(|router| RouteOriginAuthorization {
                device_id: router.device_id.clone(),
                prefix: router.loopback,
                prefix_len: 32,
                origin_asn: router.autonomous_system,
            })
            .collect(),
        routers,
        links,
    };
    let contract = NetworkChangeContract {
        contract_id: format!("synthetic-ncc-{count}"),
        schema_version: "0.1".into(),
        created_at_unix: 100,
        issuer: Issuer {
            principal_id: "benchmark-harness".into(),
            key_id: "non-production-fixture".into(),
        },
        authority: Authority {
            grant_id: "benchmark-grant".into(),
            scope_digest: "b".repeat(64),
            expires_at_unix: 10_000,
        },
        scope: Scope {
            sites: vec![site_id],
            devices: device_ids,
            services: vec![service_id],
        },
        intent: Intent {
            intent_type: "routed-fabric".into(),
            payload_digest,
        },
        preconditions: Preconditions {
            observed_state_digest: observed_state_digest.clone(),
            required_capabilities: vec![
                "bgp".into(),
                "bgp-rfc8212-explicit-policy".into(),
                "bgp-rfc9234-role-otc".into(),
                "bgp-peer-specific-prefix-policy".into(),
                "bgp-ingress-max-prefix-force".into(),
            ],
            capability_assessment_digest: capability_assessment_digest.clone(),
        },
        risk_bound: RiskBound {
            max_devices: count,
            max_sites: 1,
            max_affected_services: 1,
        },
        canary: Canary {
            device_ids: vec!["router-00000".into()],
            promotion_policy_digest: "f".repeat(64),
        },
        rollback: network_contract::Rollback {
            known_good_state_digest: "1".repeat(64),
            trigger_policy_digest: "2".repeat(64),
        },
        verification: Verification {
            required_invariants: vec!["no-route-leak".into()],
            observer_policy_digest: "3".repeat(64),
        },
    };
    let authority = AuthorityEvidence {
        status: AuthorityStatus::Verified,
        grant_id: "benchmark-grant".into(),
        scope_digest: "b".repeat(64),
        valid_until_unix: 10_000,
    };

    (
        intent,
        contract,
        assessments,
        authority,
        observed_state_digest,
        capability_assessment_digest,
    )
}

fn percentile(sorted: &[u128], numerator: usize, denominator: usize) -> u128 {
    let rank = (sorted.len() * numerator).div_ceil(denominator).max(1);
    sorted[rank - 1]
}

fn process_peak_rss_bytes() -> Option<u64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    let line = status.lines().find(|line| line.starts_with("VmHWM:"))?;
    let kib = line.split_whitespace().nth(1)?.parse::<u64>().ok()?;
    kib.checked_mul(1024)
}

fn run_count(count: usize, repetitions: usize) -> Result<String, Box<dyn Error>> {
    let (intent, contract, assessments, authority, observed_digest, capability_digest) =
        build_case(count);
    let context = ValidationContext {
        now_unix: 200,
        authority: &authority,
        observed_state_digest: Some(&observed_digest),
        capability_assessments: Some(&assessments),
        capability_assessment_digest: Some(&capability_digest),
    };

    let mut samples = Vec::with_capacity(repetitions);
    let mut canonical_plan: Option<Vec<u8>> = None;
    for repetition in 0..repetitions {
        // Apply semantically equivalent order transformations outside the
        // timed region. The canonical plan must remain byte-for-byte stable.
        let mut variant = intent.clone();
        match repetition % 4 {
            0 => {}
            1 => variant.routers.reverse(),
            2 => variant.links.reverse(),
            _ => {
                variant.routers.reverse();
                variant.links.reverse();
                for link in &mut variant.links {
                    std::mem::swap(&mut link.a, &mut link.b);
                }
                variant.loopback_pools.reverse();
            }
        }

        let started = Instant::now();
        let plan = compile(&variant, &contract, &context)?;
        let elapsed = started.elapsed().as_nanos();
        let bytes = plan.canonical_bytes();
        if let Some(previous) = &canonical_plan {
            if previous != &bytes {
                return Err(io::Error::other(format!(
                    "canonical plan changed under equivalent input ordering at {count} routers, repetition {repetition}"
                ))
                .into());
            }
        } else {
            canonical_plan = Some(bytes);
        }
        samples.push(elapsed);
    }

    samples.sort_unstable();
    let p50 = percentile(&samples, 50, 100);
    let p95 = percentile(&samples, 95, 100);
    let p99 = percentile(&samples, 99, 100);
    let canonical_bytes = canonical_plan.as_ref().map_or(0, Vec::len);
    let devices_per_second = if p50 == 0 {
        0.0
    } else {
        count as f64 * 1_000_000_000.0 / p50 as f64
    };
    let sample_json = samples
        .iter()
        .map(u128::to_string)
        .collect::<Vec<_>>()
        .join(",");

    Ok(format!(
        concat!(
            "{{\"router_count\":{},\"link_count\":{},\"loopback_pool_count\":2,",
            "\"repetitions\":{},\"metamorphic_mutation_variants\":4,",
            "\"compile_latency_ns\":{{\"p50\":{},\"p95\":{},",
            "\"p99\":{},\"samples\":[{}]}},\"canonical_plan_bytes\":{},",
            "\"devices_compiled_per_second\":{:.3}}}"
        ),
        count, count, repetitions, p50, p95, p99, sample_json, canonical_bytes, devices_per_second
    ))
}

fn main() {
    let result = (|| -> Result<(), Box<dyn Error>> {
        let options = parse_options()
            .map_err(|message| io::Error::new(io::ErrorKind::InvalidInput, message))?;
        let results = options
            .counts
            .iter()
            .map(|count| run_count(*count, options.repetitions))
            .collect::<Result<Vec<_>, _>>()?;
        println!(
            concat!(
                "{{\"schema_version\":\"0.1\",\"benchmark\":\"intent_compile_scaling\",",
                "\"run_class\":\"software_lab\",\"host_os\":\"{}\",",
                "\"compiler\":\"network-plan\",\"timed_phase\":\"end_to_end_compile_and_canonicalization\",",
                "\"process_peak_rss_bytes\":{},\"results\":[{}]}}"
            ),
            std::env::consts::OS,
            process_peak_rss_bytes().map_or("null".into(), |value| value.to_string()),
            results.join(",")
        );
        Ok(())
    })();

    if let Err(error) = result {
        eprintln!("scale-bench failed: {error}");
        std::process::exit(1);
    }
}
