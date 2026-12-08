#!/usr/bin/env bash
# shellcheck source=common.sh
source "$(dirname -- "$0")/common.sh"
require_env
[ "$#" -eq 1 ] || die 'Uso: scripts/restore.sh /ruta/copia.dump'
dump="$1"
[ -r "$dump" ] && [ -s "$dump" ] || die 'No se puede leer el dump.'
saved_env="${dump%.dump}.env"
[ -r "$saved_env" ] || die 'Se requiere el .env asociado junto al dump.'
saved_key="$(sed -n 's/^APP_KEY=//p' "$saved_env" | tail -n 1)"
[ -n "$saved_key" ] && [ "$saved_key" = "$(value APP_KEY)" ] || die 'APP_KEY no coincide. Recupera la configuración original antes de restaurar.'
read -r -p 'Esta operación reemplaza la base de este proyecto. Escribe RESTAURAR para continuar: ' confirmation
[ "$confirmation" = RESTAURAR ] || die 'Restauración cancelada.'
private_log
run_compose stop nginx app worker scheduler
run_compose up -d postgres redis
wait_database
compose exec -T postgres pg_restore -U uppybase -d uppybase --clean --if-exists --exit-on-error \
  < "$dump" >> "$OPERATOR_LOG" 2>&1 || die "Restauración incompleta. Los procesos siguen detenidos. Revisa $OPERATOR_LOG"
say 'Base restaurada. Comprueba los canales y evita alertas duplicadas antes de reiniciar.'
say 'Para arrancar cuando hayas revisado la configuración: scripts/start.sh'
