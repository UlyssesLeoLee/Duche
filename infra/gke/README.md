# GKE + Agones + Vercel deployment guide

This is the deployment runbook for the Duche 5v5 Ice Breakout cloud stack. Follow the order below; the control plane and game-server allocation depend on one another.

## 1. What is deployed

| Component | Hosting | Responsibility |
|---|---|---|
| Bevy client | Windows/Linux | Rendering, input and client-side presentation |
| Duche Rust match authority (`nemesis-server`) | GKE + one Agones GameServer per match | Authoritative 60 Hz match simulation, combat, AI and result |
| Control plane | Vercel Next.js, Root Directory `web`, region Tokyo `hnd1` | Session verification, 5v5 queue, Agones allocation, join tickets, result webhooks and leaderboard |
| Database | Managed PostgreSQL (for example Neon) | Player records, queue, matches, ratings and results |
| Imported RustGameServer | Source snapshot at `backend/rust-game-server` | Preserved microservice workspace for subsequent adapter migration |

**Important boundary:** the current production container is still built from Duche's `nemesis-server`. Importing RustGameServer does not switch the match runtime to its gRPC services. The imported workspace is intentionally excluded from the root Cargo workspace and must be integrated service-by-service with tests before it receives production traffic.

## 2. Prerequisites

Use Windows 11 with PowerShell 7, or a Linux/macOS shell with equivalent commands.

Install and authenticate:

- Git
- Rust stable toolchain and the Windows MSVC target if building the Windows client
- Docker Desktop with Docker Buildx
- Google Cloud CLI (`gcloud`)
- `kubectl`
- Helm 3
- Node.js 22+
- Vercel CLI: `npm install -g vercel`

You also need:
- A GCP project with billing enabled and permissions to create GKE Standard clusters, Artifact Registry repositories, firewall rules and external LoadBalancer services.
- A Vercel account with permission to create/link a project and configure Production environment variables.
- A managed PostgreSQL database and its TLS-enabled connection string.
- A production identity provider. The development session issuer is disabled in production; do not expect `/api/dev/session` to create production accounts.

## 3. Import the RustGameServer source snapshot

The upstream repository is public: https://github.com/UlyssesLeoLee/RustGameServer

On the Duche `cloud-gke-agones-vercel` branch:

1. Open GitHub Actions.
2. Select **Import RustGameServer backend snapshot**.
3. Run the workflow. The default source ref is `agent/nim3/ulys-268`.
4. Wait for the import job to finish, then check `backend/rust-game-server/DUCHE_UPSTREAM_SOURCE.txt`.

No personal access token and no `RUSTGAMESERVER_TOKEN` secret are required. The import is one-shot and refuses to overwrite an existing snapshot. The exact upstream commit is recorded in the provenance file. Generated audit/worktree state, local logs, build outputs and compiled Windows executables are excluded; source, service crates, migrations, tests, deployment templates and project documentation are retained.

The nested workspace is not yet part of the deployed GKE image. See [backend/README.md](../../backend/README.md) for the workspace boundary, license files and adapter-integration status.

## 4. Create the Vercel project and database first

1. Create a Vercel project linked to `UlyssesLeoLee/Duche`.
2. Set **Root Directory** to `web`, Framework Preset to **Next.js**, Node.js to **22**, and production region to **Tokyo (`hnd1`)**.
3. Note the production domain, for example `https://<your-project>.vercel.app`. You need this domain for the game-server webhooks before the first successful production deployment.
4. Create a managed PostgreSQL database. Use the provider's pooled/serverless connection string where appropriate and require TLS (include `sslmode=require` if supported by the provider).
5. Keep the database URL in a password manager or secret manager. Do not commit it or put it in a `NEXT_PUBLIC_*` variable.

Do not expose the development authentication endpoint. Production identity must be connected to a trusted identity provider before public player onboarding.

## 5. Prepare GCP and deploy GKE + Agones

Set the following values in the PowerShell session that will run the deployment. Use your actual GCP project ID and the narrowest IPv4 CIDRs that should be allowed to reach the game servers.

```powershell
$env:PROJECT_ID = "<your-gcp-project-id>"
$env:REGION = "asia-northeast1"
$env:CLUSTER_NAME = "duche-agones"
$env:ARTIFACT_REPOSITORY = "duche"
$env:DUCHE_PLAYER_CIDRS = "<your-player-egress-ip>/32"

$env:DUCHE_JOIN_TICKET_SECRET = "<random-secret-at-least-32-characters>"
$env:DUCHE_RESULT_WEBHOOK_SECRET = "<different-random-secret-at-least-32-characters>"
$env:DUCHE_RESULT_WEBHOOK_URL = "https://<your-project>.vercel.app/api/matches/result"
$env:DUCHE_MATCH_STARTED_WEBHOOK_URL = "https://<your-project>.vercel.app/api/matches/started"
```

