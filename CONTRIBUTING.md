# Contributing

## Engineering standard

Contributions should make the system more correct, observable, secure, reproducible or maintainable. Do not weaken a gate to make a test pass.

## Before submitting

- Explain the problem and affected component.
- Identify trust-boundary or data-plane consequences.
- Include deterministic tests and negative controls.
- Record exact hardware/software scope for device-specific claims.
- Distinguish simulation, software-lab and physical-hardware evidence.
- Document unsupported capabilities and known limitations.

## Local checks

    cargo fmt --all -- --check
    cargo test --workspace --offline
    cargo clippy --workspace --all-targets -- -D warnings

## Evidence rules

- A queued, skipped, cancelled or missing test is not a pass.
- Unknown results remain inconclusive.
- Tests must be tied to the exact source revision under review.
- Hardware results require a complete run manifest and raw observations.
- Do not report simulated results as physical measurements.
- Preserve failing fixtures and regression tests.

## Change safety

Network mutations must be staged, bounded and reversible. Changes to authorization, rollback, device adapters or data-plane policy require explicit failure-mode analysis and adversarial tests.

## Pull requests

Keep changes focused. Include summary, motivation, design and trust-boundary impact, test commands and exact results, compatibility notes, risks and limitations.

Do not claim that checks passed unless they ran successfully against the exact commit being proposed.
