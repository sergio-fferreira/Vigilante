# Build frontend (Node LTS)
FROM node:24.19.0 AS frontend

WORKDIR /app

COPY package.json package-lock.json ./

RUN npm ci

COPY src/ ./src/
COPY .config/ ./.config/
COPY tsconfig.json LICENSE CHANGELOG.md ./

RUN npm run dev


# Build backend (Rust)
FROM rust:1.98.0 AS backend

WORKDIR /app

COPY backend/src ./src
COPY backend/migrations ./migrations
COPY backend/Cargo.toml ./
COPY backend/Cargo.lock ./

RUN cargo build --locked


# Run grafana with plugin
FROM grafana/grafana:13.2.2-ubuntu-slim

COPY --from=frontend /app/dist/ /var/lib/grafana/plugins/sergioferreira-vigilante-app/
COPY --from=backend /app/target/debug/sergioferreira-vigilante-app /var/lib/grafana/plugins/sergioferreira-vigilante-app/gpx_backend_linux_amd64

COPY grafana/provisioning/ /etc/grafana/provisioning/
COPY grafana/grafana.ini /etc/grafana/grafana.ini

COPY vigilante_config/ /etc/grafana/provisioning/vigilante_config/
