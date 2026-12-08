#!/usr/bin/env bash
# shellcheck source=common.sh
source "$(dirname -- "$0")/common.sh"
require_env
[ "$(id -u)" -ne 0 ] || die 'Ejecuta como crossmedia sin sudo, para mantener el despliegue rootless.'
for command in podman curl ss; do command -v "$command" >/dev/null || die "Falta $command"; done
podman info >/dev/null 2>&1 || die 'Podman no está disponible para este usuario.'
compose version >/dev/null 2>&1 || die 'No está disponible podman compose.'
compose --profile tools config >/dev/null 2>&1 || die 'Compose no valida; comprueba .env y el proveedor.'
[ -n "$(value APP_KEY)" ] && [ -n "$(value POSTGRES_PASSWORD)" ] || die 'Faltan secretos de la instalación.'
[ "$(value APP_URL)" = 'https://ssl-monitoring.cross-media.es:8501' ] || die 'APP_URL debe coincidir con la URL acordada y el puerto 8501.'
if ss -H -ltn 'sport = :8501' | grep -q .; then
    own_id="$(compose ps -q nginx 2>/dev/null || true)"
    if [ -z "$own_id" ] || ! podman inspect --format '{{.State.Running}}' "$own_id" 2>/dev/null | grep -qx true; then
        die 'El puerto 8501 ya está ocupado por otro servicio.'
    fi
fi
say "Entorno: $(hostname) / usuario $(id -un)"
podman --version
say 'Comprobación correcta. No se han iniciado ni instalado servicios.'
df -h "$DEPLOY_DIR"
if command -v loginctl >/dev/null; then
    say "Linger del usuario: $(loginctl show-user "$(id -un)" -p Linger --value 2>/dev/null || true)"
fi
