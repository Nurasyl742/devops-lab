# 🚀 devops-lab

[![DevOps Lab CI](https://github.com/Nurasyl742/devops-lab/actions/workflows/ci.yml/badge.svg)](https://github.com/Nurasyl742/devops-lab/actions/workflows/ci.yml)

Production-style multi-container web infrastructure built on **Arch Linux** using **Docker Compose**, hardened **Nginx** reverse proxy routing, a **Rust (Axum)** backend microservice, automated Bash healthchecks, and **GitHub Actions** CI.

## 🏗 Architecture

```text
Client (localhost:8080)
        │
        ▼
  [ dori-proxy ]  (Nginx Reverse Proxy: Rate Limiting, Gzip, Security Headers)
    ├── /      ──▶ [ dori-web ] (Frontend Container, 64MB RAM limit)
    └── /api/  ──▶ [ dori-api ] (Rust / Axum Microservice, 32MB RAM limit)
```

## 🧩 Services

| Container | Service | Stack | RAM Limit | Description |
| :--- | :--- | :--- | :---: | :--- |
| `dori-proxy` | `proxy` | Nginx | `64 MB` | Reverse proxy with rate limiting (`5r/s`), Gzip & security headers |
| `dori-web` | `frontend` | Nginx + HTML | `64 MB` | Containerized static web frontend with healthcheck (`dori-site:v2`) |
| `dori-api` | `api-service` | Rust (Axum) | `32 MB` | Multi-stage compiled JSON API (`~700 KB` runtime footprint) |

## ⚡ Quick Start

Deploy all containers, wait for healthy states, and run automated HTTP verification:

```bash
./deploy.sh
```

## 🔄 CI/CD Pipeline

Every push to `main` triggers **GitHub Actions** to validate `docker-compose.yml`, build all images (including the multi-stage Rust binary), execute `./deploy.sh`, and verify the `/api/` JSON payload.
