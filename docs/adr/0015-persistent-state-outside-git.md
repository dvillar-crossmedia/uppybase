# 0015. Crossmedia persistent state lives outside the Git checkout

- Status: Accepted in the Crossmedia fork
- Date: 2026-12-08

## Context

The operator wants Git to contain only reproducible code at `/opt/infrastructure/crossmedia/uptime`. Private configuration, PostgreSQL, Redis, application files, certificates, logs and backups must live on the separate storage filesystem at `/storage/crossmedia/uptime`. The running installation has seven named volumes and a private `deploy/.env` and `deploy/state/`.

## Decision

Use external bind mounts for all deployment data. Read `.env` explicitly from the storage directory through a Compose wrapper. Keep the existing Compose project name and application image so migration does not rebuild code or create an unrelated stack. Keep the current Keycloak client and public URL.

Migrate as the rootless owner, `crossmedia`. Stop writers, save a PostgreSQL dump and the unchanged encryption key, stop PostgreSQL and Redis, then copy and compare the seven volumes in Podman's user namespace. Start the new mounts, verify HTTPS and record counts, and archive the old private checkout files outside Git. Keep original volumes until the operator verifies application behavior. A failed migration attempts to reactivate those volumes; a persistent marker keeps normal scripts on the original configuration until reviewed.

Rename the code directory only after verifying the data move, then regenerate the user startup unit and Nginx mounts. Never regenerate `APP_KEY` or the database password during this change.

## Consequences

- A Git update or a fresh checkout does not contain any unique application state; recovery still requires PostgreSQL, the matching `APP_KEY` and the private configuration.
- Files keep container ownership with `podman unshare`; no privileged container or host-wide Podman storage change is required. Shared mounts use `:z`, private mounts use `:Z` when SELinux is enabled.
- Container output goes to private files under storage with a 10 MB size limit per container. Capture the old container logs before replacing the containers.
- The initial transfer needs free space for both the original data and a copy plus the database dump. Original volumes are temporary recovery copies and require a separate retirement decision.
- This changes file placement, not ADR 0006's PostgreSQL authority or backup format. A local copy alone does not provide off-server recovery. Scheduled application backup settings remain in PostgreSQL.

Podman 5.6 documents [user namespace operations](https://docs.podman.io/en/v5.6.0/markdown/podman-unshare.1.html) and [external log paths](https://docs.podman.io/en/v5.6.0/markdown/podman-run.1.html#log-opt-name-value).
