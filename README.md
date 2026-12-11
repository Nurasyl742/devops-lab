# 🚀 devops-lab

[![DevOps Lab CI](https://github.com/Nurasyl742/devops-lab/actions/workflows/ci.yml/badge.svg)](https://github.com/Nurasyl742/devops-lab/actions/workflows/ci.yml)

Multi-container web infrastructure built on **Arch Linux** using **Docker Compose**, **Nginx** reverse proxy routing, a **Rust (Axum)** backend microservice, automated Bash healthchecks, and **GitHub Actions** CI.

## 🏗 Architecture

```text
Client (localhost:8080)
        │
        ▼
  [ dori-proxy ]  (Nginx Reverse Proxy)
    ├── /      ──▶ [ dori-web ] (Frontend Container)
    └── /api/  ──▶ [ dori-api ] (Rust / Axum Microservice)
```

## 🧩 Services

| Container | Service | Stack | Port | Description |
| :--- | :--- | :--- | :---: | :--- |
| `dori-proxy` | `proxy` | Nginx | `8080` | Entrypoint reverse proxy routing `/` and `/api/` |
| `dori-web` | `frontend` | Nginx + HTML | `80` | Containerized static web frontend (`dori-site:v2`) |
| `dori-api` | `api-service` | Rust (Axum) | `80` | Multi-stage compiled JSON API (`dori-api:rust`) |

## ⚡ Quick Start

Deploy all containers and run automated HTTP endpoint verification:

```bash
./deploy.sh
```

## 🔄 CI/CD Pipeline

Every push to `main` triggers **GitHub Actions** to validate `docker-compose.yml`, build all images (including the multi-stage Rust binary), execute `./deploy.sh`, and verify the `/api/` JSON payload.
