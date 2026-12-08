#!/usr/bin/env bash
# shellcheck source=common.sh
source "$(dirname -- "$0")/common.sh"
require_env
compose "$@"
