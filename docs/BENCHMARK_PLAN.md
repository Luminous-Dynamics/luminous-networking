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


## Layer-specific methodology

- **Ethernet switch forwarding:** use RFC 2544 and RFC 2889 for controlled throughput, frame loss, latency, congestion and switching behavior.
- **TCP service performance:** use RFC 6349 for TCP throughput framing; do not substitute TCP goodput for packet-forwarding throughput.
- **BGP data-plane convergence:** use RFC 7747 and its RFC 4098 terminology for black-box data-plane convergence after peer/downstream-link failures. RFC 7747 explicitly leaves control-plane convergence out of scope, so report RIB/control-plane and FIB/data-plane timing separately.
- **Controller performance:** use RFC 8455 terminology for path provisioning rate, topology change detection and controller recovery. Treat the RFC as terminology/method inspiration, not a guarantee that our controller uses the same architecture.
- **Telemetry:** use RFC 9232 as the architecture/taxonomy reference. Measure export delay, loss, CPU/bandwidth overhead and any impact on forwarding with telemetry disabled and enabled.

## Comparison protocol

1. Compare on identical hardware, optics, port breakout, link configuration and traffic-generator setup.
2. Run the vendor NOS baseline and Luminous stack on the same physical DUT where platform support allows; if hardware differs, report it as a different comparison class.
3. Separate plain forwarding from ACL, QoS, NAT, IPsec, telemetry and threat inspection.
4. Measure both data-plane and control-plane convergence; record the fault trigger, first lost packet, first successful alternate-path packet, route state, and stable-state time.
5. Randomize/interleave baseline and candidate runs where feasible; record ambient/device temperature, power, fan state and test order.
6. Report distributions, repetitions, confidence intervals and all excluded/invalid runs. Thirty repetitions is an initial internal target for convergence profiles, not an RFC requirement.
7. Treat a saturated traffic generator, missing timestamp calibration, incomplete telemetry or unknown DUT image/configuration as INCONCLUSIVE.

The purpose is to beat comparable systems on measured operational outcomes, not to select an easier metric or mix unlike test classes.


## Full JSON Schema validation

CI uses the pinned Python `jsonschema` 4.26.0 implementation, which supports Draft 2020-12, to validate the schemas and positive/negative examples. The tests cover:
- valid NCC v0.1 with its capability-assessment digest,
- rejection when that digest is missing or malformed,
- legacy benchmark v0.1 and functional NOT_RUN v0.2 fixtures,
- functional PASS without benchmark-only generator/calibration fields,
- rejection of missing configuration identity or raw artifacts,
- performance PASS with calibrated unsaturated traffic generation,
- rejection of a saturated generator, invalid calibration or missing immutable software-lab image digest.

The validator and fixtures are test infrastructure; they do not authenticate evidence, verify digests against raw files or certify physical hardware.


## Intent compiler scaling and determinism campaigns

The dependency-free runner is `crates/network-plan/src/bin/scale-bench.rs`.

Run the baseline campaign:

```sh
cargo run --release -p network-plan --bin scale-bench -- --counts 3,10,100,1000 --repetitions 30
```

Run the stretch campaign separately:

```sh
cargo run --release -p network-plan --bin scale-bench -- --include-stress --repetitions 30
```

The harness constructs a connected synthetic IPv4 ring, a valid NCC, one exact-target verified capability assessment per router, and reserved loopback allocation. It times the real compiler plus canonical plan serialization; setup/fixture construction is outside the timed interval. It records every sample, p50/p95/p99, canonical output size, devices per second and Linux process peak RSS when available. It verifies identical canonical bytes across repetitions.

These are host-specific software measurements. They do not measure packet forwarding, FRR convergence, BGP performance, a network controller, ASIC throughput or physical reliability. Always record CPU, RAM, OS, Rust toolchain, release profile, exact source commit, router/link counts, capability assessment count and loopback pool count alongside the output.

### Baseline targets

- 3, 10, 100 and 1,000 routers: 30 repetitions each; publish the full distribution, not only the median.
- 5,000 and 10,000 routers: optional stretch tests; do not imply support from a successful synthetic compile.
- Zero canonical-output mismatches across identical compile repetitions.
- No growth in per-device route-policy lines with router count when the loopback pool count is unchanged. The intended invariant is (O(P)) prefix-list entries per device, where (P) is reserved-pool count, rather than (O(R)) exact-loopback entries per device.
- Track peak RSS and canonical plan bytes. Establish host baselines before setting absolute latency thresholds.

### Metamorphic determinism campaign

For each generated valid intent, apply semantically equivalent mutations:
- reverse router order,
- reverse link order,
- reverse endpoints of each point-to-point link,
- reverse loopback-pool order.

Canonical plan bytes must remain identical. Invalid mutations must remain rejected:
- expired authority or capability evidence,
- wrong capability-assessment digest,
- duplicate or out-of-scope device assessments,
- loopback outside reserved allocation pools,
- overlapping loopback pools.

The test campaign should produce zero unexpected accepts, zero unexpected rejects and zero canonical digest mismatches. The current unit tests cover representative cases; the 1,000-repetition profile is a campaign target, not yet an executed result.


## Release-mode benchmark workflow

CI now runs a release-mode baseline at 3, 10, 100 and 1,000 routers with 30 repetitions per size. This is still a synthetic software benchmark and must be compared only on the same runner class/toolchain.

For larger opt-in campaigns, use the GitHub Actions workflow `Compiler Benchmark Campaign` (`.github/workflows/benchmark.yml`). It runs against the exact dispatch SHA and accepts router counts, repetitions and optional 5,000/10,000 stretch cases. The benchmark JSON is printed in the workflow log; record the run URL, runner OS, Rust version and source SHA with any result copied into a report.
