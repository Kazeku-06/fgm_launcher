# ── Stage 1: Build ────────────────────────────────────────────────────────────
FROM node:22-alpine AS builder

WORKDIR /app

COPY package.json ./
RUN npm install

COPY . .

# Injected by CI from tauri.conf.json — fallback to 0.4.0 for local builds
ARG PUBLIC_APP_VERSION=0.4.0
ENV PUBLIC_APP_VERSION=$PUBLIC_APP_VERSION

RUN npm run build

# ── Stage 2: Serve ────────────────────────────────────────────────────────────
# nginx-unprivileged: rootless-safe, listens on 8080, no manual chown needed
FROM nginxinc/nginx-unprivileged:1.27-alpine AS runtime

# Copy built site
COPY --from=builder /app/dist /usr/share/nginx/html

EXPOSE 8080

HEALTHCHECK --interval=30s --timeout=5s --start-period=5s --retries=3 \
  CMD wget -qO- http://localhost:8080/ || exit 1
