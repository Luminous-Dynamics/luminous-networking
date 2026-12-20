# Programme Charter

**Revision:** 0.2  
**Date:** 2026-12-20  
**Status:** research and prototype programme

## Mission

Develop open, modular networking systems—from enterprise edge routers and campus switches to data-centre fabrics and resilient federated networks—whose operation is observable, testable, recoverable and independent of any single vendor cloud.

The programme covers the network lifecycle: procurement, deployment, configuration, forwarding, security, fault diagnosis, upgrades, rollback, repair and retirement.

## Core paradigm

Treat the network as a **verifiable cyber-physical system**, not as a collection of devices receiving imperative commands.

For each mutation, preserve this chain:

Intent → Authority → Compilation → Staged configuration → Device acknowledgement → Observed state → Independent verification → Evidence receipt.

A successful API response is not proof of physical or operational correctness.

## Foundational invariants

- No self-authorization: optimization and AI may recommend changes, but cannot grant themselves authority.
- Forwarding independence: an authorized data plane continues forwarding if a controller or WAN connection disappears.
- Capability transparency: adapters declare exactly what the device and NOS can enforce.
- Unknown is not pass: missing telemetry, skipped tests or invalid provenance are inconclusive.
- Bounded mutation: use canaries, blast-radius limits, health checks and rollback.
- Evidence is not consensus: signatures establish attribution and authorization, not physical correctness.
- No learning system in the packet fast path: deterministic enforcement remains authoritative.
- Reproducibility: benchmark results bind to hardware, firmware, configuration, topology, toolchain and calibration.

## Product families

| Family | Scope | Starting architecture |
|---|---|---|
| Edge router | Branch, SME, industrial, remote site | x86/Arm, Linux, FRR, nftables, WireGuard |
| Campus switch | Access, PoE, segmentation, AP aggregation | Merchant silicon, supported NOS/SAI, OpenConfig |
| Data-centre fabric | Leaf/spine, storage and compute clusters | OCP-inspired whitebox, SONiC/SAI, EVPN/VXLAN |
| Wireless | Enterprise Wi-Fi | Certified Wi-Fi 7 platform first; later standard maturity gates |
| Field node | Utilities, emergency and remote communities | Rugged low-power system, diverse WAN, local services |
| Optical | Site and data-centre interconnect | Standards-based optical modules and measurable link budgets |

Share management, policy, identity, evidence and lifecycle tooling. Do not force unlike equipment into a single board design.

## Where to compete

Do not initially compete on custom switch ASICs, PHYs, SerDes, radio silicon or a proprietary replacement for mature protocols. These require disproportionate capital and validation.

Compete on:
1. Operational correctness and safe change.
2. Honest cross-platform capability abstraction.
3. Controller-independent local operation.
4. Security, provenance and recoverability.
5. Reproducible qualification and public negative controls.
6. Lifecycle economics, repairability and energy per delivered bit.

## Work packages

### WP0 — evidence and compatibility foundation
- Network Change Contract and typed intent vocabulary.
- Fail-closed qualification library.
- Hardware/NOS/ASIC/driver compatibility matrix.
- Reproducible lab manifest and test harness.
- Exact DUT image, firmware, configuration, topology, traffic tool, NIC firmware, clock and calibration receipts.

### WP1 — software reference platform
- Evaluate SONiC for supported data-centre switching hardware.
- Use FRRouting for routing protocols.
- Evaluate OpenConfig gNMI/gNOI/gRIBI by actual device support.
- Develop Rust intent, authorization, safety and evidence components.
- Keep local forwarding and critical enforcement independent of the fleet controller.

### WP2 — reproducible laboratory
- Start with a three-node routed fabric and two-site WAN topology.
- Use container-based topology tests and software fault injection first.
- Add physical NIC/switch testing only after the measurement system is validated.
- Keep simulation and hardware-in-the-loop results in separate result classes.

### WP3 — edge router prototype
- Select an x86/Arm reference platform with documented NIC and driver support.
- Compare Linux kernel forwarding, nftables, XDP/AF_XDP and DPDK on the same hardware.
- Add FRR, WireGuard, multi-WAN health checking and controlled failover.
- Verify controller partition behavior.

### WP4 — switching integration
- Identify SONiC/SAI-capable whitebox candidates.
- Build a capability matrix per ASIC, NOS release, firmware and platform.
- Verify gNMI telemetry and configuration coverage.
- Benchmark forwarding, queueing, loss, tail latency, power and thermals.

### WP5 — autonomous and federated networking
- Local site policies and identity caches.
- Safe disconnected operation.
- Bounded synchronization and conflict handling.
- Reconciliation only through authorized, observable and independently verified changes.

## Stage gates

No product-performance claim before reproducible hardware-in-the-loop results. No production-security claim before threat-model review, adversarial testing and independent assessment. No adapter claim before target-specific conformance tests.
