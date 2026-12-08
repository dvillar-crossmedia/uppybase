#!/usr/bin/env bash
# shellcheck source=common.sh
source "$(dirname -- "$0")/common.sh"
require_env
set_value KEYCLOAK_ENABLED false
private_log
run_compose up -d app worker scheduler
run_compose up -d --force-recreate nginx
wait_https
say 'Keycloak desactivado; utiliza la cuenta local de emergencia.'
