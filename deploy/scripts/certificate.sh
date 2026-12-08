#!/usr/bin/env bash
# shellcheck source=common.sh
source "$(dirname -- "$0")/common.sh"
require_env
mode="${1:-issue}"
[ "$#" -eq 0 ] || shift
case "$mode" in issue|renew|test-renewal) ;; *) die 'Uso: certificate.sh [issue [--domain DOMINIO]|renew|test-renewal]';; esac
domain="$(app_domain)"
if [ "$#" -gt 0 ]; then
    [ "$mode" = issue ] && [ "$#" -eq 2 ] && [ "$1" = --domain ] || die 'Solo issue admite --domain DOMINIO.'
    domain="$2"
fi
valid_domain "$domain" || die 'Dominio no válido.'
mkdir -p "$STATE_DIR/secrets"
chmod 700 "$STATE_DIR/secrets"
[ ! -d "$STATE_DIR/secrets/digitalocean.ini" ] || die 'digitalocean.ini debe ser un archivo privado, no un directorio.'
if [ ! -s "$STATE_DIR/secrets/digitalocean.ini" ]; then
    [ "$mode" = issue ] || die 'Falta el archivo privado digitalocean.ini.'
    read -r -s -p 'Token API de DigitalOcean (no se mostrará): ' token
    printf '\n'
    [ -n "$token" ] && [[ "$token" =~ ^[A-Za-z0-9_-]+$ ]] || die 'Token vacío o con formato no válido.'
    printf 'dns_digitalocean_token = %s\n' "$token" > "$STATE_DIR/secrets/digitalocean.ini"
    unset token
fi
chmod 600 "$STATE_DIR/secrets/digitalocean.ini"
private_log
if [ "$mode" = issue ]; then
    read -r -p 'Email para avisos de Lets Encrypt: ' email
    [[ "$email" =~ ^[^[:space:]@]+@[^[:space:]@]+\.[^[:space:]@]+$ ]] || die 'Email no válido.'
    say "Emitiendo certificado para $domain por DNS-01 con DigitalOcean."
    run_compose --profile tools run --rm --no-deps certbot certonly --non-interactive --agree-tos \
      --email "$email" --dns-digitalocean --dns-digitalocean-credentials /run/secrets/digitalocean.ini \
      --dns-digitalocean-propagation-seconds 60 --cert-name "$domain" \
      -d "$domain" --keep-until-expiring --deploy-hook 'touch /reload/required'
elif [ "$mode" = test-renewal ]; then
    run_compose --profile tools run --rm --no-deps certbot renew --dry-run --non-interactive
else
    run_compose --profile tools run --rm --no-deps certbot renew --non-interactive --deploy-hook 'touch /reload/required'
fi
say 'Operación de Certbot completada.'
