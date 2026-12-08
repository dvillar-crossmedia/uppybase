#!/usr/bin/env bash
# shellcheck source=common.sh
source "$(dirname -- "$0")/common.sh"
mode="${1:---check}"
[ "$#" -le 1 ] || die 'Uso: scripts/migrate-storage.sh [--check|--apply]'
case "$mode" in --check|--apply) ;; *) die 'Uso: scripts/migrate-storage.sh [--check|--apply]';; esac
[ "$(id -un)" = crossmedia ] || die 'Ejecuta la migración como crossmedia, sin sudo.'
[ "$LEGACY_DEPLOYMENT" = yes ] || die 'No se ha detectado una instalación antigua pendiente de migrar.'
require_env
require_dns_credentials
app_domain >/dev/null
for tool in podman cp diff cmp find; do command -v "$tool" >/dev/null || die "Falta $tool"; done
old_env="$ENV_FILE"
old_state="$STATE_DIR"
roles=(postgres redis storage letsencrypt acme-work acme-logs reload)
targets=(postgres redis app-storage letsencrypt certbot/work certbot/logs certbot/reload)
sources=()
legacy_compose() {
    UPTIME_LEGACY_ENV_FILE="$old_env" UPTIME_LEGACY_STATE_DIR="$old_state" \
      podman compose --env-file "$old_env" -f "$DEPLOY_DIR/compose.legacy.yaml" "$@"
}
podman image exists "$(value UPPYBASE_IMAGE)" || die 'Falta la imagen del fork ya desplegado. No se reconstruye durante esta migración.'
legacy_compose --profile tools config >/dev/null 2>&1 || die 'La configuración de origen no valida.'
[ ! -e "$PERSIST_DIR/.env" ] || die 'El destino ya contiene .env. Revisar la migración anterior antes de reintentar.'
say "Origen privado: $old_env y $old_state"
say "Destino persistente: $PERSIST_DIR"
df -h "$(dirname -- "$PERSIST_DIR")"
for index in "${!roles[@]}"; do
    name="crossmedia-ssl-monitoring_${roles[$index]}"
    mount="$(podman volume inspect --format '{{.Mountpoint}}' "$name")" || die "No se puede localizar $name."
    [ -d "$mount" ] || die "No se puede acceder a $name."
    sources+=("$mount")
    target="$PERSIST_DIR/${targets[$index]}"
    [ ! -L "$target" ] || die "El destino es un enlace: $target"
    [ ! -e "$target" ] || [ -d "$target" ] || die "El destino no es un directorio: $target"
    [ ! -e "$old_state/${targets[$index]}" ] || die "Hay datos no previstos en $old_state/${targets[$index]}. Revisar antes de migrar."
    if [ -d "$target" ] && [ -n "$(podman unshare find "$target" -mindepth 1 -print -quit)" ]; then
        die "El destino ya contiene datos: $target"
    fi
    say "$name → $target"
    podman unshare du -sh "$mount"
