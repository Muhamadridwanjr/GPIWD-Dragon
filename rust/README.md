# GPIWD Dragon — Rust Rebuild 🐉

**Growth Protocol Intelligence WaterWall Defence**, dibangun ulang dengan Rust.

Workspace 7 crate: `gpiwd-core` (Dragon Score + verdict), `gpiwd-gateway`
(axum reverse proxy :7777), `gpiwd-waf`, `gpiwd-ai-shield`,
`gpiwd-identity`, `gpiwd-audit`, `gpiwd-cli`.

Status: **2.0.0-alpha.1, fondasi**. Python V1 tetap di `main` sampai
Rust siap menggantikannya.

```bash
cargo test --workspace
cargo run -p gpiwd-gateway
curl http://localhost:7777/health
```
