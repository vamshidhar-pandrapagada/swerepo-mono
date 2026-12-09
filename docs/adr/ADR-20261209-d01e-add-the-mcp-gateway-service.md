---
id: ADR-20261209-d01e
title: Add the mcp-gateway service
status: ACCEPTED            # PROPOSED | ACCEPTED | SUPERSEDED | REJECTED
date: 2026-12-09
scopes: [services/mcp-gateway, .github/workflows/swerepo-ci.yml, .github/dependabot.yml]
invariants: []              # SeamSpec rule ids that enforce it, if any
supersedes: null
superseded_by: null
---

# ADR-20261209-d01e: Add the mcp-gateway service

## Context

The system needs a gateway for MCP (Model Context Protocol) traffic. That gateway is its own concern, separate from
what the orchestrator, cron-service, harness-service and sidecar each do, so it gets its own service rather than
growing inside one of them.

## Decision

1. Add `mcp-gateway` as a Python service in `services/mcp-gateway`, started with `swerepo add service`: a uv package
   with its own lockfile, a first test, and ruff and pytest settings.
2. Give it its own CI jobs (tests on Python 3.12 to 3.14, and lint) that `ci-ok` waits for, and its own Dependabot
   entry, like the other services.
3. Give it its own ADRs, spec and progress, like the other services. Decisions that stay inside the gateway go in
   `services/mcp-gateway/docs/adr/`; this ADR records only that the service exists.

**Alternatives considered:**
- **Put the gateway inside the orchestrator.** Why not: it would tie the gateway's dependencies and releases to the
  orchestrator's, and every other service would reach MCP through the orchestrator.

## Enforced Invariants

None yet. The repository's hygiene rules (privacy, ADR index, changelog, CI tests) already cover the new service's
files and CI jobs. Rules on the gateway's own behaviour can be proposed once it has some.

## Consequences

- A fifth set of CI jobs runs on each pull request, and Dependabot watches one more `uv.lock`.
- The gateway's behaviour is written down in `services/mcp-gateway/SPEC.md` as it is built.
- How the other services reach the gateway is a contract between services: it goes in the root `SPEC.md` when it is
  decided.
