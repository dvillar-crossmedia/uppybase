#!/usr/bin/env bash
# shellcheck source=common.sh
source "$(dirname -- "$0")/common.sh"
require_env
require_dns_credentials
private_log
run_compose --profile tools run --rm --no-deps --entrypoint /bin/sh certbot -c \
  'test -s /etc/letsencrypt/live/ssl-monitoring.cross-media.es/fullchain.pem'
say 'Iniciando PostgreSQL y Redis.'
run_compose up -d postgres redis
wait_database
users="$(compose exec -T postgres psql -U uppybase -d uppybase -Atc 'SELECT count(*) FROM users' 2>/dev/null)"
[ "$users" -gt 0 ] || die 'Falta el administrador inicial. Ejecuta scripts/deploy.sh desde una terminal interactiva.'
say 'Iniciando aplicación, comprobaciones y HTTPS.'
run_compose up -d app worker scheduler
run_compose up -d --force-recreate nginx
run_compose up -d certbot-renew
wait_https
say 'Disponible: https://ssl-monitoring.cross-media.es:8501'
