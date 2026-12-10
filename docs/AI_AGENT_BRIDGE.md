# Duche AI Agent Bridge

Duche supports two complementary integration paths:

1. **Server-hosted external strategist** — the Rust authoritative server periodically sends public match state to an OpenAI-compatible Agent endpoint. The Agent returns bounded strategic intents for AI-controlled seats.
2. **MCP control plane** — a user's own Agent connects to the match server using MCP JSON-RPC over HTTP POST, observes rooms, reads public match state, and submits short-lived directives for bot seats.

Neither path gives a model direct access to physics, arbitrary steering coordinates, human input, account credentials, or reconnect tokens. Rust remains responsible for legal controls, collision, weapons, cooldowns, progression and fixed 60 Hz simulation.

## 1. Server-hosted external Agent

Configure the server process environment:

### Windows PowerShell

~~~powershell
$env:DUCHE_AI_BASE_URL = "https://your-agent.example/v1"
$env:DUCHE_AI_API_KEY = "YOUR_SERVER_SIDE_SECRET"
$env:DUCHE_AI_MODEL = "your-agent-model"
$env:DUCHE_AI_INTERVAL_SECS = "5"
cargo run -p nemesis-server --bin ice-server
~~~

### Linux

~~~bash
export DUCHE_AI_BASE_URL="https://your-agent.example/v1"
export DUCHE_AI_API_KEY="YOUR_SERVER_SIDE_SECRET"
export DUCHE_AI_MODEL="your-agent-model"
export DUCHE_AI_INTERVAL_SECS=5
cargo run -p nemesis-server --bin ice-server
~~~

**DUCHE_AI_BASE_URL** may be either the API base URL (the server appends /chat/completions) or the complete /chat/completions URL. Bearer authentication is sent only when **DUCHE_AI_API_KEY** is configured. A trusted local endpoint can omit the key.

**DUCHE_AI_INTERVAL_SECS** is clamped to 3–30 seconds. Requests execute on a dedicated worker thread with an eight-second timeout and a one-request bounded queue; the simulation loop never waits for model inference. Existing **MINIMAX_API_KEY**, **MINIMAX_BASE_URL** and **MINIMAX_MODEL** variables remain supported as a legacy fallback.

The server sends only public match data: vehicle slots, teams, roles, positions, velocity, heading, health, energy, cooldowns, equipment, upgrades, active crystals, arena geometry, score, rules and the current AI-seat mask. It also exposes each vehicle's live drafting flag, accumulated draft ticks, drift charge and perfect slingshot count so an Agent can coordinate convoys and time outward releases. Account identifiers, bearer credentials and reconnect tokens are excluded. Each team has an isolated Agent worker and receives a team-specific controllable-slot mask; the automatic strategist cannot issue directives for the opposing team. Both workers may use the same configured provider URL, but their requests identify their own controlling team.

The response must be an OpenAI-compatible Chat Completions response whose choices[0].message.content contains one JSON object:

~~~json
{
  "agents": [
    {"slot": 2, "plan": "rescue", "aggression": 0.8, "target_slot": 4},
    {"slot": 7, "plan": "intercept", "aggression": 0.7, "target_slot": 1}
  ]
}
~~~

The agents array must contain exactly one directive for every slot listed in controllable_slots, and no other slots. Supported plans are escape, intercept, attack, rescue, gather, adaptive and defend. aggression must be in [0,1]; an optional target_slot must be a different slot from the acting vehicle. Invalid, incomplete, duplicate or human-seat directives are rejected as a whole. The server keeps the last valid directive briefly, then falls back to the native role-aware AI if it expires or the provider fails.

The Agent selects intent only. Native World::bot_directed converts it into legal game actions. Human seats are never overwritten. Ranked matches that start with ten authenticated humans therefore do not send any NPC directives until a seat becomes an AI seat after disconnect timeout.

## 2. Connect your own Agent through MCP

The game server starts a stateless MCP JSON-RPC HTTP endpoint by default:

- URL: http://127.0.0.1:7412/mcp
- Transport: HTTP POST with JSON request/response bodies
- Protocol version: 2025-03-26
- Supported methods: initialize, notifications/initialized, ping, tools/list, tools/call
- No SSE stream or server-side MCP session is required.

