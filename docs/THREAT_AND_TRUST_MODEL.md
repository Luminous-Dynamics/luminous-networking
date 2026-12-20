# Threat and Trust Model

## Assets

- Packet forwarding and routing integrity.
- Management plane availability and authorization.
- Device identity, firmware and configuration integrity.
- Tenant segmentation, secrets and traffic confidentiality.
- Routing information and control-plane sessions.
- Telemetry, benchmark records and evidence receipts.
- Recovery paths and out-of-band management.

## Adversaries and failure sources

- Remote attacker with network reachability.
- Compromised tenant, operator account or automation credential.
- Malicious or compromised controller and third-party dependency.
- Rogue or compromised network device.
- Supply-chain compromise in firmware, bootloader, SDK or build pipeline.
- Misconfiguration, stale state, clock error or telemetry corruption.
- WAN partition, controller outage, power loss and hardware fault.

## Trust boundaries

1. Operator identity to management API.
2. Intent service to authorization service.
3. Controller to local device agent.
4. Agent to NOS and hardware abstraction.
5. NOS/driver to NIC or ASIC.
6. Site boundary to inter-site transport.
7. DUT to measurement system.
8. Raw observations to evidence verifier.

Do not trust a component merely because it is inside the same organization or network.

## Required controls

- Least-privilege roles and scoped, expiring grants.
- Strong device identity and protected private keys.
- Secure boot and signed software/firmware updates where supported.
- Explicit policy authorization for every privileged mutation.
- Replay protection and request idempotency.
- Authenticated management transports.
- Route filtering and origin validation appropriate to deployment.
- Network segmentation and default-deny management access.
- Local continuation of authorized forwarding during controller loss.
- Bounded local authority; no implicit privilege expansion while offline.
- Staged rollouts, canary health gates and rollback.
- Immutable or tamper-evident event/evidence records.
- SBOM, dependency pinning and reproducible build work where feasible.

## Safety distinctions

**Fail-open forwarding is not fail-open authorization.** During controller loss, the device should preserve an already-authorized forwarding configuration. It must not accept new privileged changes merely because a policy or authority service is unavailable.

**A signed receipt is not physical truth.** Signatures attribute a statement to a key. They do not prove that a sensor was calibrated, counters were honest or a topology matched the manifest.

**AI output is untrusted input.** A model cannot grant itself device access, widen a change scope or suppress a failed safety gate.

## Initial adversarial tests

- Replay a previously accepted change request.
- Submit a contract with an expired or revoked grant.
- Change device state after plan compilation.
- Return stale or missing telemetry while reporting healthy status.
- Saturate the traffic generator and attempt to qualify the DUT.
- Report RX frames greater than TX frames.
- Interrupt controller connectivity during rollout.
- Kill the local management agent while forwarding traffic.
- Promote a canary after only partial verification.
- Reconcile divergent sites with conflicting policy versions.

## Security posture

This is a starting threat model, not a security audit. Production claims require target-specific review, adversarial testing, independent assessment and explicit residual-risk disclosure.