The two signing secrets must be different. The join-ticket secret must be identical in Vercel and GKE. The result-webhook secret must also be identical in Vercel and GKE. Generate them with a cryptographically secure password manager; do not reuse the local Compose sample values.

`DUCHE_PLAYER_CIDRS` is mandatory. The deployment script opens TCP and UDP ports 7000–8000 on nodes tagged `duche-game-server`. For a private test, use only the tester's public egress CIDR. Use `0.0.0.0/0` only when arbitrary internet players must connect, and only after adding network-level DDoS protection, rate limits and abuse controls.

Authenticate and deploy from the Duche repository root:

```powershell
gcloud auth login
gcloud auth application-default login
gcloud config set project $env:PROJECT_ID
.\scripts\deploy-gke.ps1
```

The script:
- Enables the GKE, Artifact Registry and Compute APIs.
- Creates the Tokyo GKE Standard cluster if it does not exist.
- Creates the Artifact Registry repository if needed.
- Creates/updates the game-port firewall rule.
- Installs Agones 1.62.0 and waits for the Allocator LoadBalancer.
- Creates the `duche-prod` namespace and Kubernetes secrets.
- Builds the Linux AMD64 Rust game-server image, tags it with the current Duche Git commit SHA, pushes it, and applies the Agones Fleet and FleetAutoscaler.

Check the cluster and Fleet:

```powershell
kubectl get nodes
kubectl get gameservers -n duche-prod
kubectl get fleet -n duche-prod
kubectl get fleetautoscaler -n duche-prod
kubectl get svc agones-allocator -n agones-system
```

Wait until the Allocator has an external IP and the Fleet has Ready GameServers before proceeding.

## 6. Export Agones mTLS credentials

From the Duche repository root:

```powershell
.\scripts\export-agones-secrets.ps1
```

The script writes three files under `.local-secrets/agones/`:
- `allocator-client.crt`
- `allocator-client.key`
- `allocator-ca.crt`

It also prints the Allocator URL. The files contain credentials; do not commit, upload to a public artifact, or send them in chat. The directory is gitignored.

In Vercel Project Settings → Environment Variables, add the following to **Production**:

| Variable | Value |
|---|---|
| `DATABASE_URL` | Managed PostgreSQL connection string with TLS |
| `DUCHE_AUTH_SECRET` | Unique random value, at least 32 characters |
| `DUCHE_JOIN_TICKET_SECRET` | Exact same value installed in GKE |
| `DUCHE_RESULT_WEBHOOK_SECRET` | Exact same value installed in GKE; different from join-ticket secret |
| `DUCHE_ADMIN_TOKEN` | Unique random value, at least 32 characters |
| `DUCHE_DEFAULT_REGION` | `asia-northeast1` |
| `AGONES_ALLOCATOR_URL` | `https://<allocator-external-ip>` |
| `AGONES_NAMESPACE` | `duche-prod` |
| `AGONES_ALLOCATOR_CLIENT_CERT` | Full PEM contents of `allocator-client.crt` |
| `AGONES_ALLOCATOR_CLIENT_KEY` | Full PEM contents of `allocator-client.key` |
| `AGONES_ALLOCATOR_CA` | Full PEM contents of `allocator-ca.crt` |

Keep every secret server-side. Never prefix secrets with `NEXT_PUBLIC_`. Do not reuse the local admin token from `docker-compose.local.yml`.

The deployment script `scripts/deploy-vercel.ps1` checks that the required variable **names** exist; it does not verify that the values, PEM pairs or secret equality are correct. Review those values carefully before deployment.

## 7. Apply PostgreSQL migrations

The migration runner applies every numbered SQL migration in `web/sql/` in lexical order. Do not apply only `001_init.sql` after later schema migrations have been added.

From the repository root, set the production connection string in the current PowerShell session (retrieve it from your secret manager), then run:

```powershell
$env:DATABASE_URL = "<production-postgresql-connection-string>"
Push-Location .\web
npm install
npm run db:migrate
Pop-Location
```

The migration files are designed to be idempotent. Confirm the command reports that the schema is up to date. Do not save production credentials in a committed file.

## 8. Deploy the Vercel control plane

Install and authenticate the CLI:

```powershell
npm install -g vercel
vercel login
```

Then from the Duche repository root:

```powershell
.\scripts\deploy-vercel.ps1
```

