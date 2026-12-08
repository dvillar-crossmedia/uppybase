#!/usr/bin/env bash
set -euo pipefail
DEPLOY_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$DEPLOY_DIR"
umask 077
die() { printf 'ERROR: %s\n' "$*" >&2; exit 1; }
say() { printf '\n%s\n' "$*"; }
compose() { podman compose -f "$DEPLOY_DIR/compose.yaml" "$@"; }
value() { sed -n "s/^$1=//p" .env | tail -n 1; }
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
