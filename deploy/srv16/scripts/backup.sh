#!/usr/bin/env bash
# shellcheck source=common.sh
source "$(dirname -- "$0")/common.sh"
require_env
mkdir -p state/backups
chmod 700 state/backups
stamp="$(date -u +%Y%m%dT%H%M%SZ)-$$"
partial="state/backups/$stamp.dump.partial"
trap 'rm -f -- "$partial"' EXIT
say 'Guardando copia de PostgreSQL y configuración privada.'
compose exec -T postgres pg_dump -U uppybase -d uppybase -Fc > "$partial"
[ -s "$partial" ] || die 'El dump está vacío.'
mv "$partial" "state/backups/$stamp.dump"
cp .env "state/backups/$stamp.env"
chmod 600 "state/backups/$stamp.dump" "state/backups/$stamp.env"
say "Copia local: state/backups/$stamp.dump y .env asociado. Conserva ambos cifrados fuera del servidor."
