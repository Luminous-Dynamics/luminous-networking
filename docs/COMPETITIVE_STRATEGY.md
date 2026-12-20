# Competitive Strategy and Benchmark Differentiation

## Reality of the incumbent baseline

High-end switching silicon already operates at extraordinary bandwidth. Broadcom announced Tomahawk 6 production-volume shipping at 102.4 Tb/s in March 2026. The near-term strategy is not to out-design that ASIC. It is to use established silicon and compete on the system around it.

## What not to duplicate

- Do not reimplement BGP, OSPF, IS-IS, EVPN, WireGuard or mature cryptographic primitives without a strong standards or security justification.
- Do not build a custom ASIC before the software architecture, capability matrix and demand are validated.
- Do not build a replacement for SONiC, FRR, OpenConfig or P4Runtime simply to own every layer.
- Do not treat a universal device API as proof of uniform behavior.

## Our measurable differentiation

1. Change correctness: unsafe mutations blocked and false acceptance rate on adversarial fixtures.
2. Recovery quality: time to detect, isolate, recover and independently verify a failure.
3. Autonomy: forwarding preserved during controller/WAN partitions; safe behavior on reconnect.
4. Capability truthfulness: requested intents mapped to tested target capabilities; unsupported functions surfaced before deployment.
5. Evidence quality: result reproducibility from manifests, raw artifacts and exact source revisions.
6. Lifecycle efficiency: operator time, maintenance effort, repairability and energy per successfully delivered bit.

## Benchmark tiers

### Tier A — software correctness
- State machine transition coverage.
- Seeded invalid contracts and stale observations.
- Property tests for scope bounds and terminal states.
- Deterministic lab route and fault-injection scenarios.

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
