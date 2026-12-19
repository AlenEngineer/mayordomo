#!/usr/bin/env bash
# Starts everything for trying the app by hand: the API on 127.0.0.1:3000,
# the web dev server on localhost:5173, which passes /api through to it, and
# a window on the dev server (window/, #29). When any of them stops, or on
# Ctrl-C or SIGTERM, all of them stop.
#
#   WORKOS_CLIENT_ID=client_… WORKOS_API_KEY=sk_test_… scripts/dev.sh
#
# MAYORDOMO_DEVELOPER_EMAIL and DATABASE_URL are passed on to the server as
# the README's Develop section says. --no-window leaves the window out, for a
# browser instead.
set -euo pipefail
cd "$(dirname "$0")/.."

window=1
[[ ${1:-} == --no-window ]] && window=0

for key in WORKOS_CLIENT_ID WORKOS_API_KEY; do
    [[ -n ${!key:-} ]] || { echo "dev.sh: $key is not set; the README's Develop section says where it comes from" >&2; exit 1; }
done

# Build first, so the ports below open in seconds and a build error stops here.
cargo build -p server
((window)) && cargo build --manifest-path window/Cargo.toml
(cd web && bun install --frozen-lockfile)

pids=()
stop() {
    trap - EXIT INT TERM
    ((${#pids[@]})) && kill "${pids[@]}" 2>/dev/null
    wait 2>/dev/null
}
trap stop EXIT INT TERM

wait_for() {
    for _ in $(seq 100); do
        if (exec 3<>"/dev/tcp/$1/$2") 2>/dev/null; then return 0; fi
        sleep 0.2
    done
    echo "dev.sh: nothing answers on $1:$2" >&2
    return 1
}

target/debug/server &
pids+=($!)
wait_for 127.0.0.1 3000
(cd web && exec node_modules/.bin/vite dev) &
pids+=($!)
wait_for localhost 5173

# The window runs in the background like the servers: bash runs a trap only
# between commands, so a window in the foreground would hold off SIGTERM
# until it closed. Whichever of them stops first, the trap stops the rest.
if ((window)); then
    window/target/debug/mayordomo-window &
    pids+=($!)
else
    echo "Open http://localhost:5173. Ctrl-C stops everything."
fi
wait -n "${pids[@]}"
