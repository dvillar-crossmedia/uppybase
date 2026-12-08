#!/usr/bin/env bash
# shellcheck source=common.sh
source "$(dirname -- "$0")/common.sh"
case "${1:-}" in
    '') [ "$#" -eq 0 ] || die 'Uso: scripts/deploy.sh [--skip-build]' ;;
    --skip-build) [ "$#" -eq 1 ] || die 'Uso: scripts/deploy.sh [--skip-build]' ;;
    *) die 'Uso: scripts/deploy.sh [--skip-build]' ;;
esac
"$DEPLOY_DIR/scripts/preflight.sh"
require_dns_credentials
private_log
if [ "${1:-}" = --skip-build ]; then
    image="$(value UPPYBASE_IMAGE)"
    [ -n "$image" ] || die 'Falta UPPYBASE_IMAGE en .env.'
    podman image exists "$image" || die 'No existe la imagen local. Ejecuta el despliegue sin --skip-build.'
    say 'Reutilizando la imagen local ya construida.'
else
    say 'Construyendo la imagen del fork. La primera compilación puede tardar varios minutos.'
    run_compose build app
fi
run_compose --profile tools run --rm --no-deps --entrypoint /bin/sh certbot -c \
  'test -s /etc/letsencrypt/live/ssl-monitoring.cross-media.es/fullchain.pem'
say 'Deteniendo únicamente los servicios de este proyecto antes de migrar.'
run_compose stop nginx app worker scheduler
run_compose up -d postgres redis
wait_database
has_schema="$(compose exec -T postgres psql -U uppybase -d uppybase -Atc "SELECT to_regclass('public.users') IS NOT NULL" 2>/dev/null)"
if [ "$has_schema" = t ]; then
    "$DEPLOY_DIR/scripts/backup.sh"
fi
say 'Aplicando migraciones con la imagen del fork.'
run_compose --profile tools run --rm --no-deps migrate
users="$(compose exec -T postgres psql -U uppybase -d uppybase -Atc 'SELECT count(*) FROM users' 2>/dev/null)"
if [ "$users" = 0 ]; then
    say 'Crea el administrador local antes de publicar la interfaz. Usa un correo distinto al de tu cuenta Keycloak.'
    compose --profile tools run --rm --no-deps app setup:admin
fi
"$DEPLOY_DIR/scripts/start.sh"
git -C .. rev-parse HEAD > state/deployed-source
say 'Despliegue terminado. Verifica los servicios con scripts/status.sh.'
