#!/bin/sh
# Installs uppybase with Docker Compose:
#
#   curl -fsSL https://raw.githubusercontent.com/uppybase/uppybase/main/install.sh | sh
#
# Settings (all optional, as environment variables):
#   UPPYBASE_DIR     where to install                 (default: $HOME/uppybase)
#   UPPYBASE_PORT    host port for the web interface  (default: 8000)
#   UPPYBASE_URL     public URL people open           (default: http://localhost:<port>)
#   UPPYBASE_IMAGE   Docker image to run              (default: ghcr.io/uppybase/uppybase:latest)
#   UPPYBASE_SOURCE  path to a uppybase checkout: build the image from it instead of pulling
#
# Safe to re-run: an existing .env is never overwritten, so re-running upgrades the stack.

set -eu

REPOSITORY_RAW_URL="${UPPYBASE_REPOSITORY_RAW_URL:-https://raw.githubusercontent.com/uppybase/uppybase/main}"
INSTALL_DIR="${UPPYBASE_DIR:-$HOME/uppybase}"
SOURCE="${UPPYBASE_SOURCE:-}"

say() { printf '\033[1m==>\033[0m %s\n' "$*"; }
fail() { printf '\033[31mError:\033[0m %s\n' "$*" >&2; exit 1; }

# Prompts read from the terminal because stdin is this script when piped from curl.
ask() {
    if [ -r /dev/tty ] && [ -w /dev/tty ]; then
        printf '%s [%s]: ' "$1" "$2" >/dev/tty
        read -r answer </dev/tty || answer=""
        printf '%s\n' "${answer:-$2}"
    else
        printf '%s\n' "$2"
    fi
}

random_hex() {
    od -An -N"$1" -tx1 /dev/urandom | tr -d ' \n'
}

env_value() {
    sed -n "s/^$1=//p" "$INSTALL_DIR/.env" | tail -n 1 | sed 's/^"\(.*\)"$/\1/'
}

command -v docker >/dev/null 2>&1 || fail "Docker is not installed. See https://docs.docker.com/engine/install/"
docker compose version >/dev/null 2>&1 || fail "Docker Compose v2 is not available (the 'docker compose' command). See https://docs.docker.com/compose/install/"
docker info >/dev/null 2>&1 || fail "Cannot talk to the Docker daemon. Is it running, and may this user use it (try sudo, or add the user to the docker group)?"
command -v curl >/dev/null 2>&1 || fail "curl is required."

mkdir -p "$INSTALL_DIR"
cd "$INSTALL_DIR"
say "Installing uppybase in $INSTALL_DIR"

if [ -n "$SOURCE" ]; then
    [ -f "$SOURCE/compose.yaml" ] || fail "UPPYBASE_SOURCE=$SOURCE is not a uppybase checkout."
    cp "$SOURCE/compose.yaml" compose.yaml.new
else
    curl -fsSL "$REPOSITORY_RAW_URL/compose.yaml" -o compose.yaml.new || fail "Could not download compose.yaml."
fi
if [ -f compose.yaml ] && ! cmp -s compose.yaml compose.yaml.new; then
    cp compose.yaml compose.yaml.bak
    say "Updated compose.yaml (previous version saved as compose.yaml.bak)"
fi
mv compose.yaml.new compose.yaml

if [ -f .env ]; then
    say "Keeping the existing .env"
    IMAGE="$(env_value UPPYBASE_IMAGE)"
else
    IMAGE="${UPPYBASE_IMAGE:-}"
fi
if [ -z "$IMAGE" ]; then
    if [ -n "$SOURCE" ]; then IMAGE="uppybase:local"; else IMAGE="ghcr.io/uppybase/uppybase:latest"; fi
fi

if [ -n "$SOURCE" ]; then
    say "Building $IMAGE from $SOURCE (the first build takes a while)"
    docker build -t "$IMAGE" "$SOURCE"
else
    say "Pulling $IMAGE"
    docker pull "$IMAGE"
fi

if [ ! -f .env ]; then
    PORT="${UPPYBASE_PORT:-$(ask 'Port for the web interface' 8000)}"
    case "$PORT" in '' | *[!0-9]*) fail "Port must be a number, got '$PORT'." ;; esac
    URL="${UPPYBASE_URL:-$(ask 'Public URL' "http://localhost:$PORT")}"
    URL="${URL%/}"

    APP_KEY="$(docker run --rm --entrypoint uppybase "$IMAGE" key:generate --show | tail -n 1 | tr -d '\r')"
    case "$APP_KEY" in base64:?*) ;; *) fail "Could not generate an application key." ;; esac

    umask 077
    cat >.env <<EOF
# uppybase settings. Apply changes with: docker compose up -d
APP_URL=$URL
APP_PORT=$PORT
APP_KEY=$APP_KEY
POSTGRES_PASSWORD=$(random_hex 24)
UPPYBASE_IMAGE=$IMAGE
EOF
    say "Wrote .env (keep it safe: it holds your encryption key and database password)"
fi

PORT="$(env_value APP_PORT)"
URL="$(env_value APP_URL)"

say "Starting uppybase"
docker compose up -d --remove-orphans

say "Waiting for uppybase to respond on port ${PORT:-8000}"
attempts=0
until curl -fsS -o /dev/null "http://127.0.0.1:${PORT:-8000}/up" 2>/dev/null; do
    attempts=$((attempts + 1))
    if [ "$attempts" -ge 90 ]; then
        docker compose ps
        docker compose logs --tail 50
        fail "uppybase did not come up. The logs above should say why; run 'docker compose logs' in $INSTALL_DIR for more."
    fi
    sleep 2
done

cat <<EOF

uppybase is running at $URL

  First time? Open $URL/setup to create your admin account.
  Opening it on another address, such as a server IP or a domain? Set APP_URL in
  $INSTALL_DIR/.env to that address and run: docker compose up -d

  Manage it from $INSTALL_DIR:
    docker compose logs -f     follow the logs
    docker compose down        stop it (your data stays in Docker volumes)
    re-run the install command to upgrade

EOF
