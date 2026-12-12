import net from "node:net";
import dgram from "node:dgram";
import { mkdir, writeFile } from "node:fs/promises";
import { performance } from "node:perf_hooks";

const base = (process.env.DUCHE_WEB_URL ?? "http://127.0.0.1:3000").replace(/\/$/, "");
const host = process.env.DUCHE_GAME_HOST ?? "127.0.0.1";
const port = Number(process.env.DUCHE_GAME_PORT ?? "7411");
const udpPortDefault = Number(process.env.DUCHE_GAME_UDP_PORT ?? "7412");
const durationMs = Math.max(3000, Number(process.env.DUCHE_SOAK_SECONDS ?? "8") * 1000);
const delay = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

async function api(path, init) {
  const response = await fetch(base + path, init);
  const body = await response.json();
  if (!response.ok) throw new Error(path + " returned " + response.status + ": " + JSON.stringify(body));
  return body;
}

function channel(socket) {
  let buffer = "";
  let failure = null;
  const queued = [];
  const waiters = [];
  const fail = (error) => {
    failure = error;
    while (waiters.length) waiters.shift().reject(error);
  };
  socket.on("data", (chunk) => {
    buffer += chunk.toString("utf8");
    if (buffer.length > 1_000_000) {
      socket.destroy(new Error("game-server frame buffer exceeded 1 MB"));
      return;
    }
    for (;;) {
      const end = buffer.indexOf("\n");
      if (end < 0) break;
      const line = buffer.slice(0, end);
      buffer = buffer.slice(end + 1);
      if (!line.trim()) continue;
      let value;
      try { value = JSON.parse(line); }
      catch { socket.destroy(new Error("game server returned invalid JSON")); return; }
      const waiter = waiters.shift();
      if (waiter) waiter.resolve(value);
      else queued.push(value);
    }
  });
  socket.on("error", fail);
  socket.on("close", () => { if (!failure) fail(new Error("game-server socket closed")); });
  return () => {
    if (queued.length) return Promise.resolve(queued.shift());
    if (failure) return Promise.reject(failure);
    return new Promise((resolve, reject) => waiters.push({ resolve, reject }));
  };
}

async function connectPlayer(ticket, udpPort) {
  const socket = net.createConnection({ host, port });
  socket.setNoDelay(true);
  socket.setTimeout(5000, () => socket.destroy(new Error("game-server response timed out")));
  const next = channel(socket);
  await new Promise((resolve, reject) => {
    socket.once("connect", resolve);
    socket.once("error", reject);
  });
  socket.write(JSON.stringify({
    Join: { version: 4, role: "Ares", room: null, resume: null, account: null, ranked: false, ticket }
  }) + "\n");
  const reply = await next();
  if (!reply.Joined) {
    socket.destroy();
    throw new Error("server rejected one of ten signed join tickets: " + JSON.stringify(reply));
  }
  const udp = dgram.createSocket("udp4");
  await new Promise((resolve, reject) => {
    const onConnect = () => { udp.off("error", onError); resolve(); };
    const onError = (error) => { udp.off("connect", onConnect); reject(error); };
    udp.once("connect", onConnect);
    udp.once("error", onError);
    udp.connect(udpPort, host);
  });
  return { socket, next, udp, token: reply.Joined.token, room: reply.Joined.room, slot: reply.Joined.slot, seq: 0, udpSeq: 0, firstTick: null, lastTick: null, samples: [] };
}

const input = {
  drive: { x: 0.12, z: 0.08 }, boost: false, ram: false, shield: false,
  tow: false, tow_enemy: false, repair: false, nitro: false, target: null,
  ping: false, extra: [false, false, false, false], aim: null,
  swap: null, forge: null, fuse: null, choice: null
};

async function sample(client, requireStarted = true) {
  client.seq += 1;
  client.udpSeq += 1;
  const started = performance.now();
  const packet = Buffer.from(JSON.stringify({ version: 4, room: client.room, slot: client.slot, token: client.token, seq: client.udpSeq, input }));
  await new Promise((resolve, reject) => client.udp.send(packet, (error) => error ? reject(error) : resolve()));
  await delay(12);
  let reply = null;
  let snapshot = null;
  for (let attempt = 0; attempt < 4; attempt++) {
    client.socket.write(JSON.stringify("Snapshot") + "\n");
    reply = await client.next();
    snapshot = reply.Snapshot;
    if (snapshot && snapshot.ack >= client.udpSeq) break;
    await delay(5);
  }
  const elapsed = performance.now() - started;
  if (!snapshot || snapshot.ack < client.udpSeq || snapshot.world?.cars?.length !== 10) {
    throw new Error("invalid authoritative snapshot: " + JSON.stringify(reply).slice(0, 500));
  }
  if (snapshot.humans !== 10 || (requireStarted && !snapshot.started)) {
    throw new Error("expected a live 10-human match, received humans=" + snapshot.humans + ", started=" + snapshot.started);
  }
  const tick = snapshot.world.tick;
  if (client.firstTick === null) client.firstTick = tick;
  client.lastTick = tick;
  client.samples.push(elapsed);
  return { elapsed, tick };
}

