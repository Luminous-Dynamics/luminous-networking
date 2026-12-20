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
