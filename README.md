<div align="center">

<img width="100%" src="https://capsule-render.vercel.app/api?type=rect&color=0:0d1117,50:1a1207,100:0d1117&height=240&section=header&text=GPIWD%20Dragon&fontSize=72&fontColor=F7B731&fontAlignY=42&desc=Growth%20Protocol%20Intelligence%20WaterWall%20Defence&descAlignY=64&descSize=18&descFontColor=ffffff"/>

<br/>

**🛡️ Your Server Has An Immune System.**

[![Version](https://img.shields.io/badge/Version-1.0.0--alpha-FF4500?style=for-the-badge)](https://github.com/Muhamadridwanjr/GPIWD-Dragon)
[![License](https://img.shields.io/badge/License-MIT-00C851?style=for-the-badge)](LICENSE)
[![Python](https://img.shields.io/badge/Python-3.11+-3776AB?style=for-the-badge&logo=python&logoColor=white)](https://python.org)
[![FastAPI](https://img.shields.io/badge/FastAPI-009688?style=for-the-badge&logo=fastapi&logoColor=white)](https://fastapi.tiangolo.com)
[![Docker](https://img.shields.io/badge/Docker-Ready-2496ED?style=for-the-badge&logo=docker&logoColor=white)](docker/)
[![Status](https://img.shields.io/badge/Status-Active_Development-F7B731?style=for-the-badge)](https://github.com/Muhamadridwanjr/GPIWD-Dragon)

> *"Bukan Firewall. Bukan WAF. Bukan SIEM.*
> *GPIWD adalah **AI Security Operating System** untuk infrastruktur modern."*

</div>

---

## 🧬 What is GPIWD?

**GPIWD (Growth Protocol Intelligence WaterWall Defence)** adalah open-source adaptive security middleware yang berdiri di antara internet dan aplikasi kamu.

```
🔴 Firewall biasa  →  Block berdasarkan rules statis
🟡 WAF biasa       →  Deteksi berdasarkan signature
🟢 GPIWD           →  Signature + Behavior + Anomaly + AI Learning
```

GPIWD menjaga REST APIs & web applications, AI agents & LLM endpoints, Telegram bots & messaging platforms, infrastructure & microservices, dan RAG systems & memory stores.

> ⚠️ Status saat ini **1.0.0-alpha, active development**. Arsitektur dan roadmap di bawah adalah arah pembangunan; belum semua layer selesai. Cek [ROADMAP.md](ROADMAP.md) untuk status per versi.

## 🛡️ 8 Security Layers

| # | Layer | Module | Function |
|---|---|---|---|
| 1 | **Identity & Perimeter** | Identity Engine | IP Reputation, ASN, Geo, VPN Check |
| 2 | **Network Shield** | Network Shield | Rate Limit, DDoS, Burst, Port Scan |
| 3 | **Access Control** | Auth Gate | JWT, API Key, RBAC, Zero Trust |
| 4 | **WAF Core** | WAF Engine | SQLi, XSS, SSRF, RCE, Path Traversal |
| 5 | **AI Security Firewall** | Dragon Mind | Prompt Injection, Jailbreak, Agent Guard |
| 6 | **Threat Intelligence** | AISURU | Anomaly Detection, Pattern Learning, Antibody |
| 7 | **Data Fortress** | Data Shield | Encryption, Secret Mgmt, Data Masking |
| 8 | **Audit & Governance** | Audit Center | Logging, Alerts, Dashboard, Telegram |

**Layer 5 (AI Security Firewall)** adalah pembeda utama GPIWD: perlindungan khusus untuk endpoint AI dan agent, bukan hanya aplikasi web biasa.

## 🏗️ Architecture

```
                          INTERNET
                             │
                      Cloudflare Proxy
                             │
                    ┌────────┴────────┐
                    │  GPIWD Gateway  │  :7777
                    │  8-Layer Shield │
                    └────────┬────────┘
                             │
      ┌──────────────────────┼──────────────────────┐
      │                      │                      │
┌─────┴──────┐        ┌──────┴──────┐        ┌──────┴──────┐
│ Identity   │        │  WAF Core   │        │  AI Shield  │
│ Engine     │        │  + Network  │        │  + AISURU   │
└────────────┘        └─────────────┘        └─────────────┘
      │                      │                      │
      └──────────────┬────────────────────────────┘
                     │
              ┌──────┴──────┐
              │   Audit &   │
              │  Dashboard  │
              └─────────────┘
                     │
              Target Application
```

## 🚀 Quick Start

Prerequisites: Python >= 3.11, Docker >= 24.x, Redis >= 7.x, PostgreSQL >= 15.x

```bash
git clone https://github.com/Muhamadridwanjr/GPIWD-Dragon.git
cd GPIWD-Dragon
cp .env.example .env   # edit .env with your configuration
docker compose up -d   # recommended
curl http://localhost:7777/health
```

## 📡 Core API Endpoints (V1)

```http
GET  /health    # System health check
GET  /stats     # Threat & request statistics
GET  /threats   # Active threat list
POST /analyze   # Analyze a request for threats
POST /block     # Manually block an IP/token
GET  /dashboard # SOC dashboard data
```

## 🗺️ Version Roadmap

| Version | Codename | Focus | Status |
|---|---|---|---|
| **V1.0** | WaterWall Foundation | Core Gateway, WAF, Dashboard | 🔄 Active |
| **V2.0** | AISURU Community | Anomaly Detection, Pattern Learning | 📋 Planned |
| **V3.0** | Dragon Guardian | Dragon Kingdom Branding | 📋 Planned |
| **V4.0** | Dragon Mind | AI Security Firewall | 📋 Planned |
| **V5.0** | Dragon Emperor | Enterprise, Multi-Tenant | 📋 Planned |
| **V6.0** | Dragon Cloud | SaaS, Hosted Security | 🔮 Vision |
| **V10.0** | Dragon Guardian Prime | Full AI Security OS | 🔮 Vision |

## 💻 Tech Stack

Python · FastAPI · Redis · PostgreSQL · Docker · React · Nginx

## 🤝 Contributing

Kontribusi disambut: fork, buat branch `feature/nama-fitur`, commit dengan [Conventional Commits](https://www.conventionalcommits.org/), lalu open Pull Request. Baca [CONTRIBUTING.md](CONTRIBUTING.md) dan [AGENTS.md](AGENTS.md) sebelum mulai.

## 📄 License

MIT License — lihat [LICENSE](LICENSE).

---

<div align="center">

**🐉 "The Smarter The Attack, The Stronger We Get."**

*Built by [Muhamad Ridwan Jr](https://muhamadridwanjr.xyz) · Golden Dragon Ecosystem · Indonesia 🇮🇩*

</div>
