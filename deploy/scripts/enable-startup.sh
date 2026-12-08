#!/usr/bin/env bash
# shellcheck source=common.sh
source "$(dirname -- "$0")/common.sh"
require_env
[[ "$DEPLOY_DIR" != *[[:space:]%]* ]] || die 'Usa una ruta de servidor sin espacios ni %.'
command -v systemctl >/dev/null || die 'No está disponible systemd.'
linger="$(loginctl show-user "$(id -un)" -p Linger --value 2>/dev/null || true)"
[ "$linger" = yes ] || die "Un administrador debe ejecutar primero: loginctl enable-linger $(id -un)"
unit_dir="${XDG_CONFIG_HOME:-$HOME/.config}/systemd/user"
mkdir -p "$unit_dir"
cat > "$unit_dir/crossmedia-ssl-monitoring.service" <<EOF
[Unit]
Description=Crossmedia SSL Monitoring (Podman Compose)
After=network-online.target
Wants=network-online.target

[Service]
Type=oneshot
RemainAfterExit=yes
WorkingDirectory=$DEPLOY_DIR
ExecStart=$DEPLOY_DIR/scripts/start.sh
Environment=UPTIME_STATE_DIR=$PERSIST_DIR
ExecStop=$DEPLOY_DIR/scripts/compose.sh stop
TimeoutStartSec=600
TimeoutStopSec=180

[Install]
WantedBy=default.target
EOF
systemctl --user daemon-reload
systemctl --user enable crossmedia-ssl-monitoring.service
say 'Arranque automático habilitado para el próximo inicio. No se han reiniciado servicios.'
