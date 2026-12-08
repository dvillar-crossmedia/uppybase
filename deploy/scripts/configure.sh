#!/usr/bin/env bash
# shellcheck source=common.sh
source "$(dirname -- "$0")/common.sh"
if [ -e .env ]; then
    die '.env ya existe: se conserva intacto. No regeneres APP_KEY ni la contraseña de PostgreSQL.'
fi
for command in base64 dd od tr; do command -v "$command" >/dev/null || die "Falta $command"; done
mkdir -p state/secrets state/logs state/backups
chmod 700 state state/secrets state/logs state/backups
cp .env.example .env
chmod 600 .env
set_value APP_KEY "base64:$(dd if=/dev/urandom bs=32 count=1 2>/dev/null | base64 | tr -d '\n')"
set_value POSTGRES_PASSWORD "$(od -An -N32 -tx1 /dev/urandom | tr -d ' \n')"
say 'Configuración privada creada. Keycloak permanece desactivado hasta crear el administrador local y el cliente.'
say 'URL: https://ssl-monitoring.cross-media.es:8501'
