# SigmaOS-access-control

This repository is currently a minimal no_std component scaffold. Its library exposes a Component value with the fixed name SigmaOS-access-control.

## Overview

`SigmaOS-access-control` — Provides access control functionality for resources, including permissions, roles, policies, and access control lists (ACLs). It follows the fleet-wide
engineering principles: single responsibility, fail-fast errors, secure
defaults, AAA-tested code, and SigmaOS identity only.

## Component Contract

See `COMPONENT.toml` for the machine-readable contract (`provides`,
`depends_on`, maturity). See `AGENTS.md` for agent/contributor rules.

## Debian-Track Readiness (Debian/Mint-style stability)

`sigmaos-access-control` provides access control functionality used by Debian-track system security flows:

- [ ] Signed `.deb` publish into `trixie-sigmaos` via `SigmaOS-pkgs-deb/scripts/publish-deb.sh` (maintainer GPG key `SIGMAOS_DEB_SIGN_KEY` from CI secrets).
- [ ] Repo served over HTTPS at `SIGMAOS_DEB_REPO_URL`; referenced when building the Debian live image.
- [ ] Installed-system verification on clean trixie: `apt install sigmaos-access-control`; `piuparts` install/upgrade and `autopkgtest` smoke green in CI.
- [ ] access-control integrates with Debian `pam`/`polkit` access control stack on trixie.

## Maintenance & R&D (Debian-like stability)

- Track Debian `pam`/`polkit` stable releases and backport safe access-control semantics compatible with SigmaOS identity.
- Maintain a compatibility matrix: every access-control command vs. Debian reference behavior, with exit-code fidelity notes.
- Regression watch: run access-control tests on every Debian point release in CI; record results in `wiki/Regression-matrix.md`.
- Research: reproducible ACL/policy output for deterministic access-control fixtures.

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector and registry
