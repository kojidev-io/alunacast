#!/bin/sh
# Runs the app as an unprivileged user. Starting as root first lets it take over
# a data folder that an earlier version, or Docker itself, left owned by root.
set -e
if [ "$(id -u)" = 0 ]; then
    chown -R alunacast:alunacast "$DATA_DIR"
    exec setpriv --reuid=alunacast --regid=alunacast --clear-groups "$@"
fi
exec "$@"
