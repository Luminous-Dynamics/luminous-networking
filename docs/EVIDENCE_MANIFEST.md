# Network Test Run Evidence Manifest v0.2

## Why v0.2 exists

The first benchmark manifest draft was too restrictive for non-performance network tests. Route correctness, fault recovery, security tests and conformance checks do not necessarily use a traffic generator or calibrated latency measurement.

v0.2 separates:
- `test_kind`: functional, fault injection, performance benchmark, security or conformance.
- `run_class`: simulation, software lab, hardware-in-loop or physical deployment.

## Common PASS requirements

Every PASS must bind:
- exact source revision and clean worktree,
- exact target configuration digest,
- non-empty raw artifact references,
- raw-data, analysis and receipt digests.

For software-lab PASS results, the image must be pinned by an OCI digest. For hardware-in-loop and physical-deployment PASS results, record vendor, model, hardware revision, firmware version and NOS version.

A digest is only a content identifier. The verification system must still establish that the artifact was actually collected from the claimed target and that its provenance is trustworthy.

## Performance benchmark PASS

A performance benchmark additionally requires:
- traffic-generator identity and build,
- generator saturation explicitly false,
- valid calibration record,
- synchronized clocks,
- nonzero duration, sample and frame counts,
- at least one reported performance metric (goodput, p99 latency or power).

## Functional, fault-injection, security and conformance PASS

These test kinds do not require a traffic generator or timestamp calibration by default. They still require the common evidence envelope and at least one raw artifact. Their result should include named observations (for example route convergence, expected next hop, recovery success or a policy invariant).

When a functional test makes a time-based claim, include the relevant clock source, calibration and monotonic timing evidence in its test profile. Do not infer timing validity from this schema alone.

## Statuses

- PASS: all applicable preconditions and evidence requirements are met.
- FAIL: complete evidence shows one or more required assertions failed.
- INCONCLUSIVE: required evidence is missing, unsupported or invalid.
- NOT_RUN: no execution occurred; start/end timestamps, raw artifacts and evidence digests remain absent.

## Limitations

The schema does not verify signatures, hash content, calibrate hardware, authenticate a traffic generator or prove physical topology. The collection and verification pipeline must do that separately.
