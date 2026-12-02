<p align="center"><a href="https://laravel.com" target="_blank"><img src="https://raw.githubusercontent.com/laravel/art/master/logo-lockup/5%20SVG/2%20CMYK/1%20Full%20Color/laravel-logolockup-cmyk-red.svg" width="400" alt="Laravel Logo"></a></p>

## About Laravel

Laravel for Rust is a full-stack web framework built for ambitious applications. We believe building software should be a productive, rewarding experience from day one. Laravel gives you everything you need out of the box by handling the foundational pieces of modern web development, such as:

- [Simple, fast routing engine](https://laravel.com/rust/docs/routing).
- Modern frontends in React or Vue with [Inertia](https://laravel.com/rust/docs/inertia).
- Expressive [request validation](https://laravel.com/rust/docs/validation).
- Multiple back-ends for [session](https://laravel.com/rust/docs/session) and [cache](https://laravel.com/rust/docs/cache) storage.
- Expressive, intuitive [database ORM](https://laravel.com/rust/docs/models).
- Database agnostic [schema migrations](https://laravel.com/rust/docs/migrations).
- [Robust background job processing](https://laravel.com/rust/docs/queues).
- [Concurrent task management](https://laravel.com/rust/docs/tasks).
- [Durable, fault-tolerant workflows](https://laravel.com/rust/docs/workflows).
- [Real-time event broadcasting](https://laravel.com/rust/docs/broadcasting).

Laravel is accessible, powerful, and provides tools required for large, robust applications.

## Learning Laravel

Laravel for Rust has extensive and thorough [documentation](https://laravel.com/rust/docs), making it a breeze to get started with the framework. If you're new to Laravel for Rust, start with the [installation guide](https://laravel.com/rust/docs/installation).

## Self-hosting

uppybase runs as five containers: the web app, a queue worker, the scheduler (which starts a check every 5 seconds), PostgreSQL and Redis. A short-lived `migrate` container applies database migrations before the others start. You need Docker with Compose v2.

### Quick install

```shell
curl -fsSL https://raw.githubusercontent.com/uppybase/uppybase/main/install.sh | sh
```

The script installs into `~/uppybase`, asks for the port (default `8000`) and the public URL, writes a `.env` with a fresh `APP_KEY` and a random database password, starts the stack and waits until it responds. Then open `<your URL>/setup` to create the admin account.

To skip the questions, set `UPPYBASE_PORT`, `UPPYBASE_URL` and `UPPYBASE_DIR` (pipe into `sh` with the variables after it: `... | UPPYBASE_PORT=9000 sh`). `UPPYBASE_IMAGE` picks another image, and `UPPYBASE_SOURCE=/path/to/checkout` builds the image from a local checkout instead of pulling it.

### Manual install

Copy [`compose.yaml`](compose.yaml) into an empty directory and create a `.env` next to it:

```ini
APP_URL=https://status.example.com
APP_PORT=8000
APP_KEY=           # docker run --rm ghcr.io/uppybase/uppybase key:generate --show
POSTGRES_PASSWORD= # a long random string of letters and digits
```

Then run `docker compose up -d`. To build the image yourself, run `docker build -t uppybase:local .` in a checkout and add `UPPYBASE_IMAGE=uppybase:local` to `.env`.

### Configuration

Every variable in `.env` is passed to the app, so the settings in [`.env.example`](.env.example), such as mail and SMS credentials, work there too. Apply changes with `docker compose up -d`.

| Variable | Purpose |
| --- | --- |
| `APP_URL` | The public URL people use to reach uppybase. |
| `APP_PORT` | The host port the web interface is published on. |
| `APP_KEY` | Encrypts cookies and stored notification-channel secrets. Never change it on an existing install. |
| `POSTGRES_PASSWORD` | The database password. Set once; the database keeps the first value. |
| `UPPYBASE_IMAGE` | The image to run (default `ghcr.io/uppybase/uppybase:latest`). |

The database, Redis and driver settings are fixed in `compose.yaml`. The app speaks plain HTTP: put a reverse proxy such as Caddy or nginx in front of it for HTTPS. Then set `TRUSTED_PROXIES` in `.env` to the proxy's address or network (for example `172.16.0.0/12` for a proxy on the same Docker host, or `*` if the proxy overwrites `X-Forwarded-For`), so the app sees the real client address and generates `https://` links.

Ping monitors use unprivileged ICMP sockets, so the containers run with every Linux capability dropped. `compose.yaml` sets `net.ipv4.ping_group_range` for this.

### Custom status page domains

A status page can have its own domain, such as `status.acme.com`, set in its form. That domain then shows the page at `/` and nothing else: the dashboard, login and API are not reachable on it. `/status/<address>` on your main URL keeps working.

1. **DNS**: add a `CNAME` record for the domain pointing to the host in `APP_URL`, or an `A`/`AAAA` record with your server's IP address.
2. **Reverse proxy and HTTPS**: uppybase doesn't issue certificates, so the proxy in front of it must answer for the domain. With [Caddy](https://caddyserver.com), list it next to your main URL and Caddy fetches the certificates itself:

    ```caddy
    uptime.example.com, status.acme.com {
        reverse_proxy localhost:8000
    }
    ```

    Caddy passes the original `Host` along, which is how uppybase tells the domains apart. Set `TRUSTED_PROXIES` as described above so it also knows the visit used HTTPS.

No extra environment variables are needed. In production uppybase answers only the host in `APP_URL`, its subdomains and the custom domains of status pages, and rejects other hosts with `400 Bad Request`. A domain whose page is unpublished answers `404`. Don't set `SESSION_DOMAIN` to a parent domain that a custom domain shares.

### Upgrading

Re-run the install command, or from the install directory:

```shell
docker compose pull
docker compose up -d
```

Migrations run automatically on start.

Every release is published as `ghcr.io/uppybase/uppybase:<version>`, such as `:1.2.3`, with `:1.2` following the newest patch release and `:latest` the newest release. To stay on one version, set it in `.env` and run `docker compose up -d`:

```ini
UPPYBASE_IMAGE=ghcr.io/uppybase/uppybase:1.2.3
```

Going back to an older version works the same way, as long as the newer one didn't change the database: migrations only run forward, so restore a [backup](#backups) from before the upgrade otherwise.

### Running without Docker

Each [release](https://github.com/uppybase/uppybase/releases) also has Linux builds for x86_64 and aarch64, with a `checksums.txt` to verify them. An archive holds the `uppybase` binary and the `public/`, `resources/views/` and `storage/` directories it reads, so start it from the extracted directory. You bring PostgreSQL, Redis if your `.env` uses it for the queue, cache or sessions, a `.env` based on the included `.env.example`, and a process manager such as systemd that keeps three processes running: `./uppybase`, `./uppybase queue:work` and `./uppybase schedule:work`. Run `./uppybase migrate --force` on every upgrade before starting them.

### Releasing

Set the new version in `Cargo.toml`, run `cargo check` so `Cargo.lock` follows, commit, and push a tag with the same number:

```shell
git tag v1.2.3
git push origin v1.2.3
```

The [release workflow](.github/workflows/release.yml) builds the image for amd64 and arm64, publishes it, and creates the GitHub release with the Linux builds and generated notes. A tag with a suffix, such as `v1.3.0-rc.1`, becomes a pre-release and leaves `:latest` alone.

### Backups

All data lives in PostgreSQL, in the `uppybase_postgres` volume. Dump it from the install directory:

```shell
docker compose exec -T postgres pg_dump -U uppybase -Fc uppybase > uppybase.dump
```

Restore into a running stack with:

```shell
docker compose exec -T postgres pg_restore -U uppybase -d uppybase --clean --if-exists < uppybase.dump
```

Keep `.env` with your backups: without its `APP_KEY`, encrypted values in the dump cannot be read.

### REST API

Everything an admin sets up can also be scripted through the REST API at `/api/v1`, with a key from **Settings → API keys**. Its reference is linked from that page; the OpenAPI 3.1 document is [`resources/openapi.json`](resources/openapi.json), also served at `/api/v1/openapi.json`.

## Code of Conduct

In order to ensure that the Laravel community is welcoming to all, please review and abide by the [Code of Conduct](https://laravel.com/docs/contributions#code-of-conduct).

## Security Vulnerabilities

If you discover a security vulnerability within Laravel, please send an e-mail to Taylor Otwell via [taylor@laravel.com](mailto:taylor@laravel.com). All security vulnerabilities will be promptly addressed.

## License

Laravel for Rust is open-sourced software licensed under the [MIT license](https://opensource.org/licenses/MIT).
