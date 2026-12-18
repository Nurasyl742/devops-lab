#!/usr/bin/env bash
set -euo pipefail

echo "🚀 [1/3] Контейнерлерді жинау және іске қосу..."
docker compose up -d --build proxy frontend api-service
docker compose restart proxy

echo "⏳ [2/3] Сервистердің дайын болуын күту..."
PORT=$(docker compose port proxy 80 | head -n 1 | awk -F: '{print $NF}')
BASE_URL="http://localhost:${PORT}"

echo "🔍 [3/3] Endpoint-тарды тексеру (${BASE_URL})..."

check_endpoint() {
  local path=$1
  local max_retries=10
  local delay=2
  local status="000"

  for ((i=1; i<=max_retries; i++)); do
    status=$(curl -s -o /dev/null -w "%{http_code}" "${BASE_URL}${path}") || true
    if [[ "$status" == "200" ]]; then
      echo "✅ ${path} -> HTTP ${status} (OK, ${i}-әрекет)"
      return 0
    fi
    sleep "$delay"
  done

  echo "❌ ${path} -> HTTP ${status} (${max_retries} әрекеттен кейін қате!)"
  docker compose logs --tail=20
  exit 1
}

check_endpoint "/"
check_endpoint "/api/"
check_endpoint "/api/health"

echo "🎉 Барлық сервистер сәтті іске қосылды және тексерілді!"
