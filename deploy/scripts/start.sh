#!/usr/bin/env bash
# shellcheck source=common.sh
source "$(dirname -- "$0")/common.sh"
require_env
require_dns_credentials
prepare_app_storage
private_log
check_certificate "$(app_domain)"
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
say "Disponible: $(value APP_URL)"
