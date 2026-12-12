import net from "node:net";
import { mkdir, writeFile } from "node:fs/promises";

const base = (process.env.DUCHE_WEB_URL ?? "http://127.0.0.1:3000").replace(/\/$/, "");
const gameHost = process.env.DUCHE_GAME_HOST ?? "127.0.0.1";
const gamePort = Number(process.env.DUCHE_GAME_PORT ?? "7411");
const gameUdpPort = Number(process.env.DUCHE_GAME_UDP_PORT ?? "7412");

async function api(path, init) {
  const response = await fetch(base + path, init);
  const body = await response.json();
  if (!response.ok) throw new Error(path + " returned " + response.status + ": " + JSON.stringify(body));
  return body;
}

const health = await api("/api/health");
if (health.status !== "ok") throw new Error("control-plane health check failed");
const metricsResponse = await fetch("http://127.0.0.1:9464/metrics");
const metricsText = await metricsResponse.text();
if (!metricsResponse.ok || !metricsText.includes("duche_game_server_up 1")) throw new Error("game-server Prometheus metrics endpoint is unavailable");
const players = [];
for (let i = 0; i < 10; i++) players.push(await api("/api/dev/session", { method: "POST" }));

let allocation = null;
for (const session of players) {
  const result = await api("/api/matches/queue", {
    method: "POST",
    headers: { authorization: "Bearer " + session.access_token, "content-type": "application/json" },
    body: JSON.stringify({ mode: "ice_breakout_5v5", ranked: false, region: "asia-northeast1" })
  });
  if (result.status === "ready") allocation = result;
}
if (!allocation?.match_id) throw new Error("ten-player local queue did not allocate a match");

const tickets = [];
for (const session of players) {
  const status = await api("/api/matches/queue/status", {
    headers: { authorization: "Bearer " + session.access_token }
  });
  if (status.status !== "ready" || !status.join_ticket) throw new Error("player did not receive a signed join ticket");
  tickets.push(status.join_ticket);
}

async function waitForServer() {
  for (let attempt = 0; attempt < 40; attempt++) {
    try {
      await new Promise((resolve, reject) => {
        const probe = net.createConnection({ host: gameHost, port: gamePort });
        probe.once("connect", () => { probe.end(); resolve(); });
        probe.once("error", reject);
      });
      return;
    } catch {
      await new Promise((resolve) => setTimeout(resolve, 500));
    }
  }
  throw new Error("Rust game server did not open its TCP port");
}

function join(ticket) {
  return new Promise((resolve, reject) => {
    const socket = net.createConnection({ host: gameHost, port: gamePort });
    let buffer = "";
    const timeout = setTimeout(() => { socket.destroy(); reject(new Error("game-server join timed out")); }, 10_000);
    socket.on("connect", () => socket.write(JSON.stringify({
      Join: { version: 4, role: "Ares", room: null, resume: null, account: null, ranked: false, ticket }
    }) + "\n"));
    socket.on("data", (chunk) => {
      buffer += chunk.toString();
      const newline = buffer.indexOf("\n");
      if (newline < 0) return;
      clearTimeout(timeout);
      try {
        const reply = JSON.parse(buffer.slice(0, newline));
        socket.end();
        if (!reply.Joined) reject(new Error("server rejected signed ticket: " + JSON.stringify(reply)));
        else resolve(reply.Joined);
      } catch (error) { reject(error); }
    });
    socket.on("error", (error) => { clearTimeout(timeout); reject(error); });
  });
}

await waitForServer();
const joined = await join(tickets[0]);
await mkdir(".local-secrets", { recursive: true });
const launch = "cargo run -p nemesis-client -- --ice --online=" + gameHost + ":" + gamePort + " --udp=" + gameHost + ":" + gameUdpPort + " --join-ticket=" + tickets[1];
await writeFile(".local-secrets/local-match.json", JSON.stringify({
  match_id: allocation.match_id,
  address: allocation.address,
  port: allocation.port,
  udp_port: allocation.udp_port ?? gameUdpPort,
  players: players.map((player, index) => ({ player_id: player.player.id, access_token: player.access_token, join_ticket: tickets[index] })),
  smoke_test_joined_slot: joined.slot,
  next_client_command: launch
}, null, 2));

console.log("Control plane health: OK");
console.log("Matchmaking: ten players assigned to one 5v5 match.");
console.log("Agones adapter: local fake allocator returned the Rust authority endpoint.");
console.log("Signed join tickets: ten issued; Rust authority verified the first ticket.");
console.log("Rust authority join: accepted slot " + joined.slot + ".");
console.log("An unused ticket and client command were saved to .local-secrets/local-match.json.");
console.log("Client command: " + launch);
