#!/usr/bin/env bash
# shellcheck source=common.sh
source "$(dirname -- "$0")/common.sh"
require_env
require_dns_credentials
[ "$#" -eq 1 ] || die 'Uso: scripts/switch-domain.sh DOMINIO'
valid_domain "$1" || die 'Dominio no válido.'
current_url="$(value APP_URL)"
app_domain >/dev/null
target="$1"
new_url="https://$target:8501"
[ "$new_url" != "$current_url" ] || die 'Ese dominio ya está configurado.'
private_log
say 'Comprobando el certificado y Nginx antes de cambiar la URL.'
check_certificate "$target"
run_compose run --rm --no-deps -e "APP_URL=$new_url" --entrypoint /bin/sh nginx /opt/run.sh --check
mkdir -p "$STATE_DIR/domain-changes"
chmod 700 "$STATE_DIR/domain-changes"
backup="$STATE_DIR/domain-changes/$(date -u +%Y%m%dT%H%M%SZ)-$$.env"
cp "$ENV_FILE" "$backup"
chmod 600 "$backup"
switched=no
rollback() {
    local result=$?
    trap - EXIT
    if [ "$result" -ne 0 ] && [ "$switched" = yes ]; then
        set +e
        say "El cambio ha fallado. Restaurando $current_url."
        if cp "$backup" "$ENV_FILE" \
          && compose up -d app worker scheduler >> "$OPERATOR_LOG" 2>&1 \
          && compose up -d --force-recreate nginx >> "$OPERATOR_LOG" 2>&1; then
            say "Configuración anterior restaurada. Comprueba el acceso en $current_url."
        else
            say "La recuperación requiere revisión. Copia privada: $backup; registro: $OPERATOR_LOG."
        fi
    fi
    exit "$result"
}
trap rollback EXIT
switched=yes
set_value APP_URL "$new_url"
say "Aplicando $new_url con la imagen existente."
run_compose up -d app worker scheduler
run_compose up -d --force-recreate nginx
wait_https
switched=no
say "Disponible: $new_url"
say "Copia privada de configuración anterior: $backup"
say 'Comprueba el login local y Keycloak y actualiza el host del monitor TLS del propio sistema.'
