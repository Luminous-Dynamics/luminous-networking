# Benchmark and Qualification Plan

**Status:** proposed methodology and target hypotheses. No target below is an achieved result or a standards requirement.

## Comparison discipline

Compare against the same hardware, port configuration, firmware, NOS release and feature set whenever possible. Separate vendor claims, standards-derived procedures, software simulation and physical measurements.

Every report should include:
- Device, board, ASIC/NIC and lab identifier.
- Firmware, bootloader, NOS, kernel, driver and configuration digests.
- Topology, cabling, optics and link settings.
- Traffic generator build, NIC firmware, host CPU and NUMA placement.
- Clock synchronization and timestamp calibration status.
- Ambient/device temperature, power and fan state.
- Offered load, packet sizes, flow distribution and duration.
- Raw counters, samples, exclusions and analysis version.

## Qualification suites

### Forwarding
- Frame sizes: 64, 128, 256, 512, 1024, 1518 and jumbo where supported.
- Single/multi-flow, unidirectional/bidirectional, IMIX and varied offered load.
- Goodput, packet loss, packets/s, reordering, p50/p99/p99.9 latency, microbursts and queue drops.
- Separate plain routing, ACL/QoS, NAT, IPsec and threat inspection results.

### Routing and convergence
- BGP session and route withdrawal, link and process failures, next-hop changes and route churn.
- Measure blackhole duration, packet loss, transient loops, route leaks and time to stable state.
- Report graceful restart and fast-reroute behavior separately.

### Security and change safety
- Unauthorized mutation, privilege escalation, replayed commands, stale authority, revoked identities and configuration drift.
- Seeded critical negatives must never be accepted as safe.
- Verify rollback and independent post-change observation.

### Resilience and autonomy
- Controller and WAN partitions, DNS/authentication unavailability, local service continuity and power interruption.
- Test local forwarding, local policy enforcement, telemetry buffering, safe expiry and controlled reconciliation.
- Distinguish fail-open forwarding from fail-open authorization; the latter is prohibited for privileged changes.

### Energy and thermals
- Measure input power at idle, representative load and saturation.
- Report watts, joules per delivered bit, temperature, fan RPM and performance-per-watt.
- Compare like-for-like hardware and port speeds.

### Wireless
- Use certified equipment and a controlled RF environment.
- Vary client capability, channel conditions, roaming, load and interference.
- Report per-client goodput, retries, airtime fairness, p99 latency and roaming interruption.

## Proposed initial targets

| Measure | Initial target hypothesis | Stretch hypothesis |
|---|---:|---:|
| Critical unsafe-change false accepts | 0 in 1,000 seeded negatives | 0 in 10,000+ |
| Incomplete evidence promoted to PASS | 0 | 0 |
| Rollback in deterministic software-lab cases | 100% of injected eligible failures | Maintain under broader fault matrix |
| Controller partition forwarding | No unintended forwarding interruption in 24-hour lab partition | Seven-day partition with bounded telemetry and safe rejoin |
| Critical drift detection | Detect all seeded critical divergences | Detect supported classes within 30 seconds |
| Routing failover | Establish per-topology baseline, target p95 under 1 s | Sub-250 ms where topology and implementation permit |
| Fast reroute | Measure only on supported platform/topology | Sub-50 ms for qualifying designs |
| Energy | Establish baseline per hardware/port/load profile | Demonstrate improvement against same-class baseline |

These values must be revised after baseline measurements. Do not convert a stretch goal into a product guarantee.

## Method references

Use RFC 2544 for controlled interconnect benchmarking, RFC 2889 for LAN switch benchmarking and RFC 6349 for TCP throughput testing. These are methodological references, not product certifications. TRex and MoonGen are candidate traffic-generation tools; generator saturation must be detected and invalidate a run.

## Status vocabulary

- PASS: complete, calibrated and provenance-bound evidence satisfies all thresholds.
- FAIL: complete valid evidence violates one or more thresholds.
- INCONCLUSIVE: any required evidence, calibration, provenance or measurement validity is missing.
- NOT RUN: no execution occurred. It is not equivalent to PASS.


## Versioned evidence envelope

Use schemas/benchmark-run-manifest-v0.1.schema.json for run provenance and result state. The supplied fixture is deliberately NOT_RUN. A PASS result conditionally requires exact source revision, clean worktree, unsaturated traffic generator, valid calibration, synchronized clocks and digests for raw data, analysis and receipt.

The schema does not authenticate signatures or prove that a claimed digest corresponds to trustworthy physical evidence. The verifier and test harness must do that independently.

For lab setup and result-class boundaries, see LAB_RUNBOOK.md.


## Manifest versioning and test-kind distinction

The initial `benchmark-run-manifest-v0.1` was benchmark-centric. It remains as the initial draft, but new functional, fault-injection, security and conformance results should use `network-test-run-manifest-v0.2`.

The v0.2 manifest separates `test_kind` from `run_class`. A functional route-state test can pass with configuration identity, raw artifacts and evidence receipts without inventing a traffic generator or calibrated latency measurement. A `performance_benchmark` PASS additionally requires an unsaturated generator, valid calibration, synchronized clocks, duration/sample/frame counts and at least one reported performance metric.

The distinction is intentional: functional correctness and throughput benchmarking answer different questions and must not be forced into identical acceptance preconditions.
