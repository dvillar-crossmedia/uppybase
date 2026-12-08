#!/usr/bin/env bash
# shellcheck source=common.sh
source "$(dirname -- "$0")/common.sh"
require_env
mkdir -p "$STATE_DIR/backups"
chmod 700 "$STATE_DIR/backups"
stamp="$(date -u +%Y%m%dT%H%M%SZ)-$$"
partial="$STATE_DIR/backups/$stamp.dump.partial"
trap 'rm -f -- "$partial"' EXIT
say 'Guardando copia de PostgreSQL y configuración privada.'
compose exec -T postgres pg_dump -U uppybase -d uppybase -Fc > "$partial"
[ -s "$partial" ] || die 'El dump está vacío.'
mv "$partial" "$STATE_DIR/backups/$stamp.dump"
cp "$ENV_FILE" "$STATE_DIR/backups/$stamp.env"
chmod 600 "$STATE_DIR/backups/$stamp.dump" "$STATE_DIR/backups/$stamp.env"
say "Copia local: $STATE_DIR/backups/$stamp.dump y .env asociado. Conserva ambos cifrados fuera del servidor."
