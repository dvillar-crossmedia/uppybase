#!/bin/sh
set -eu
case "${APP_URL:-}" in
    https://*:8501) APP_DOMAIN="${APP_URL#https://}"; APP_DOMAIN="${APP_DOMAIN%:8501}" ;;
    *) echo 'APP_URL must be an HTTPS domain on port 8501.' >&2; exit 1 ;;
esac
case "$APP_DOMAIN" in
    ''|*[!A-Za-z0-9.-]*|.*|*..*|*.) echo 'APP_URL contains an invalid domain.' >&2; exit 1 ;;
esac
export APP_DOMAIN
# shellcheck disable=SC2016
envsubst '${APP_DOMAIN}' < /etc/nginx/templates/default.conf.template > /etc/nginx/conf.d/default.conf
nginx -t
[ "${1:-}" != --check ] || exit 0
(
    while sleep 30; do
        if [ -f /reload/required ]; then
            if nginx -t && nginx -s reload; then
                rm -f /reload/required
            fi
        fi
    done
) &
exec nginx -g 'daemon off;'
