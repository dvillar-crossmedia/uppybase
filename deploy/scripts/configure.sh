#!/usr/bin/env bash
# shellcheck source=common.sh
source "$(dirname -- "$0")/common.sh"
if [ -e "$ENV_FILE" ]; then
    die '.env ya existe: se conserva intacto. No regeneres APP_KEY ni la contraseña de PostgreSQL.'
fi
for command in base64 dd od tr; do command -v "$command" >/dev/null || die "Falta $command"; done
mkdir -p "$STATE_DIR"/{secrets,logs,logs/containers,backups,postgres,redis,app-storage,letsencrypt,certbot/work,certbot/logs,certbot/reload}
chmod 700 "$STATE_DIR" "$STATE_DIR/secrets" "$STATE_DIR/logs" "$STATE_DIR/backups"
cp "$DEPLOY_DIR/.env.example" "$ENV_FILE"
chmod 600 "$ENV_FILE"
set_value APP_KEY "base64:$(dd if=/dev/urandom bs=32 count=1 2>/dev/null | base64 | tr -d '\n')"
set_value POSTGRES_PASSWORD "$(od -An -N32 -tx1 /dev/urandom | tr -d ' \n')"
say 'Configuración privada creada. Keycloak permanece desactivado hasta crear el administrador local y el cliente.'
say "URL: $(value APP_URL)"
