# Duche Mock & E2E

Independent Rust test project. It launches a real HTTP provider on loopback, never reads production credentials, and deliberately exercises provider failures against the production Rust authority. It is not the production game server or a replacement for Bevy.

## Run

From the repository root: `bash scripts/e2e.sh` (Linux/WSL/Git Bash). Or launch the standalone mock with `cargo run -p duche-mock -- 127.0.0.1:7413`. Configure a test server with DUCHE_AI_BASE_URL=http://127.0.0.1:7413/v1 and DUCHE_AI_MODEL=duche-test-agent. No API key required. The mock rejects non-loopback binding.

- GET /stats: counts per team and rejected observation contracts.
- POST /control with JSON {"mode":"valid"}; supported modes valid, duplicate, wrong-seat, malformed, rate-limit, timeout.
- POST /v1/chat/completions: OpenAI-compatible response, validates model, team and observation mask.

The E2E runner starts separate child processes with dynamically assigned ports, isolated rank storage, explicit test-only MCP credentials, bounded waits and RAII shutdown. Tests cover real TCP join/reconnect, authenticated MCP, atomic rejection of human-seat override, directive expiry and reconnect revocation, provider success/fault/fallback/recovery, legal boost execution, illegal legacy ram rejection, world invariants and seeded full matches. The existing graphical build/render workflow remains separate.

A passing synthetic test does not measure human enjoyment, visual fidelity, or real external LLM tactical quality. The mock is a deterministic protocol fixture, not a real LLM.
