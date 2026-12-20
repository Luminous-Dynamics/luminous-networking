# Luminous Networking

**Open, sovereign and verifiable networking infrastructure.**

Luminous Networking is a research and engineering programme for enterprise routing and switching, network operating systems, secure connectivity, resilient distributed infrastructure, and independently reproducible qualification.

**Current status:** early research and software prototype. This repository does not claim production readiness, hardware certification, standards conformance, or measured forwarding performance.

## The thesis

A network should be engineered as a verifiable cyber-physical system—not merely a collection of devices that accept configuration commands.

For every network change, preserve an auditable chain:

Intent → Authority → Compilation → Staged execution → Device acknowledgement → Observation → Independent verification → Evidence receipt.

A device acknowledging a command does not prove that the intended network exists or behaves correctly.

## Design principles

1. Forwarding survives controller loss. An already-authorized data plane must continue operating when a management controller or cloud connection is unavailable.
2. Automation cannot authorize itself. AI and optimization systems may recommend changes; a separate policy and authorization layer decides whether a change is permitted.
3. Unknown is not success. Missing telemetry, incomplete provenance, unsynchronized clocks, saturated traffic generators and skipped tests produce INCONCLUSIVE, never PASS.
4. Use established protocols and silicon first. Build on Linux, FRRouting, SONiC/SAI, OpenConfig, P4/P4Runtime, DPDK and AF_XDP where the selected hardware supports them.
5. Capability is explicit. A portable intent model must report hardware and NOS limitations rather than pretend all platforms implement identical behavior.
6. Simulation is not measurement. Simulation expands scenario coverage; hardware-in-the-loop testing establishes hardware performance.
7. Recoverability is a product feature. Staged rollout, canaries, bounded blast radius, rollback, secure updates and out-of-band recovery are first-class requirements.

## Initial programme scope

| Area | Initial direction |
|---|---|
| Edge routing | Linux-based reference router, FRRouting, nftables, WireGuard, multi-WAN |
| Enterprise switching | SONiC/SAI whitebox qualification and OpenConfig integration |
| Data-centre fabrics | Leaf/spine, EVPN/VXLAN, high-speed platform evaluation |
| Wireless | Start with certified Wi-Fi 7 platforms; evaluate future standards only when mature |
| Distributed resilience | Multi-site operation, controller partition tolerance, safe reconciliation |
| Assurance | Typed network intent, change contracts, telemetry, independent verification and benchmark evidence |
| Hardware | Reference designs and compatibility matrices before custom boards or silicon |

Product classes should share security, management, configuration and evidence models. They should not be forced onto one universal hardware design.

## Repository map