If the `web` directory is not linked yet, the script runs `vercel link`. It checks the required Production environment-variable names and runs `vercel deploy --prod --yes`.

After deployment, verify:

```powershell
curl.exe -i https://<your-project>.vercel.app/api/health
```

Expected response: HTTP 200 with `status: "ok"` and `database: "ready"`. If the health endpoint returns 503, check `DATABASE_URL`, database network access and migrations first.

Open:
- Player/control plane: `https://<your-project>.vercel.app`
- Operations console: `https://<your-project>.vercel.app/admin`

## 9. Local verification before cloud rollout

The local stack exercises the same control-plane code, PostgreSQL queue, local Agones SDK lifecycle, signed join-ticket verification and Rust authority without creating GCP resources.

```powershell
.\scripts\dev.ps1
.\scripts\test-cloud-stack.ps1
.\scripts\test-ten-player-soak.ps1
```

For the full local gate, including Rust core tests and a Windows client release build:

```powershell
.\scripts\verify-local.ps1
```

Useful local endpoints:
- `http://localhost:3000` — control plane
- `http://localhost:3000/admin` — operations console
- `http://localhost:9464/metrics` — local game-server metrics
- `http://localhost:9464/healthz` — local game-server health

Stop local containers with `.\scripts\dev-down.ps1`. This preserves the PostgreSQL volume. Use `docker compose -f docker-compose.local.yml down -v` only when intentionally deleting the local database volume.

## 10. Monitoring

After GKE is deployed, optionally install Prometheus and Grafana:

```powershell
$env:DUCHE_GRAFANA_ADMIN_PASSWORD = "<unique-password-at-least-20-characters>"
.\scripts\deploy-monitoring.ps1
kubectl port-forward -n monitoring svc/duche-observability-grafana 3000:80
```

Open `http://localhost:3000`. The Grafana service is ClusterIP; the port-forward keeps it off the public internet.

The game-server metrics endpoint is internal-only on port 9464. It reports authoritative tick timing, overruns, active rooms, connected players and accepted/rejected UDP inputs.

## 11. Transport, identity and public-launch gates

The current network path is hybrid:
- Authenticated, monotonically sequenced player inputs use the dynamically allocated Agones UDP port.
- Snapshots and join/control remain on the separately allocated TCP port.
- UDP inputs use a per-seat session token and replay/out-of-order rejection.
- The UDP path is **not encrypted**, and the snapshot/control path is not yet the final authenticated-encryption transport.

Therefore this deployment is an integration/staging baseline, not approval for public ranked scale. Before public ranked launch, complete authenticated encryption and key rotation, UDP snapshot/delta transport, prediction/reconciliation, packet-loss and reconnect soak, abuse/DDoS controls, human playtests and balance review.

Production authentication is also a launch gate: `/api/dev/session` is disabled in production. Connect a trusted identity provider and verify the full account-to-player identity mapping before allowing real users into matchmaking.

## 12. Troubleshooting

| Symptom | First checks |
|---|---|
| GKE deploy fails before cluster creation | Confirm `PROJECT_ID`, billing, IAM permissions and `gcloud auth login` |
| Firewall does not pass player traffic | Check `DUCHE_PLAYER_CIDRS`, node network tags and TCP/UDP 7000–8000 rules |
| No Ready GameServers | `kubectl get gameservers -n duche-prod`, `kubectl describe gameserver <name> -n duche-prod`, and pod logs |
| Vercel health returns 503 | Verify `DATABASE_URL`, TLS mode, provider allow-list and all migrations |
| Match allocation fails | Check Allocator external IP, namespace `duche-prod`, Fleet buffer, mTLS certificate/key/CA and Vercel function logs |
| Game server rejects a join ticket | Verify the exact same `DUCHE_JOIN_TICKET_SECRET` is in Vercel and the GKE secret; check ticket expiry and match/seat |
| Result webhook rejected | Verify matching `DUCHE_RESULT_WEBHOOK_SECRET`, result URL, signature and idempotent match result state |

Useful diagnostics:

```powershell
kubectl get events -A --sort-by=.lastTimestamp
kubectl get pods -n agones-system
kubectl get gameservers -n duche-prod -o wide
kubectl describe fleet duche-5v5 -n duche-prod
kubectl logs -n agones-system deployment/agones-allocator --tail=100
```

For the detailed runtime boundaries and match lifecycle, see [DUCHE_CLOUD_ARCHITECTURE.md](../../docs/architecture/DUCHE_CLOUD_ARCHITECTURE.md) and [OPERATIONS.md](../../docs/architecture/OPERATIONS.md).
