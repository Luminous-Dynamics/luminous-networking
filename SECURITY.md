# Security Policy

## Status

This repository is an early research and prototype project. It is not a production network operating system and has not undergone an independent security audit.

Do not deploy experimental components on production or safety-critical networks.

## Reporting a vulnerability

Please do not publish exploit details, credentials, private keys, customer data or operationally sensitive topology information in a public issue.

Use GitHub's private vulnerability reporting / Security Advisories feature for this repository when available. If that feature is not enabled, contact the repository maintainers privately through the Luminous-Dynamics organization and request a coordinated disclosure channel.

Include affected commit or release, component, platform, impact, prerequisites and a minimal reproduction where safe.

## Security-sensitive changes

Changes involving authentication, authorization, cryptography, remote execution, firmware updates, network policy or rollback require an explicit threat model, negative tests, least-privilege review, safe failure behavior and independent verification where practical.

Never include live secrets in source, issues, logs, benchmark artifacts or test fixtures.
