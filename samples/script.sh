#!/usr/bin/env bash
# Spin up services with a simple supervisor loop.

set -euo pipefail

SERVICES=("api" "worker")
PORT=8080
ENV=${DEPLOY_ENV:-staging}

log() {
  local level="$1"
  shift
  echo "[$level] $*"
}

health_check() {
  local url="http://127.0.0.1:${PORT}/health"
  if curl -s "$url" | grep -q '"ok"'; then
    return 0
  fi
  return 1
}

start() {
  log info "starting $1 in ${ENV}"
  ./bin/"$1" --port "$PORT" &
}

stop() {
  local pid
  pid=$(jobs -p)
  if [ -n "$pid" ]; then
    kill "$pid" 2>/dev/null || true
  fi
}

for svc in "${SERVICES[@]}"; do
  start "$svc"
done

trap stop EXIT

case "$1" in
  check)
    if health_check; then
      log ok "healthy"
    else
      log error "unhealthy"
      exit 1
    fi
    ;;
  *)
    echo "usage: $0 check"
    ;;
esac