- crates/netqual — dependency-free Rust qualification gate for benchmark observations.
- crates/network-contract — typed contract model and fail-closed validation of authority evidence, scope, preconditions and capabilities.
- crates/network-capability — exact-target, evidence-backed capability assessment; vendor claims do not qualify as verified support. The NCC validator consumes one assessment per scoped device and blocks missing, stale or unsupported requirements.
- crates/network-plan — pure deterministic intent-to-FRR configuration compiler; requires five explicit NCC security capabilities and exact-target evidence, binds every peer's origin /32 and ASN, limits inbound route volume, and never deploys changes.
- crates/network-plan/src/bin/scale-bench.rs — dependency-free compiler scaling and deterministic-output benchmark harness.
- schemas/network-change-contract-v0.1.schema.json — initial JSON Schema proposal.
- schemas/benchmark-run-manifest-v0.1.schema.json — initial benchmark-only manifest draft, retained for compatibility.
- schemas/network-test-run-manifest-v0.2.schema.json — canonical evidence envelope for functional, fault-injection, security, conformance and performance tests.
- lab/three-router-frr/ — Containerlab FRR eBGP triangle and fault-injection scripts (software lab only).
- docs/PROGRAM_CHARTER.md — goals, scope, differentiation and work packages.
- docs/ARCHITECTURE.md — system layers, integration boundaries and invariants.
- docs/NETWORK_CHANGE_CONTRACT.md — proposed contract for authorized, staged mutations.
- docs/BENCHMARK_PLAN.md — measurement methodology and proposed, not achieved, targets.
- docs/BENCHMARK_METHODOLOGY.md — layer-specific RFC methods and fair competitive comparison protocol.
- docs/THREAT_AND_TRUST_MODEL.md — trust boundaries, security requirements and failure behavior.
- docs/COMPATIBILITY_MATRIX.md — target-specific capability inventory; all entries currently unqualified.
- docs/LAB_RUNBOOK.md — lab setup, evidence and fault-injection discipline.
- docs/COMPETITIVE_STRATEGY.md — measured differentiation and industry comparison framework.
- docs/ROUTE_ORIGIN_AND_LEAK_ASSURANCE.md — per-peer origin authorization, BGP Roles/OTC and RPKI qualification boundaries.
- docs/ECOSYSTEM_INTEGRATION.md — NetBox, Batfish, SONiC, FRR, OpenConfig and traffic-generation integration boundaries.
- docs/RESEARCH_NOTES.md — standards, open projects and source register.
- docs/LICENSING.md — software, hardware and third-party licensing boundaries.
- docs/REPOSITORY_SETTINGS.md — intended GitHub description, topics, feature toggles and main-branch ruleset.
- .github/workflows/ci.yml and .github/dependabot.yml — exact-revision Rust gates and dependency-update configuration.
- benchmarks/profiles.toml — provisional campaign profiles, not product specifications.

## Quick start

Requirements: Rust toolchain with Cargo.

    cargo fmt --all -- --check
    cargo test --workspace --locked --offline
    cargo clippy --workspace --all-targets --locked --offline -- -D warnings

The GitHub Actions workflow runs the same formatting, test and lint gates against the exact revision selected for the run. Queued, skipped or cancelled runs are not passes.

The crates evaluate and validate supplied evidence. They do not generate packets, configure devices, verify external signatures, certify hardware or prove that a test topology is correct.

## Near-term milestones

- M0 — Foundation: requirements, threat model, Network Change Contract, Rust validation crates and reproducible development shell.
- M1 — Lab: three-node routed topology, fault injection, telemetry collection and repeatable test manifests.
- M2 — Edge reference router: FRR, nftables, WireGuard, multi-WAN failover and local management.
- M3 — Switching integration: SONiC/SAI capability inventory, OpenConfig adapter and whitebox qualification.
- M4 — Distributed autonomy: controller partition tests, local policy enforcement and safe reconciliation.

## What is not claimed

- No custom ASIC, PHY, optical transceiver or radio has been designed.
- No line-rate forwarding or latency result has been measured.
- No multi-vendor interoperability or standards certification has been completed.
- No production security audit or availability SLA exists.
- Proposed performance targets are hypotheses until documented test campaigns establish baselines.

## Licensing

The repository is licensed under AGPL-3.0-or-later unless a file or directory contains an explicit alternative license notice. See LICENSE and docs/LICENSING.md. Third-party components retain their own licenses; no upstream project is relicensed by this repository.


## First software lab

Requires Containerlab 0.80+ and Docker. See the [FRR triangle lab](lab/three-router-frr/README.md). From the repository root, run lab-up.sh, then lab-smoke.py, then lab-fault-link.sh r1 eth1, and finally lab-down.sh. It is a software-lab control-plane and route-reachability test, not a physical forwarding benchmark.


## Compiler scale benchmark

Run the baseline campaign:

    cargo run --release -p network-plan --bin scale-bench -- --counts 3,10,100,1000 --repetitions 30

Add `--include-stress` for optional 5,000 and 10,000 router synthetic cases. The harness times pure software compilation and canonical serialization only; it is not a forwarding benchmark or product-support claim. See docs/BENCHMARK_PLAN.md for controls and interpretation.


For larger release-mode campaigns, use the manually dispatched [Compiler Benchmark Campaign](.github/workflows/benchmark.yml) workflow; it tests the exact selected source revision and optionally adds 5k/10k synthetic stress cases.
