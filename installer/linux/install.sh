#!/usr/bin/env bash
# Atalho no repositório — delega para installer/common/install.sh
exec "$(cd "$(dirname "$0")" && pwd)/../common/install.sh" "$@"