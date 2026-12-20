# Luminous Networking

**Open, sovereign and verifiable networking infrastructure.**

Luminous Networking is a research and engineering programme for enterprise routing and switching, network operating systems, secure connectivity, resilient distributed infrastructure, and independently reproducible qualification.

**Current status:** early research and software prototype. This repository does not claim production readiness, hardware certification, standards conformance, or measured forwarding performance.

## The thesis

A network should be engineered as a verifiable cyber-physical system—not merely a collection of devices that accept configuration commands.

For each network change, preserve an auditable chain:

`Intent → Authority → Compilation → Staged execution → Device acknowledgement → Observation → Independent verification → Evidence receipt`

A device acknowledging a command does not prove that the intended network exists or behaves correctly.

## Design principles

1. **Forwarding survives controller loss.** An already-authorized data plane must continue operating when a management controller or cloud connection is unavailable.
2. **Automation cannot authorize itself.** AI and optimization systems may recommend changes; a separate policy and authorization layer decides whether a change is permitted.
3. **Unknown is not success.** Missing telemetry, incomplete provenance, unsynchronized clocks, saturated traffic generators and skipped tests produce `INCONCLUSIVE`, never `PASS`.
4. **Use established protocols and silicon first.** Build on Linux, FRRouting, SONiC/SAI, OpenConfig, P4/P4Runtime, DPDK and AF_XDP where the selected hardware supports them. Do not begin by designing a custom switching ASIC or replacing mature protocols.
5. **Capability is explicit.** A portable intent model must report hardware and NOS limitations rather than pretending all platforms implement identical behavior.
6. **Simulation is not measurement.** Simulation expands scenario coverage; hardware-in-the-loop testing establishes hardware performance.
7. **Recoverability is a product feature.** Staged rollout, canaries, bounded blast radius, rollback, secure updates and out-of-band recovery are first-class requirements.

## Initial programme scope

| Area | Initial direction |
|---|---|
| Edge routing | Linux-based reference router, FRRouting, nftables, WireGuard, multi-WAN |
| Enterprise switching | SONiC/SAI whitebox qualification and OpenConfig integration |
| Data-centre fabrics | Leaf/spine, EVPN/VXLAN, 100/200/400/800 GbE platform evaluation |
| Wireless | Start with certified Wi-Fi 7 platforms; evaluate future standards only when mature |
| Distributed resilience | Multi-site operation, controller partition tolerance, safe reconciliation |
| Assurance | Typed network intent, change contracts, telemetry, independent verification and benchmark evidence |
| Hardware | Reference designs and compatibility matrices before custom boards or silicon |

Product classes should share security, management, configuration and evidence models. They should not be forced onto one universal hardware design.

## Repository map

- `crates/netqual/` — dependency-free Rust qualification gate for measured benchmark observations.
- `docs/PROGRAM_CHARTER.md` — mission, scope, differentiation and work packages.
- `docs/ARCHITECTURE.md` — system layers, integration boundaries and invariants.
- `docs/NETWORK_CHANGE_CONTRACT.md` — proposed contract for authorized, staged network mutations.
- `docs/BENCHMARK_PLAN.md` — measurement methodology and proposed—not achieved—targets.
- `docs/THREAT_AND_TRUST_MODEL.md` — trust boundaries, failure modes and security requirements.
- `docs/RESEARCH_NOTES.md` — standards, open projects and source register.
- `benchmarks/profiles.toml` — provisional campaign profiles; not product specifications.

## Quick start

Requirements: Rust toolchain with Cargo.

```sh
cargo test --workspace --offline
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
```

The `netqual` crate evaluates observations collected by an external traffic and telemetry harness. It does not configure devices, generate packets, certify hardware or prove that a test topology is correct.

## Near-term milestones

- **M0 — Foundation:** requirements, threat model, Network Change Contract, Rust evidence gate and reproducible development shell.
- **M1 — Lab:** three-node routed topology, fault injection, telemetry collection and repeatable test manifests.
- **M2 — Edge reference router:** FRR, nftables, WireGuard, multi-WAN failover and local management.
- **M3 — Switching integration:** SONiC/SAI capability inventory, OpenConfig adapter and whitebox qualification.
- **M4 — Distributed autonomy:** controller partition tests, local policy enforcement and safe reconciliation.

## What is not claimed

- No custom ASIC, PHY, optical transceiver or radio has been designed.
- No line-rate forwarding or latency result has been measured.
- No multi-vendor interoperability or standards certification has been completed.
- No production security audit or availability SLA exists.
- Proposed performance targets are hypotheses until a documented test campaign establishes a baseline.

## Licensing

The repository is licensed under **AGPL-3.0-or-later** unless a file or directory contains an explicit alternative license notice. See [LICENSE](LICENSE) and [docs/LICENSING.md](docs/LICENSING.md). Third-party components retain their own licenses; no upstream project is relicensed by this repository.
