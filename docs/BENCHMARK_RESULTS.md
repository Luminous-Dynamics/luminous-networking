# Compiler Benchmark Results

## CI smoke baseline — 2026-12-20

Source revision: `64d74104f97610ce445ed628a470134d4fac13d0acad96bda13349b9072b34fd`

Workflow: [CI run #61](https://github.com/Luminous-Dynamics/luminous-networking/actions/runs/50645711477)

Environment: GitHub-hosted Linux runner, Rust stable, Cargo development/debug profile. This is a harness smoke run, not a release benchmark. The scaling case used four repetitions at each size; p95 and p99 are therefore only the maximum order statistic and should not be interpreted as stable tail latency.

| Routers / links | p50 compile + canonicalization | p95 / p99 | Canonical plan bytes |
|---:|---:|---:|---:|
| 3 | 71.55 µs | 169.05 / 169.05 µs | 4,340 |
| 10 | 203.54 µs | 235.27 / 235.27 µs | 13,885 |
| 100 | 2.249 ms | 2.462 / 2.462 ms | 137,484 |
| 1,000 | 23.982 ms | 27.979 / 27.979 ms | 1,380,945 |

The process peak RSS for the 3–1,000-router scaling command was 11,399,168 bytes. The separate 1,000-repetition metamorphic run at three routers reported p50 66.37 µs, p95 85.38 µs and p99 97.42 µs; all four equivalent orderings were exercised and canonical bytes remained identical.

## Interpretation

- The output size grew approximately linearly across these four synthetic ring sizes.
- The measured p50 at 1,000 routers was approximately 24 ms on this debug-build runner.
- The benchmark includes NCC validation, capability lookup, topology validation, FRR rendering and canonical serialization. It excludes fixture construction.
- These measurements do not prove support for a 1,000-router production network. They do not measure protocol convergence, packet forwarding, controller behavior, hardware, thermal or link conditions.

## Next baseline

CI now adds 30-repetition release-mode runs at 3, 10, 100 and 1,000 routers. The manually dispatched Compiler Benchmark Campaign workflow can run optional 5,000 and 10,000 router stretch cases. Replace this smoke table only with results that identify the exact source SHA, workflow run, Rust version, runner class, repetition count and complete output distributions.


## Release-mode baseline — 2026-12-20

Source revision: `7df33a1c47d0fe0d31a54d96c3284fe7db8e0b35fa8d8f43d11e7daa94e524e0`

Workflow: [CI run #63](https://github.com/Luminous-Dynamics/luminous-networking/actions/runs/50646221309)

Environment: GitHub-hosted Linux runner, Rust stable, Cargo release profile. Thirty repetitions per router count; four semantically equivalent input orderings exercised on every repetition. Process peak RSS for the 3–1,000-router release scaling command: 10,735,616 bytes.

| Routers / links | p50 compile + canonicalization | p95 | p99 | Canonical plan bytes | Devices/s at p50 |
|---:|---:|---:|---:|---:|---:|
| 3 | 12.93 µs | 19.57 µs | 47.54 µs | 4,340 | 231,964.7 |
| 10 | 41.79 µs | 51.03 µs | 55.88 µs | 13,885 | 239,280.2 |
| 100 | 464.25 µs | 490.50 µs | 613.72 µs | 137,484 | 215,403.0 |
| 1,000 | 4.870 ms | 6.245 ms | 6.276 ms | 1,380,945 | 205,355.1 |

The separate 1,000-repetition, three-router metamorphic run in the same workflow reported p50 50.19 µs, p95 69.28 µs and p99 73.55 µs. Four equivalent orderings were exercised on every iteration; no canonical-output mismatch occurred.

## Interpretation and limits

- At the same 1,000-router synthetic topology, release p50 was approximately 4.87 ms versus approximately 23.98 ms in the earlier debug smoke. These are different build profiles and should not be mixed into one time series.
- Output bytes were linear in router count for this synthetic ring. That is expected from the number of device configurations and canonical plan content; the route-policy line count is bounded by the fixed number of reserved loopback pools.
- These results are for a pure software compiler on one GitHub-hosted Linux runner. They do not measure FRR parsing or convergence, BGP forwarding, a controller, an ASIC, a physical network, or a supported production scale.
- Thirty repetitions provide a preliminary release baseline, not a full tail-latency characterization. Repeat on stable, controlled hardware and publish raw samples before setting performance guarantees.


## Release-mode baseline after peer-origin and ingress-limit policy — 2026-12-20

Source revision: `e96e7bf728a05b3328c8dffda6a8df100f97a8d1ee84f62a9dbbcfca40e0ae60`

Workflow: [CI run #88](https://github.com/Luminous-Dynamics/luminous-networking/actions/runs/50657666603)

Environment: GitHub-hosted Linux runner, Rust stable, Cargo release profile. Thirty repetitions per router count; four semantically equivalent input orderings were exercised across each case. Loopback-pool count was fixed at two. Process peak RSS for the 3–1,000-router scaling run: 15,216,640 bytes.

| Routers / links | p50 compile + canonicalization | p95 | p99 | Canonical plan bytes | Devices/s at p50 |
|---:|---:|---:|---:|---:|---:|
| 3 | 15.153 µs | 33.750 µs | 50.346 µs | 7,031 | 197,980.6 |
| 10 | 45.989 µs | 63.826 µs | 64.898 µs | 22,894 | 217,443.3 |
| 100 | 527.152 µs | 562.926 µs | 752.140 µs | 228,322 | 189,698.6 |
| 1,000 | 5.712 ms | 6.292 ms | 7.997 ms | 2,294,713 | 175,065.4 |

The separate 1,000-repetition, three-router metamorphic run in the same workflow reported p50 54.582 µs, p95 62.323 µs and p99 87.401 µs. It applied four equivalent input-order variants and produced no canonical-output mismatches. That run's process peak RSS was 3,432,448 bytes.

### Policy-cost comparison with the earlier release baseline

The earlier release baseline (run #63, source revision `7df33a1c47d0fe0d31a54d96c3284fe7db8e0b35fa8d8f43d11e7daa94e524e0`) predates per-peer origin and forced inbound route accounting.

| Routers | Earlier p50 | Current p50 | p50 delta | Earlier plan bytes | Current plan bytes | Size delta |
|---:|---:|---:|---:|---:|---:|---:|
| 3 | 12.93 µs | 15.153 µs | +17.2% | 4,340 | 7,031 | +62.0% |
| 10 | 41.79 µs | 45.989 µs | +10.0% | 13,885 | 22,894 | +64.9% |
| 100 | 464.25 µs | 527.152 µs | +13.5% | 137,484 | 228,322 | +66.1% |
| 1,000 | 4.870 ms | 5.712 ms | +17.3% | 1,380,945 | 2,294,713 | +66.2% |

This is an observed cost of the larger peer-specific policy, AS-path checks, strict BGP role statements, inbound soft-reconfiguration and forced maximum-prefix configuration. The process RSS for the scale run was approximately 41.7% higher than the earlier baseline. These are measurements of the planner and its output, **not** measurements of FRR's Adj-RIB-In memory or packet forwarding.

### Interpretation and next comparison

- The 1,000-router synthetic plan still compiles in approximately 5.71 ms p50 on this runner.
- Output size and plan time increased after adding security policy. This is expected, and is now an explicit engineering budget rather than a hidden regression.
- The compiler includes the complete per-device target and generated configuration in canonical JSON; output size grows with router count.
- The forced inbound accounting memory cost has **not** been measured on a live FRR process. The current HIL target is to measure Adj-RIB-In memory, session shutdown at the limit, and route restoration after policy changes.
- Run #88 is a software-only compile benchmark. It does not prove FRR config acceptance, BGP role negotiation, OTC behavior, RIB/FIB routes, or ASIC forwarding.
