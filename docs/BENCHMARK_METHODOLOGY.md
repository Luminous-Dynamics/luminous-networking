# Benchmark Methodology and Comparison Protocol

## Why separate measurement layers?

A network change can involve several different clocks and state machines:

- controller notices a topology change,
- protocol process recomputes routes,
- routing information base (RIB) converges,
- forwarding information base (FIB) is updated,
- packets begin using the alternate path,
- service-level traffic recovers,
- telemetry and management state catch up.

These are not one convergence number. Report each boundary separately and include the end-to-end service result.

## Applicable references

| Area | Reference | What it contributes | What it does not establish |
|---|---|---|---|
| Interconnect forwarding | RFC 2544 | Controlled throughput, loss and latency methodology for interconnect devices | Full product reliability or service-level correctness |
| LAN switching | RFC 2889 | Switching, congestion, filtering and address handling benchmarks | Router control-plane convergence |
| TCP throughput | RFC 6349 | TCP throughput test framework | Raw packet-forwarding capacity |
| BGP data-plane convergence | RFC 7747 + RFC 4098 terminology | Black-box data-plane convergence after BGP peer or downstream-link failures | Control-plane convergence methodology |
| SDN/controller performance | RFC 8455 | Terminology for controller path provisioning and topology change performance | A complete benchmark for this project's architecture |
| Network telemetry | RFC 9232 | Telemetry architecture and taxonomy | A single numeric telemetry performance standard |

RFC 7747 explicitly focuses on data-plane convergence and states that control-plane convergence methodology is out of scope. Luminous must report route/RIB and forwarding/FIB convergence as distinct values.

## Proposed test sequence

### A. Establish exact baseline

Record hardware, board, forwarding silicon, firmware, NOS, kernel, driver, SDK, SAI, optics, breakout mode, port speed and all relevant feature configuration. Bind the run to exact source and configuration digests.

### B. Forwarding benchmark

Use a calibrated external generator. Measure:
- offered load, goodput and packets per second,
- frame loss and reordering,
- p50/p95/p99/p99.9 latency,
- microbursts and queue drops,
- CPU, memory, temperature, fan speed and input power.

Use frame-size sweeps, single/multi-flow traffic and IMIX where appropriate. Separate unidirectional and bidirectional results.

### C. BGP data-plane convergence

For a fixed topology and routing policy:
1. Bring the DUT and traffic paths to a stable baseline.
2. Generate a continuous, independently observed test flow across the path.
3. Trigger a peer failure, downstream-link failure or route withdrawal.
4. Record failure trigger time, BGP session state, RIB change, FIB/next-hop change, first successful packet over the alternate path and stable-state time.
5. Repeat with default protocol timers as a baseline, then test tuned timers/fast-reroute as separate profiles.
6. Report packet loss and blackhole duration, not merely BGP session-down time.

### D. Controller and intent performance

Measure:
- intent validation and plan compilation latency,
- path/route provisioning rate,
- time to detect a topology change,
- rollout/canary duration,
- controller restart and leader failover behavior,
- amount of work completed while a site is partitioned.

Measure the controller separately from the forwarding system; never attribute a controller's path-programming rate to ASIC packet throughput.

### E. Telemetry overhead

Compare telemetry disabled, periodic, on-change and streaming modes under the same offered load. Report:
- export delay and sample loss,
- telemetry bandwidth and storage rate,
- device/controller CPU and memory,
- forwarding goodput, latency, queue drops and power.

Telemetry must not materially degrade normal forwarding; if it does, the cost must be explicit and bounded.

## Fair competitive comparison

- Compare Luminous and incumbent NOS on the same DUT/ASIC when possible.
- Keep optics, ports, features, timers, policies and offered traffic identical.
- Include both baseline NOS and feature-enabled product configuration.
- Report performance per feature, not just a single headline number.
- Interleave repeated baseline and candidate runs where possible to reduce thermal/time drift.
- Publish repetitions, distribution, confidence intervals, exclusions and raw artifacts.
- Never mix simulation, software-lab, hardware-in-loop and physical-deployment results in one ranking.

Thirty repetitions is an initial internal target for convergence measurements, not a requirement in the referenced RFCs.

## Invalid test conditions

A run is INCONCLUSIVE when the traffic generator is saturated, clocks are uncalibrated for a timing claim, device telemetry is incomplete, target identity is ambiguous, or raw evidence cannot be tied to the test manifest.

A missing or queued runner result is NOT RUN—not PASS.


## Intent compiler performance and metamorphic testing

The intent compiler has a separate software-only benchmark because network forwarding performance is not a valid measure of configuration planning throughput.

The scaling harness reports end-to-end compile plus canonical serialization latency, output bytes and process peak RSS for connected synthetic rings at 3, 10, 100 and 1,000 routers. Optional 5,000 and 10,000 router stretch cases are not product-support claims. Fixture construction is outside the timed region, and the output records every repetition so distributions can be recomputed.

The deterministic metamorphic campaign reverses router order, link order, point-to-point endpoint order and loopback-pool order. These transformations must preserve canonical bytes. Seeded invalid mutations must remain rejected. The campaign target is at least 1,000 repetitions with zero canonical-output mismatches, zero unexpected accepts and zero unexpected rejects.

The compiler emits one prefix-list entry per reserved loopback pool, constrained to /32 routes, and uses the same list for inbound and outbound routing. With a fixed pool count, per-device policy size is independent of router count. This bounds configuration growth; it does **not** authenticate route origin. Production deployment still requires exclusive pool allocation, peer-specific route policy and origin validation where applicable.
