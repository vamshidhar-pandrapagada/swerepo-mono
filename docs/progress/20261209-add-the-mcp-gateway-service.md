# 2026-12-09 · Add the mcp-gateway service

**Branch:** `add-service-mcp-gateway`

## Done

- Started `services/mcp-gateway` (Python, uv) with `swerepo add service`: a package, its lockfile and a first test.
- Its CI jobs (tests on Python 3.12 to 3.14, lint) in `swerepo-ci.yml`, which `ci-ok` waits for, and its Dependabot entry.
- Its own ADR index, spec and progress, and a line for it in the root `SPEC.md`'s Services list.
- ADR-20261209-d01e records adding the service. No rule locked.

## Next

- Write the gateway's purpose and first behaviours in `services/mcp-gateway/SPEC.md`, then build them.