done
[ "$mode" = --apply ] || { say 'Comprobación terminada. No se han detenido servicios ni copiado datos.'; exit 0; }
mkdir -p "$PERSIST_DIR"/{logs/containers,migrations}
chmod 700 "$PERSIST_DIR" "$PERSIST_DIR/logs" "$PERSIST_DIR/migrations"
STATE_DIR="$PERSIST_DIR"
private_log
archive="$PERSIST_DIR/migrations/$(date -u +%Y%m%dT%H%M%SZ)-$$"
mkdir -m 700 "$archive"
cp "$old_env" "$archive/uppybase.env"
touch "$PERSIST_DIR/.migration-in-progress"
committed=no
rollback() {
    local result=$?
    trap - EXIT
    if [ "$result" -ne 0 ] && [ "$committed" = no ]; then
        set +e
        touch "$PERSIST_DIR/.migration-failed"
        say 'La migración ha fallado. Conservando los volúmenes originales e intentando reactivar la instalación anterior.'
        if [ -f "$PERSIST_DIR/.env" ]; then
            podman compose --env-file "$PERSIST_DIR/.env" -f "$DEPLOY_DIR/compose.yaml" stop >> "$OPERATOR_LOG" 2>&1
        fi
        if legacy_compose up -d --no-build --force-recreate postgres redis app worker scheduler nginx certbot-renew >> "$OPERATOR_LOG" 2>&1; then
            say 'Instalación anterior reactivada. Revisa el estado antes de continuar.'
        else
            say "La recuperación requiere revisión. Registro privado: $OPERATOR_LOG"
        fi
        say "Registro privado de la migración: $OPERATOR_LOG"
    fi
    exit "$result"
}
trap rollback EXIT
say 'Deteniendo los procesos de este proyecto para hacer una copia coherente.'
legacy_compose stop nginx app worker scheduler certbot-renew >> "$OPERATOR_LOG" 2>&1
counts_sql="SELECT 'monitors:' || count(*) FROM monitors UNION ALL SELECT 'channels:' || count(*) FROM notification_channels UNION ALL SELECT 'users:' || count(*) FROM users ORDER BY 1"
legacy_compose exec -T postgres psql -U uppybase -d uppybase -Atc "$counts_sql" > "$archive/counts-before.txt"
legacy_compose exec -T postgres pg_dump -U uppybase -d uppybase -Fc > "$archive/uppybase.dump"
[ -s "$archive/uppybase.dump" ] || die 'La copia de seguridad previa está vacía.'
legacy_compose exec -T postgres pg_restore --list < "$archive/uppybase.dump" > "$archive/uppybase.catalog"
legacy_compose stop postgres redis >> "$OPERATOR_LOG" 2>&1
legacy_compose logs > "$archive/containers.log" 2>> "$OPERATOR_LOG"
for index in "${!roles[@]}"; do
    target="$PERSIST_DIR/${targets[$index]}"
    say "Copiando y comprobando ${roles[$index]}..."
    mkdir -p "$target"
    podman unshare cp -a -- "${sources[$index]}/." "$target/" >> "$OPERATOR_LOG" 2>&1
    podman unshare diff -qr -- "${sources[$index]}" "$target" >> "$OPERATOR_LOG" 2>&1
done
cp "$old_env" "$PERSIST_DIR/.env"
chmod 600 "$PERSIST_DIR/.env"
if [ -d "$old_state" ]; then cp -a "$old_state/." "$PERSIST_DIR/"; fi
touch "$PERSIST_DIR/.app-storage-ready"
ENV_FILE="$PERSIST_DIR/.env"
COMPOSE_FILE="$DEPLOY_DIR/compose.yaml"
LEGACY_DEPLOYMENT=no
say 'Arrancando con los datos persistentes en el destino nuevo.'
run_compose up -d --no-build --force-recreate postgres redis
wait_database
run_compose up -d --no-build --force-recreate --no-deps app worker scheduler
run_compose up -d --no-build --force-recreate --no-deps nginx certbot-renew
wait_https
compose exec -T postgres psql -U uppybase -d uppybase -Atc "$counts_sql" > "$archive/counts-after.txt"
cmp "$archive/counts-before.txt" "$archive/counts-after.txt" || die 'No coinciden los registros restaurados.'
cmp "$old_env" "$ENV_FILE" || die 'La configuración privada no coincide.'
committed=yes
rm -f "$PERSIST_DIR/.migration-in-progress" "$PERSIST_DIR/.migration-failed"
mkdir -m 700 "$archive/legacy-code"
mv "$old_env" "$archive/legacy-code/.env"
if [ -d "$old_state" ]; then mv "$old_state" "$archive/legacy-code/state"; fi
say "Migración comprobada. Datos, configuración, copias y certificados: $PERSIST_DIR"
say 'Los volúmenes originales se conservan temporalmente para recuperación. No se ha eliminado ninguno.'
say 'Comprueba el login, los monitores y Slack antes de retirar esos volúmenes o renombrar el código.'
