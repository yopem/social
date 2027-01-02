#!/bin/bash
set -eu

if [[ ${APP_ENV:-production} == production ]]; then
    export APP_DEBUG=false
fi

if [[ -z ${APP_KEY:-} && ${1:-} =~ ^(serve|queue:work|schedule:work)$ ]]; then
    printf '%s\n' 'Set APP_KEY before starting Social.' >&2
    exit 1
fi

if [[ ${1:-} != serve ]]; then
    exec social "$@"
fi

node bootstrap/ssr/app.js &
ssr_pid=$!
social "$@" &
app_pid=$!

stop() {
    kill "$app_pid" 2>/dev/null || true
    wait "$app_pid" 2>/dev/null || true
    kill "$ssr_pid" 2>/dev/null || true
    wait "$ssr_pid" 2>/dev/null || true
}

trap 'stop; exit 0' TERM INT
# An unexpected exit of either server must trigger on-failure restarts.
status=1
wait -n "$app_pid" "$ssr_pid" || status=$?
stop
exit "$status"