The endpoint is loopback-only by default. To require a token even for local connections, set **DUCHE_MCP_API_KEY**. Your MCP client must then send **Authorization: Bearer <DUCHE_MCP_API_KEY>**.

Example environment:

~~~powershell
$env:DUCHE_MCP_BIND = "127.0.0.1:7412"
$env:DUCHE_MCP_API_KEY = "YOUR_MCP_SECRET"
cargo run -p nemesis-server --bin ice-server
~~~

Example MCP client configuration (the exact wrapper shape depends on the host application):

~~~json
{
  "mcpServers": {
    "duche": {
      "url": "http://127.0.0.1:7412/mcp",
      "headers": {
        "Authorization": "Bearer YOUR_MCP_SECRET"
      }
    }
  }
}
~~~

For remote/cloud Agents, keep the listener on loopback and expose it through an authenticated TLS tunnel. A direct non-loopback bind requires both **DUCHE_MCP_API_KEY** and **DUCHE_TRUSTED_NETWORK=1**; do not expose plain HTTP to the public internet. The existing game TCP listener retains its own network guard. The MCP bearer key is a trusted server-operator credential: it can direct any currently AI-controlled seat in a room. Never distribute it to game clients or untrusted players.

### MCP tools

| Tool | Purpose |
|---|---|
| duche.list_rooms | List room IDs, occupancy, score, status and AI-seat count. |
| duche.observe_match | Read the public match state and the current controllable_slots. |
| duche.get_agent_status | Read server Agent provider status and active manual directive expiry. |
| duche.submit_directives | Submit short-lived tactical intents for AI seats only. |

Example tools/call arguments for duche.submit_directives:

~~~json
{
  "room_id": 12,
  "ttl_seconds": 10,
  "agents": [
    {"slot": 2, "plan": "rescue", "aggression": 0.8, "target_slot": 4},
    {"slot": 7, "plan": "intercept", "aggression": 0.7, "target_slot": 1}
  ]
}
~~~

ttl_seconds is limited to 1–30 seconds. A submission is rejected if the match is not active, a slot is currently human-controlled, a slot is duplicated, aggression is outside [0,1], or a target conflicts with the plan's team relationship. Directives expire automatically and native AI resumes without requiring a cleanup call. The MCP Agent should poll duche.observe_match, reason over the new state, and renew only the directives it still wants to own.

## 3. Agent orchestration guidance

A high-quality external Agent should reason at the team level rather than issuing nine identical commands:

- Keep role identity: Ares/Titan pressure, Phantom mobility, Nemesis disruption, Hephaestus rescue/support.
- Assign distinct crystal routes and avoid teammate resource collisions.
- Reserve rescue capacity when a teammate is stunned, low-health or trapped on the slope.
- Intercept only when the opposing team presents a real breakout threat; do not abandon the team's own escape.
- Account for radial momentum, slope, surface speed, health, energy, shield state, cooldowns, role, equipment order and upgrade ranks.
- Re-evaluate after material state changes; do not issue a new plan every physics frame.
- Treat the five-outside win condition and knock-in revocation as hard constraints.

Long-term memory and opponent modelling belong in the external Agent runtime. The game server supplies current public state and accepts bounded short-lived intent; it does not pretend that a stateless LLM call is itself persistent learning.

## 4. Safety and authority boundaries

- The model never sends steering vectors, positions to teleport to, physics values or direct weapon damage.
- The server validates slot ownership, plan names, target slots and aggression bounds.
- MCP calls cannot control a currently active human seat.
- The MCP control plane and the outbound model API use separate credentials.
- Secrets are read from server environment variables and must never be committed or embedded in the client.
- The game server remains authoritative for all online simulation and scoring.
- External Agent outages, malformed responses, timeouts and expired directives return control to native Rust AI.

## 5. Verification

Run:

~~~bash
cargo test -p nemesis-server --bin ice-server
cargo test -p nemesis-server --test ice_network
cargo build --workspace
~~~

The Agent contract tests cover exact bot-seat coverage, rejection of human seats, duplicate/missing directives, aggression and target bounds, public observation contents, and a local mock OpenAI-compatible endpoint without a live secret. The existing network integration tests continue to cover the authoritative TCP room server.

A passing mock endpoint test does not prove a production Agent URL, model entitlement, API quota, MCP host compatibility or live cloud tunnel. Those require the operator's own configured credentials and deployment environment.
