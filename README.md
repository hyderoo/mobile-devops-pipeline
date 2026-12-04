# mobile-devops-pipeline

A small, free-tier DevOps setup for a mobile app backend. I built it to practice the full path from commit to running service: tests, container, infrastructure as code, monitoring, and an Apple-stack build on macOS runners.

```mermaid
flowchart LR
  Dev[git push] --> GHA[GitHub Actions]
  GHA -->|fmt, clippy, test| Rust[ledger-api: Rust + axum]
  GHA -->|build + Trivy scan| GHCR[(GHCR image)]
  GHA -->|macos-15: fastlane| IOS[LedgerKit Swift package]
  TF[Terraform] -->|render provider| Render[Render free web service]
  Repo[this repo] -->|Dockerfile build| Render
  Render -->|/metrics| Prom[Prometheus + Grafana]
  Cron[uptime workflow] -->|/health| Render
```

## What is in here

| Path | What it does |
| --- | --- |
| `backend/` | Rust (axum) API with `/health`, Prometheus `/metrics`, and a tiny transactions API. Tests run with `cargo test`. |
| `backend/Dockerfile` | Multi-stage build, distroless non-root runtime image. |
| `.github/workflows/backend.yml` | fmt, clippy (warnings are errors), tests, then image build, push to GHCR and Trivy scan on `main`. |
| `.github/workflows/ios.yml` | macOS runner, Fastlane lanes `test` and `build_unsigned`. Free on public repos. |
| `ios/LedgerKit` | Swift package (rupiah formatting) with unit tests. |
| `fastlane/Fastfile` | `test`, `build_unsigned`, and a documented `beta` lane for TestFlight. |
| `infra/` | Terraform for the Render free web service that builds `backend/Dockerfile` from this repo. Validated in CI. |
| `monitoring/` + `docker-compose.yml` | Local Prometheus + Grafana with an error-rate and down alert. |
| `.github/workflows/uptime.yml` | Pings `/health` every 30 minutes. Set the `SERVICE_URL` repo variable. |
| `docs/postmortem-template.md` | Blameless postmortem template. |

## Live

https://ledger-api-l58j.onrender.com/health (free tier, sleeps when idle, first request can take about a minute).

## Run it

```bash
cd backend && cargo test && cargo run          # API on :8080
docker compose up --build                      # API + Prometheus (:9090) + Grafana (:3000)
cd infra && terraform init && terraform apply  # needs RENDER_API_KEY and owner id
```

## Honest limits

- TestFlight upload needs the paid Apple Developer Program. The pipeline stops at an unsigned simulator build, and the `beta` lane shows the next step.
- The API stores data in memory. It is a pipeline demo, not a ledger.
- Render's free tier sleeps when idle, so the first request after a pause is slow.
