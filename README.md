# 🚀 devops-lab

Multi-container web infrastructure built on **Arch Linux** using **Docker Compose**, **Nginx** reverse proxy routing, automated Bash healthchecks, and **GitHub Actions** CI.

## 🏗 Architecture

```text
Client (localhost:8080)
        │
        ▼
  [ dori-proxy ]  (Nginx Reverse Proxy)
    ├── /      ──▶ [ dori-web ] (Frontend Container)
    └── /api/  ──▶ [ dori-api ] (Backend API Service)
```

## 🧩 Services

| Container | Service | Port | Description |
| :--- | :--- | :---: | :--- |
| `dori-proxy` | `proxy` | `8080` | Entrypoint Nginx reverse proxy routing traffic |
| `dori-web` | `frontend` | `80` | Custom containerized web frontend (`dori-site:v2`) |
| `dori-api` | `api-service` | `80` | Backend API endpoint served under `/api/` |

## ⚡ Quick Start

```bash
./deploy.sh
```
