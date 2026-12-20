# Capability Evidence Model

## Principle

A feature is not supported merely because:
- a vendor brochure lists it,
- a NOS exposes a generic API,
- a driver has a code path,
- a different board with the same silicon supports it,
- the feature worked on another firmware or NOS release.

Capability support is a claim about an exact target tuple:

`platform ID + vendor + model + board revision + forwarding silicon + firmware + NOS/version + kernel + driver + SDK + SAI`.

Optional version fields are compared exactly. `None` is not a wildcard. Missing required identity fields make the assessment inconclusive.

## Evidence levels

- **SoftwareLab:** repeatable test in a namespace, container, emulator or virtual topology.
- **HardwareInLoop:** a test drives a physical device or physical forwarding hardware.
- **PhysicalDeployment:** measured operation on a documented deployed target.

The requirement declares a minimum evidence level. A software-lab result cannot silently qualify a physical ASIC feature.

## Status vocabulary

- **Verified:** current evidence exists for the exact target tuple, with a SHA-256 identifier, source reference, observation time, expiry and evidence level.
- **Advertised:** a vendor or upstream document claims the feature; this is not qualification.
- **Experimental:** prototype or incomplete validation.
- **Unsupported:** current evidence establishes that the exact target lacks the feature.
- **Unknown:** no reliable conclusion.

Advertised, experimental and unknown are never accepted as satisfying a required capability.

## Resolution

The `network-capability` crate returns:
- `Satisfied`: every requested capability is verified for the exact target, current, and at the minimum evidence level.
- `Unsupported`: at least one required capability has current evidence of non-support.
- `Inconclusive`: records are absent, mismatched, duplicated, expired, incomplete or below the requested evidence level.

An inconclusive result is not a permissive fallback. A required capability must not be compiled into a deployment plan unless the assessment is satisfied.

## Security and evidence limits

The crate checks digest syntax and metadata consistency. It does not hash referenced files, authenticate the source, verify signatures or run hardware tests. The adapter/evidence collector must independently establish those facts. A signed digest proves attribution to a key only after signature verification; it does not prove sensor calibration or physical truth.

## Integration with the Network Change Contract

The contract compiler should resolve every required capability against the exact device tuple before generating a plan. Only the capabilities returned by a satisfied assessment should be exposed to the NCC validator. Mismatched, advertised-only or expired records remain inconclusive and block promotion.


## NCC integration (implemented)

The `network-contract` crate consumes `CapabilityAssessment` values from `network-capability`. Every assessment includes the exact `TargetIdentity`; its `platform_id` must map one-to-one to a device in the NCC scope.

For every required capability on every scoped device:
- `Satisfied` permits validation to continue;
- `Unsupported` makes the contract invalid;
- missing, stale, mismatched, duplicate or `Inconclusive` evidence blocks promotion.

The contract binds the canonical assessment set via `preconditions.capability_assessment_digest`. The NCC validator compares the digest supplied by the trusted collector; it does not compute or cryptographically authenticate the assessment-set receipt.


## Network-plan security capability profile

The current FRR compiler requires all of the following identifiers to be explicitly included in the NCC and assessed on every scoped device:
- bgp
- bgp-rfc8212-explicit-policy
- bgp-rfc9234-role-otc
- bgp-peer-specific-prefix-policy
- bgp-ingress-max-prefix-force

CI fixtures use synthetic SoftwareLab evidence to test the fail-closed wiring. They do not qualify FRR 10.7.1 on a real device. A deployment needs unexpired, source-authenticated evidence for the exact hardware, board, firmware, NOS, kernel, driver and FRR tuple. RPKI validation is a separate future capability and is not implied by these four identifiers.


The peer ingress bound is also required as a distinct capability:
- bgp-ingress-max-prefix-force

This capability means the exact target supports inbound soft-reconfiguration and a forced maximum-prefix limit that counts rejected/filtered received routes. That behavior consumes memory and must be measured; it is not a zero-cost control.
