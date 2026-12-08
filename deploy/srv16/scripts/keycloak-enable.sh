#!/usr/bin/env bash
# shellcheck source=common.sh
source "$(dirname -- "$0")/common.sh"
require_env
read -r -p 'Grupo administrador [/ssl-monitoring-admins]: ' admin_group
admin_group="${admin_group:-/ssl-monitoring-admins}"
read -r -p 'Grupo de consulta [/ssl-monitoring-viewers]: ' viewer_group
viewer_group="${viewer_group:-/ssl-monitoring-viewers}"
[[ "$admin_group" =~ ^/[A-Za-z0-9/_-]+$ && "$viewer_group" =~ ^/[A-Za-z0-9/_-]+$ ]] || die 'Usa las rutas completas de grupos de Keycloak.'
[ "$admin_group" != "$viewer_group" ] || die 'Los grupos deben ser distintos.'
read -r -s -p 'Client secret de ssl-monitoring (no se mostrará): ' client_secret
printf '\n'
[ -n "$client_secret" ] && [[ "$client_secret" =~ ^[A-Za-z0-9._~-]+$ ]] || die 'Se requiere un secreto alfanumérico de Keycloak sin espacios.'
set_value KEYCLOAK_ADMIN_GROUP "$admin_group"
set_value KEYCLOAK_VIEWER_GROUP "$viewer_group"
set_value KEYCLOAK_CLIENT_SECRET "$client_secret"
unset client_secret
set_value KEYCLOAK_ENABLED true
say 'Keycloak configurado. Recreando únicamente los procesos de Uppybase.'
private_log
run_compose up -d app worker scheduler
run_compose up -d --force-recreate nginx
wait_https
say 'Prueba el botón Continue with Keycloak en una ventana privada y conserva abierta la sesión local de emergencia.'
