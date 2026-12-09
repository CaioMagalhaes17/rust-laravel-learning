#!/bin/sh
set -eu

# O .env conecta em 127.0.0.1. Dentro deste container, esse endereço não é o
# serviço postgres, então o socat escuta localmente e repassa a conexão.
if [ -n "${POSTGRES_FORWARD_HOST:-}" ]; then
    socat TCP-LISTEN:5432,bind=127.0.0.1,fork,reuseaddr \
        "TCP:${POSTGRES_FORWARD_HOST}:${POSTGRES_FORWARD_PORT:-5432}" &

    i=0
    ready=0
    while [ "${i}" -lt 50 ]; do
        # `|| status=$?` evita que `set -e` encerre o script quando a porta ainda não abriu.
        status=0
        timeout 0.3 socat - TCP:127.0.0.1:5432,connect-timeout=0.2 </dev/null >/dev/null 2>&1 || status=$?
        if [ "${status}" -eq 0 ] || [ "${status}" -eq 124 ]; then
            ready=1
            break
        fi
        i=$((i + 1))
        sleep 0.1
    done

    if [ "${ready}" -ne 1 ]; then
        echo "127.0.0.1:5432 did not become ready" >&2
        exit 1
    fi
fi

dev_user="${DEV_USER:-vscode}"
for dir in \
    "/home/${dev_user}/.cargo" \
    /workspaces/rust-aprendizado/node_modules \
    /workspaces/rust-aprendizado/target
do
    if [ -d "${dir}" ]; then
        chown "${dev_user}:${dev_user}" "${dir}"
    fi
done

exec "$@"
