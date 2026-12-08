#!/bin/sh
set -eu
nginx -t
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
