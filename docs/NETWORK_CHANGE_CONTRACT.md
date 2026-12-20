# Network Change Contract (NCC)

**Status:** initial design proposal, not a stable wire specification.

## Purpose

An NCC describes a proposed network mutation in a form that can be authorized, compiled, staged, observed and independently verified.

It is a control-plane contract. It does not replace NETCONF, gNMI, P4Runtime, device configuration formats or routing protocols.

## Required sections

1. Identity: contract ID, schema version, issuer and creation time.
2. Scope: devices, sites, interfaces, routing domains and affected services.
3. Intent: desired reachability, segmentation, routes, QoS and security invariants.
4. Authority: actor, grant, scope, expiry, approver and revocation reference.
5. Preconditions: observed-state digest, required capabilities, maintenance window and health.
6. Plan: deterministic device-specific actions, ordering and dependencies.
7. Risk bound: maximum affected devices, links, routes, tenants and services.
8. Canary: initial target set and explicit promotion criteria.
9. Rollback: prior known-good state, trigger conditions and recovery procedure.
10. Verification: independent observations and expected invariants.
11. Evidence: firmware/config/topology digests, timestamps, event logs and result status.

## State machine

    DRAFT
      -> VALIDATED
      -> AUTHORIZED
      -> STAGED
      -> CANARY
      -> ROLLING_OUT
      -> VERIFYING
      -> COMMITTED

Any state before COMMITTED may enter ABORTED or ROLLBACK.

Unknown state, lost authority, failed precondition or unverifiable result must block promotion.

## Safety rules

- A contract cannot confer authority on its own issuer.
- A capability mismatch is a hard block for required behavior.
- A stale observed-state digest invalidates the plan and requires revalidation.
- Device acknowledgement is not verification.
- A health signal must have source, timestamp, freshness bound and quality status.
- Canary promotion requires explicit, machine-checkable criteria.
- Rollback is itself an authorized, bounded action with independent post-checks.
- A partitioned controller cannot silently widen local authority.
- Every contract and transition is attributable and tamper-evident.

## First implementation scope

The first Rust version should parse a typed contract, validate required fields and capability declarations, produce a deterministic plan digest, and reject invalid or incomplete inputs. It must not yet contain live device credentials or perform device mutations.

## Non-goals

NCC is not a new routing protocol, a universal device configuration language, a proof of hardware correctness, or an AI agent permission system.


## Implemented lifecycle guard

The network-contract crate exposes a pure transition_state guard with the following states:

Draft → Validated → Authorized → Staged → Canary → RollingOut → Verifying → Committed.

A bounded failed rollout may transition from Staged, Canary, RollingOut or Verifying to RollingBack, then to RolledBack after independent verification. Draft, Validated, Authorized and Staged may be aborted. Terminal states cannot be reopened.

Promotion requires fresh positive evidence. Missing evidence produces a distinct error from rejected evidence. Rollback relies on the contract's previously authorized rollback plan and availability of the known-good state; it does not require a live change grant, because expiration during a failed rollout must not block a bounded pre-authorized restoration.

This is a state-transition guard, not a persistent event log, signature verifier or live device executor.


## Per-device capability evidence (implemented)

The contract precondition now includes `capability_assessment_digest`, which binds the canonical set of per-device capability assessments. Validation requires exactly one assessment for every device ID in `scope.devices`; the assessment's `TargetIdentity.platform_id` must equal that device ID.

For each scoped device:
- all required capabilities must have `FindingOutcome::Satisfied`;
- a current evidence-backed `Unsupported` finding makes the contract `Invalid`;
- an absent, advertised-only, experimental, stale, mismatched, duplicate or otherwise inconclusive assessment blocks promotion as `Inconclusive`;
- an assessment for a device outside the contract scope makes the contract `Invalid`.

The validator compares the collector-provided assessment-set digest with the contract's digest. It does not canonicalize, hash or authenticate the assessment records itself. The evidence collector must compute the canonical digest and verify record provenance before submitting the context.
