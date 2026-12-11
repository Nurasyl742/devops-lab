#!/usr/bin/env bash
set -euo pipefail

echo "🚀 [1/3] Контейнерлерді жинау және іске қосу..."
docker compose up -d --build

echo "⏳ [2/3] Сервистердің дайын болуын күту..."
sleep 3

PORT=$(docker compose port dori-proxy 80 2>/dev/null | awk -F: '{print $NF}' | head -n 1)
PORT=${PORT:-80}
BASE_URL="http://localhost:${PORT}"

echo "🔍 [3/3] Endpoint-тарды тексеру (${BASE_URL})..."

check_endpoint() {
  local path=$1
  local status
  status=$(curl -s -o /dev/null -w "%{http_code}" "${BASE_URL}${path}" || echo "000")
  if [[ "$status" == "200" ]]; then
    echo "✅ ${path} -> HTTP ${status} (OK)"
  else
    echo "❌ ${path} -> HTTP ${status} (Қате!)"
    docker compose logs --tail=20
    exit 1
  fi
}

check_endpoint "/"
check_endpoint "/api/"

echo "🎉 Барлық сервистер сәтті іске қосылды және тексерілді!"
