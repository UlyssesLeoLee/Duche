"use client";
import { useState } from "react";
type ApiResult = Record<string, unknown>;
export default function Home() {
  const [token, setToken] = useState(""); const [player, setPlayer] = useState("");
  const [result, setResult] = useState<ApiResult | null>(null); const [health, setHealth] = useState("checking"); const [busy, setBusy] = useState(false);
  async function checkHealth() {
    try { const response = await fetch("/api/health", { cache: "no-store" }); const data = await response.json(); setHealth(response.ok ? "online" : "degraded"); setResult(data); }
    catch { setHealth("offline"); }
  }
  async function createLocalSession() {
    setBusy(true);
    try { const response = await fetch("/api/dev/session", { method: "POST" }); const data = await response.json(); if (!response.ok) throw new Error(String(data.error ?? "session failed")); setToken(String(data.access_token)); setPlayer(String(data.player?.display_name ?? "Local player")); setResult(data); }
    catch (error) { setResult({ error: error instanceof Error ? error.message : "session failed" }); }
    finally { setBusy(false); }
  }
  async function queueMatch() {
    if (!token) return; setBusy(true);
    try { const response = await fetch("/api/matches/queue", { method: "POST", headers: { "content-type": "application/json", authorization: "Bearer " + token }, body: JSON.stringify({ mode: "ice_breakout_5v5", ranked: false }) }); setResult(await response.json()); }
    catch (error) { setResult({ error: error instanceof Error ? error.message : "queue failed" }); }
    finally { setBusy(false); }
  }
  async function checkQueue() {
    if (!token) return; const response = await fetch("/api/matches/queue/status", { headers: { authorization: "Bearer " + token }, cache: "no-store" }); setResult(await response.json());
  }
  const command = typeof result?.command === "string" ? result.command :
    typeof result?.address === "string" && typeof result?.port === "number" ?
      "cargo run -p nemesis-client -- --ice --online=" + result.address + ":" + result.port +
      (typeof result?.udp_port === "number" ? " --udp=" + result.address + ":" + result.udp_port : "") + (typeof result?.join_ticket === "string" ? " --ranked --join-ticket=" + result.join_ticket : "") : "";
  return <main className="shell">
    <header className="topbar"><div className="brand"><span className="brand-mark">D</span><div><strong>DUCHE</strong><small>CONTROL PLANE</small></div></div><div className={"status " + health}><span /> API {health.toUpperCase()}</div></header>
    <section className="hero"><div className="eyebrow">MULTIPLAYER OPERATIONS</div><h1>One arena.<br /><em>Ten drivers.</em></h1><p>Local front-end and backend smoke test for the Rust authority, Vercel control plane, matchmaking and Agones allocation path.</p><div className="actions"><button className="primary" onClick={checkHealth}>Check services</button><button onClick={createLocalSession} disabled={busy}>Create local test session</button></div></section>
    <section className="grid">
      <article className="panel"><div className="panel-kicker">01 / IDENTITY</div><h2>Player session</h2><p>Development-only identity. Production must use the configured trusted identity provider.</p><div className="value">{player || "No local session"}</div><button onClick={createLocalSession} disabled={busy}>Create session</button></article>
      <article className="panel"><div className="panel-kicker">02 / MATCHMAKING</div><h2>Ice Breakout 5v5</h2><p>Local mode returns the host game-server endpoint. Cloud mode queues ten players and allocates one Agones GameServer.</p><div className="actions"><button className="primary" onClick={queueMatch} disabled={!token || busy}>Queue / allocate</button><button onClick={checkQueue} disabled={!token || busy}>Check status</button></div></article>
    </section>
    {command && <section className="command"><div className="panel-kicker">CLIENT LAUNCH COMMAND</div><code>{command}</code><button onClick={() => navigator.clipboard.writeText(command)}>Copy command</button></section>}
    <section className="result"><div className="panel-kicker">LIVE RESPONSE</div><pre>{JSON.stringify(result ?? { message: "Run a service check or create a local session." }, null, 2)}</pre></section>
    <footer>DUCHE / RUST AUTHORITY · LOCAL MODE DOES NOT REQUIRE GKE OR VERCEL CREDENTIALS · <a href="/admin">OPERATIONS CONSOLE</a></footer>
  </main>;
}