function percentile(values, p) {
  const sorted = [...values].sort((a, b) => a - b);
  return sorted[Math.min(sorted.length - 1, Math.floor((sorted.length - 1) * p))] ?? 0;
}

let clients = [];
try {
  const health = await api("/api/health");
  if (health.status !== "ok") throw new Error("control plane is unhealthy");

  const players = await Promise.all(Array.from({ length: 10 }, () => api("/api/dev/session", { method: "POST" })));
  for (const session of players) {
    await api("/api/matches/queue", {
      method: "POST",
      headers: { authorization: "Bearer " + session.access_token, "content-type": "application/json" },
      body: JSON.stringify({ mode: "ice_breakout_5v5", ranked: false, region: "asia-northeast1" })
    });
  }

  const tickets = [];
  for (const session of players) {
    const status = await api("/api/matches/queue/status", {
      headers: { authorization: "Bearer " + session.access_token },
      cache: "no-store"
    });
    if (status.status !== "ready" || typeof status.join_ticket !== "string" || !Number.isInteger(status.udp_port ?? udpPortDefault)) {
      throw new Error("all ten players must receive a signed join ticket; got " + JSON.stringify(status));
    }
    tickets.push({ ticket: status.join_ticket, udpPort: status.udp_port ?? udpPortDefault });
  }

  clients = await Promise.all(tickets.map((entry) => connectPlayer(entry.ticket, entry.udpPort)));
  const slots = clients.map((client) => client.slot);
  if (new Set(slots).size !== 10 || slots.some((slot) => slot < 0 || slot > 9)) {
    throw new Error("server did not assign ten unique authoritative seats: " + slots.join(","));
  }

  let ready = false;
  for (let attempt = 0; attempt < 30 && !ready; attempt++) {
    const snapshots = await Promise.all(clients.map((client) => sample(client, false)));
    ready = snapshots.every((s) => s.tick > 0);
    if (!ready) await delay(35);
  }
  if (!ready) throw new Error("10-player room did not start its authoritative simulation");

  const deadline = Date.now() + durationMs;
  await Promise.all(clients.map(async (client) => {
    while (Date.now() < deadline) await sample(client);
  }));

  const rtts = clients.flatMap((client) => client.samples);
  const elapsedSeconds = durationMs / 1000;
  const tickRates = clients.map((client) => Math.max(0, client.lastTick - client.firstTick) / elapsedSeconds);
  const result = {
    status: "passed",
    players: 10,
    unique_slots: [...slots].sort((a, b) => a - b),
    simulation_tick_hz_min: Math.min(...tickRates),
    simulation_tick_hz_max: Math.max(...tickRates),
    client_snapshot_rtt_ms: {
      samples: rtts.length,
      p50: Number(percentile(rtts, 0.50).toFixed(2)),
      p95: Number(percentile(rtts, 0.95).toFixed(2)),
      p99: Number(percentile(rtts, 0.99).toFixed(2)),
      max: Number(Math.max(...rtts).toFixed(2))
    },
    transport: "sequenced authenticated UDP input + TCP snapshot/control",
    duration_seconds: elapsedSeconds
  };
  if (result.simulation_tick_hz_min < 30) {
    throw new Error("authoritative simulation fell below 30 Hz under ten-player load: " + JSON.stringify(result));
  }
  if (result.client_snapshot_rtt_ms.samples < 400 || result.client_snapshot_rtt_ms.p95 > 250) {
    throw new Error("ten-player snapshot transport exceeded its throughput/latency guardrail: " + JSON.stringify(result));
  }
  await mkdir("e2e-report", { recursive: true });
  await writeFile("e2e-report/ten-player-soak.json", JSON.stringify(result, null, 2));
  console.log(JSON.stringify(result, null, 2));
} finally {
  for (const client of clients) { client.socket.destroy(); client.udp?.close(); }
}
