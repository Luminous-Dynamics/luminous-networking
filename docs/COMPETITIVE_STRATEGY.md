# Competitive Strategy and Benchmark Differentiation

## Current state of the art: do not claim existing capabilities as novel

The industry already has strong offerings across several parts of this problem:

| System | Demonstrated scope | Our design response |
|---|---|---|
| Juniper Apstra | Multi-vendor intent-based data-centre networking, closed-loop assurance, continuous intent validation and rollback | Integrate comparable assurance concepts, then test whether our open contract/evidence envelope improves portability and independent reproducibility |
| Cisco Crosswork NSO | Multi-vendor service orchestration, modeled configuration lifecycle, policy validation and transactional rollback | Reuse mature service/device model ideas; focus on portable authorization, proof/evidence receipts and autonomous local operation |
| Batfish | Offline analysis of network configs, reachability, security and compliance; supports FRR and SONiC configurations | Use Batfish as a pre-deployment analysis adapter rather than reimplementing its configuration parser and network model |
| NetBox | Open-source inventory, IPAM/DCIM and source-of-truth APIs | Treat NetBox as a governed inventory/IPAM input, not as the deployment controller or runtime monitor |
| SONiC / FRR | Open network OS and mature routing protocol implementations | Build above/around them and test exact ASIC/NOS/driver feature coverage |
| OpenConfig / P4Runtime | Standardized device management and programmable data-plane control interfaces | Implement versioned adapters with target-specific conformance reports |

These systems show that intent, rollback, model validation and configuration analysis are not new by themselves. Luminous must earn differentiation through the integration quality and measured outcomes of the complete lifecycle.

## Our falsifiable differentiation hypothesis

We propose an open **Network Change Contract + Evidence Envelope** that binds together:

1. Operator intent and service-level invariants.
2. Independent identity and scoped authority.
3. Capability-aware compilation against a specific device/NOS/ASIC tuple.
4. Offline analysis of the proposed configurations (Batfish where supported).
5. Bounded staged rollout and a pre-authorized rollback path.
6. Independent post-change observations from configuration, routing state, FIB/kernel routes and active probes.
7. Raw benchmark/evidence digests, calibration status and exact source/build/firmware identity.
8. Safe continuation of existing forwarding and local policy during controller partitions.

This is an integration and assurance hypothesis, not a claim that every element is unprecedented. The benchmark must show that the assembled workflow reduces unsafe changes, false confidence, recovery time and operator effort compared with established workflows.

## What not to duplicate

- Do not reimplement BGP, OSPF, IS-IS, EVPN, WireGuard or mature cryptographic primitives without a strong standards or security justification.
- Do not recreate Batfish's network configuration parser and reachability engine as a first project.
- Do not recreate NetBox's inventory/IPAM model.
- Do not build a custom ASIC before the software architecture, capability matrix and demand are validated.
- Do not treat a universal device API as proof of uniform behavior.

## Integration strategy

- **NetBox:** optional inventory and intended-topology source; snapshot its records and revision into the contract evidence. Discover actual state separately.
- **Batfish:** run pre-change config and reachability/security questions for supported platforms. Treat unsupported syntax or missing model inputs as INCONCLUSIVE, never as safe.
- **FRR / SONiC:** device and protocol execution targets.
- **OpenConfig gNMI/gNOI/gRIBI:** configuration, telemetry and routing integration when the selected device supports the model paths.
- **Containerlab:** reproducible software topologies and fault injection.
- **TRex or another calibrated generator:** packet/flow load and traffic observation.
- **NCC + netqual:** authorize lifecycle progression and classify evidence. They do not replace the above tools.

## Measurable differentiation

1. **Change correctness:** unsafe mutations blocked and false acceptance rate on adversarial fixtures.
2. **Recovery quality:** time to detect, isolate, recover and independently verify a failure.
3. **Autonomy:** forwarding preserved during controller/WAN partitions; safe behavior on reconnect.
4. **Capability truthfulness:** requested intents mapped to explicitly tested target capabilities; unsupported functions surfaced before deployment.
5. **Evidence quality:** result reproducibility from manifests, raw artifacts and exact source revisions.
6. **Lifecycle efficiency:** operator time, maintenance effort, repairability and energy per successfully delivered bit.

## Benchmark tiers

### Tier A — software correctness
- State machine transition coverage.
- Seeded invalid contracts and stale observations.
- Property tests for scope bounds and terminal states.
- Deterministic lab route and fault-injection scenarios.
- Batfish pre-change reachability/security result comparison where configuration support exists.

### Tier B — software-lab performance
- Container/namespace BGP convergence and route stability.
- CPU and memory use per route/session.
- Control-plane restart and controller partition behavior.
- Harness repeatability and evidence completeness.

### Tier C — hardware-in-loop
- RFC 2544 / RFC 2889 baselines where appropriate.
- RFC 6349 TCP throughput framework for end-to-end TCP tests.
- Throughput, packet loss, latency percentiles, microbursts, queue drops, route scale and recovery.
- Separate plain forwarding from ACL, NAT, IPsec and deep inspection.
- Power and thermals at idle, typical load and saturation.

## Competitive scorecard

| Dimension | Required comparison |
|---|---|
| Switching | Same ASIC, port speed, breakouts, NOS and feature configuration |
| Routing | Same CPU, route scale, protocols, timers and topology |
| Security | Same enabled controls and traffic mix |
| Resilience | Same failure model, fault timing and recovery criteria |
| Energy | Same useful throughput, ports, optics and test conditions |
| Operations | Same task definition, operator skill and starting state |
| Lifecycle | Support duration, update model, repair process and total service cost |

## Proposed stretch targets

These are research hypotheses, not product claims:
- 0 critical false accepts across 10,000 adversarial change-contract tests.
- 100% detection of supported seeded critical configuration drifts.
- No unintended forwarding interruption during a 24-hour management-plane partition in the defined software-lab topology.
- Rollback success in every eligible deterministic fault-injection case.
- Every PASS has a complete manifest, calibration record, raw artifact digest and exact source revision.
- At least 20% lower energy per delivered useful bit than a same-class baseline before claiming an energy advantage.

Zero false accepts in 10,000 independent representative cases would give an approximate 95% upper confidence bound of 0.03% under the rule-of-three approximation; it does not prove zero risk or complete adversarial coverage.

## Method references

- RFC 2544: controlled benchmarking of network interconnect devices.
- RFC 2889: LAN switching device benchmarking.
- RFC 6349: TCP throughput testing framework.
- Containerlab: reproducible container-based topology deployments.
- FRRouting: routing protocol implementation for the first software lab.
- P4Runtime: control-plane API for P4-defined data planes; target-specific, not a generic switch API.

A benchmark claim must disclose test class, sample size, confidence interval, exclusions, target hardware and software versions. A vendor data-sheet number and an independent lab result are not interchangeable.


## Batfish compatibility boundary

Batfish's current documented device-format list includes Cumulus Linux and SONiC but does not list standalone FRRouting as a vendor format. Although Cumulus and SONiC snapshots can contain FRR routing configuration, this does not establish direct support for the repository's standalone FRR container configs. Our adapter rejects an unsupported format and treats parser warnings/model issues as INCONCLUSIVE; it never infers safety from a partial parse.
