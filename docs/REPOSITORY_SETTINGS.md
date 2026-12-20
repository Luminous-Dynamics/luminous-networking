# Repository Settings Profile

This document records the intended GitHub repository configuration. It is not proof that account-level settings have been applied.

## About

**Description**

Open, sovereign and verifiable networking infrastructure. Rust-first control plane, routing and switching integrations, network security, distributed resilience, and reproducible hardware qualification.

**Topics**

networking, routing, switching, network-operating-system, network-automation, network-security, network-resilience, network-assurance, rust, nixos, sonic, frrouting, openconfig, p4, open-hardware

## Features

| Setting | Intended value | Reason |
|---|---|---|
| Issues | Enabled | Engineering tasks and defect tracking |
| Projects | Enabled | Cross-workstream planning |
| Wiki | Disabled | Keep versioned documentation beside source |
| Discussions | Optional; enable when community participation begins | Separate design discussion from issues |
| Downloads | Disabled | Use tagged Releases with provenance |
| Sponsorships | Leave unchanged | Organization-level choice |

## Pull request and merge policy

- Squash merging: enabled.
- Rebase merging: enabled.
- Merge commits: disabled.
- Auto-merge: disabled until branch rules and CI are stable.
- Automatically delete head branches: enabled.
- Require linear history: enabled when merge commits are disabled.
- Keep force-push disabled on main.

## Main branch ruleset

Create a ruleset targeting main after the CI workflow has produced its first successful run.

- Require pull requests before merging.
- Require the Rust formatting, tests and lint check.
- Require branches to be up to date before merging.
- Require conversation resolution.
- Block force pushes and branch deletion.
- Do not require an approving review while there is only one maintainer; add at least one approval when a second qualified maintainer is available.
- Do not require signed commits until the maintainers' signing workflow is established.
- Avoid admin bypass for ordinary changes; retain a documented break-glass process for repository recovery.

A queued, skipped, cancelled, stale or missing check is not a pass. Do not add a required check until its exact name and successful behavior are confirmed.

## Apply

Open the repository Settings page:

https://github.com/Luminous-Dynamics/luminous-networking/settings

The connected GitHub interface used for this work can read repository metadata and rulesets but does not expose repository metadata PATCH, feature-toggle or ruleset-write operations. Therefore, this profile is a manual settings checklist, not a claim that these settings have been applied.
