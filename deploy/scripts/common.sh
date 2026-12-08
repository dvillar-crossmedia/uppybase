#!/usr/bin/env bash
set -euo pipefail
DEPLOY_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$DEPLOY_DIR"
umask 077
die() { printf 'ERROR: %s\n' "$*" >&2; exit 1; }
say() { printf '\n%s\n' "$*"; }
compose() { podman compose -f "$DEPLOY_DIR/compose.yaml" "$@"; }
value() { sed -n "s/^$1=//p" .env | tail -n 1; }
require_env() { [ -f .env ] || die 'Ejecuta primero scripts/configure.sh'; }
require_dns_credentials() { [ -f state/secrets/digitalocean.ini ] || die 'Ejecuta primero scripts/certificate.sh para preparar las credenciales y el certificado.'; }
private_log() {
    mkdir -p state/logs
    OPERATOR_LOG="$DEPLOY_DIR/state/logs/$(date -u +%Y%m%dT%H%M%SZ)-$$.log"
    : > "$OPERATOR_LOG"
    chmod 600 "$OPERATOR_LOG"
}
run_compose() {
    compose "$@" >> "$OPERATOR_LOG" 2>&1 || die "La operación ha fallado. Revisa en privado $OPERATOR_LOG; puede contener secretos."
}
set_value() {
    local name="$1" replacement="$2" line
    local temporary
    temporary="$(mktemp "$DEPLOY_DIR/.env.XXXXXX")"
    while IFS= read -r line || [ -n "$line" ]; do
        case "$line" in "$name="*) ;; *) printf '%s\n' "$line";; esac
    done < .env > "$temporary"
    printf '%s=%s\n' "$name" "$replacement" >> "$temporary"
    chmod 600 "$temporary"
    mv "$temporary" .env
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
    local attempt
    for ((attempt=1; attempt<=60; attempt++)); do
        if curl --silent --fail --resolve ssl-monitoring.cross-media.es:8501:127.0.0.1 \
          https://ssl-monitoring.cross-media.es:8501/up >/dev/null; then
            return 0
        fi
        sleep 2
    done
    die 'HTTPS no responde correctamente; revisa scripts/status.sh.'
}
