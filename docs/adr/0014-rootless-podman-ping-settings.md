# 0014. Rootless deployment does not override the ICMP group range

- Status: Accepted in the Crossmedia fork
- Date: 2026-12-08

## Context

The first rootless deployment built its application image successfully but could not start the migration container. `crun` rejected the inherited `net.ipv4.ping_group_range=0 2147483647` with `Invalid argument`. A group range copied from a Docker configuration cannot be assumed valid in a rootless user namespace.

## Decision

The deployment Compose file no longer overrides `ping_group_range` for application, worker, scheduler or migrations. Keep the unprivileged datagram socket implementation, dropped capabilities and `no-new-privileges` from ADR 0009. Do not change host kernel settings or add privileges to get a migration running.

## Consequences

- Migrations and HTTP/TLS checks no longer depend on writing an ICMP sysctl.
- Ping checks need a separate check against the actual container group mapping and runtime defaults before being used. Removing the override does not establish that ping is available.
- `deploy.sh --skip-build` can resume a configuration-only deployment fix using an already-built local image. Code changes still require a normal build.
