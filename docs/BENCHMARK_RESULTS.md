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
