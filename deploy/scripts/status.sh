#!/usr/bin/env bash
# shellcheck source=common.sh
source "$(dirname -- "$0")/common.sh"
require_env
compose ps
domain="$(app_domain)"
curl --silent --show-error --fail --resolve "$domain:8501:127.0.0.1" \
  "https://$domain:8501/up" >/dev/null && say 'HTTPS local: correcto.'
say 'Comprueba también en la interfaz que worker y scheduler envían sus latidos y los monitores actualizan resultados.'
