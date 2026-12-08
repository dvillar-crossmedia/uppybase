#!/usr/bin/env bash
set -euo pipefail
DEPLOY_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
CODE_DIR="$(cd -- "$DEPLOY_DIR/.." && pwd)"
PERSIST_DIR="${UPTIME_STATE_DIR:-/storage/crossmedia/uptime}"
[[ "$PERSIST_DIR" = /* ]] || { printf 'UPTIME_STATE_DIR debe ser una ruta absoluta.\n' >&2; exit 1; }
case "$PERSIST_DIR/" in "$CODE_DIR/"*) printf 'Los datos deben estar fuera del código.\n' >&2; exit 1;; esac
export UPTIME_STATE_DIR="$PERSIST_DIR"
STATE_DIR="$PERSIST_DIR"
ENV_FILE="$PERSIST_DIR/.env"
COMPOSE_FILE="$DEPLOY_DIR/compose.yaml"
LEGACY_DEPLOYMENT=no
if [ -f "$DEPLOY_DIR/.env" ] && { [ ! -f "$ENV_FILE" ] || [ -f "$PERSIST_DIR/.migration-in-progress" ] || [ -f "$PERSIST_DIR/.migration-failed" ]; }; then
    LEGACY_DEPLOYMENT=yes
    STATE_DIR="$DEPLOY_DIR/state"
    ENV_FILE="$DEPLOY_DIR/.env"
    COMPOSE_FILE="$DEPLOY_DIR/compose.legacy.yaml"
fi
export UPTIME_LEGACY_ENV_FILE="$ENV_FILE" UPTIME_LEGACY_STATE_DIR="$STATE_DIR"
cd "$DEPLOY_DIR"
umask 077
die() { printf 'ERROR: %s\n' "$*" >&2; exit 1; }
say() { printf '\n%s\n' "$*"; }
compose() { podman compose --env-file "$ENV_FILE" -f "$COMPOSE_FILE" "$@"; }
value() { sed -n "s/^$1=//p" "$ENV_FILE" | tail -n 1; }
valid_domain() { [[ "$1" =~ ^([A-Za-z0-9]([A-Za-z0-9-]*[A-Za-z0-9])?\.)+[A-Za-z]{2,63}$ ]]; }
app_domain() {
    local url domain
    url="$(value APP_URL)"
    domain="${url#https://}"
    domain="${domain%:8501}"
    valid_domain "$domain" && [ "$url" = "https://$domain:8501" ] || die 'APP_URL debe ser una URL HTTPS con dominio y puerto 8501.'
    printf '%s\n' "$domain"
}
check_certificate() {
    # shellcheck disable=SC2016
    run_compose --profile tools run --rm --no-deps --entrypoint /bin/sh certbot -c \
      'test -s "/etc/letsencrypt/live/$1/fullchain.pem" && test -s "/etc/letsencrypt/live/$1/privkey.pem"' sh "$1"
}
require_env() { [ -f "$ENV_FILE" ] || die 'Falta la configuración privada. Ejecuta scripts/configure.sh para una instalación nueva.'; }
require_dns_credentials() { [ -f "$STATE_DIR/secrets/digitalocean.ini" ] || die 'Ejecuta primero scripts/certificate.sh para preparar las credenciales y el certificado.'; }
prepare_app_storage() {
    [ "$LEGACY_DEPLOYMENT" = no ] || return 0
    [ ! -f "$PERSIST_DIR/.app-storage-ready" ] || return 0
    mkdir -p "$PERSIST_DIR/app-storage"
    [ -z "$(ls -A "$PERSIST_DIR/app-storage")" ] || die 'Hay datos de aplicación sin inicializar; revisa la migración antes de arrancar.'
    cp -a "$CODE_DIR/storage/." "$PERSIST_DIR/app-storage/"
    podman unshare chown -R 10001:0 "$PERSIST_DIR/app-storage"
    touch "$PERSIST_DIR/.app-storage-ready"
}
private_log() {
    mkdir -p "$STATE_DIR/logs"
    OPERATOR_LOG="$STATE_DIR/logs/$(date -u +%Y%m%dT%H%M%SZ)-$$.log"
    : > "$OPERATOR_LOG"
    chmod 600 "$OPERATOR_LOG"
}
run_compose() {
    compose "$@" >> "$OPERATOR_LOG" 2>&1 || die "La operación ha fallado. Revisa en privado $OPERATOR_LOG; puede contener secretos."
}
set_value() {
    local name="$1" replacement="$2" line
    local temporary
    temporary="$(mktemp "$(dirname -- "$ENV_FILE")/.env.XXXXXX")"
    while IFS= read -r line || [ -n "$line" ]; do
        case "$line" in "$name="*) ;; *) printf '%s\n' "$line";; esac
    done < "$ENV_FILE" > "$temporary"
    printf '%s=%s\n' "$name" "$replacement" >> "$temporary"
    chmod 600 "$temporary"
    mv "$temporary" "$ENV_FILE"
}
wait_database() {
    local attempt
    for ((attempt=1; attempt<=60; attempt++)); do
        if compose exec -T postgres pg_isready -U uppybase -d uppybase >/dev/null 2>&1 \
          && compose exec -T redis redis-cli ping 2>/dev/null | grep -qx PONG; then
            return 0
        fi
        sleep 2
    done
    die 'PostgreSQL o Redis no están listos; revisa scripts/status.sh.'
}
wait_https() {
    local attempt domain
    domain="$(app_domain)"
    for ((attempt=1; attempt<=60; attempt++)); do
        if curl --silent --fail --resolve "$domain:8501:127.0.0.1" \
          "https://$domain:8501/up" >/dev/null; then
            return 0
        fi
        sleep 2
    done
    die 'HTTPS no responde correctamente; revisa scripts/status.sh.'
}
