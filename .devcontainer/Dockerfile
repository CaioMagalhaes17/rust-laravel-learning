FROM rust:1.100-bookworm

COPY --from=node:24-bookworm-slim /usr/local/bin/node /usr/local/bin/node
COPY --from=node:24-bookworm-slim /usr/local/lib/node_modules /usr/local/lib/node_modules

RUN ln -sf /usr/local/lib/node_modules/npm/bin/npm-cli.js /usr/local/bin/npm \
    && ln -sf /usr/local/lib/node_modules/npm/bin/npx-cli.js /usr/local/bin/npx \
    && apt-get update \
    && apt-get install -y --no-install-recommends \
        build-essential \
        ca-certificates \
        git \
        pkg-config \
        postgresql-client \
        socat \
        sudo \
    && rm -rf /var/lib/apt/lists/* \
    && node --version \
    && npm --version

ARG USERNAME=vscode
ARG USER_UID=1000
ARG USER_GID=1000

RUN groupadd --gid "${USER_GID}" "${USERNAME}" \
    && useradd --uid "${USER_UID}" --gid "${USER_GID}" -m "${USERNAME}" --shell /bin/bash \
    && echo "${USERNAME} ALL=(root) NOPASSWD:ALL" > "/etc/sudoers.d/${USERNAME}" \
    && chmod 0440 "/etc/sudoers.d/${USERNAME}" \
    && mkdir -p /home/${USERNAME}/.cargo /workspaces/rust-aprendizado \
    && chown -R "${USERNAME}:${USERNAME}" "/home/${USERNAME}" /workspaces/rust-aprendizado \
    && chown -R "${USERNAME}:${USERNAME}" /usr/local/cargo /usr/local/rustup

ENV CARGO_HOME=/home/vscode/.cargo
ENV PATH=/home/vscode/.laravel/bin:/home/vscode/.cargo/bin:${PATH}

USER vscode
RUN HOME=/home/vscode sh -c 'curl -fsSL https://laravel.com/install.sh | sh'

USER root
RUN ln -sfn /home/vscode/.laravel/bin/laravel /usr/local/bin/laravel

COPY dev-entrypoint.sh /usr/local/bin/dev-entrypoint.sh
RUN chmod 755 /usr/local/bin/dev-entrypoint.sh

ENTRYPOINT ["/usr/local/bin/dev-entrypoint.sh"]
CMD ["sleep", "infinity"]
