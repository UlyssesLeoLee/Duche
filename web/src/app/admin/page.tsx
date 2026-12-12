"use client";

import { useState } from "react";

type Overview = {
  generated_at: string;
  region: string;
  counts: { players: number; queued_players: number; active_matches: number; matches_last_24h: number };
  matches_by_status: Array<{ status: string; count: number }>;
  recent_matches: Array<{ id: string; mode: string; region: string; status: string; ranked: boolean; result: string | null; participants: number; created_at: string }>;
};

export default function AdminPage() {
  const [token, setToken] = useState("");
  const [data, setData] = useState<Overview | null>(null);
  const [error, setError] = useState("");
  const [busy, setBusy] = useState(false);

  async function refresh() {
    setBusy(true);
    setError("");
    try {
      const response = await fetch("/api/admin/overview", {
        headers: { authorization: "Bearer " + token },
        cache: "no-store"
      });
      const body = await response.json();
      if (!response.ok) throw new Error(body.error ?? "Unable to load operations overview");
      setData(body as Overview);
    } catch (reason) {
      setData(null);
      setError(reason instanceof Error ? reason.message : "Request failed");
    } finally {
      setBusy(false);
    }
  }

  return (
    <main className="shell">
      <header className="topbar">
        <a className="brand" href="/"><span className="brand-mark">D</span><span><strong>DUCHE</strong><small>OPERATIONS</small></span></a>
        <a href="/">Back to control plane</a>
      </header>
      <section className="hero">
        <div className="eyebrow">SECURE OPERATIONS CONSOLE</div>
        <h1>Match <em>Control.</em></h1>
        <p>Operational overview for player accounts, queue depth, active matches and recent match outcomes. The API returns aggregate data only.</p>
        <div className="actions">
          <input aria-label="Admin access token" type="password" autoComplete="off" placeholder="DUCHE_ADMIN_TOKEN" value={token} onChange={(event) => setToken(event.target.value)} />
          <button className="primary" onClick={refresh} disabled={busy || token.length < 32}>{busy ? "Loading…" : "Load operations"}</button>
        </div>
        {error && <p role="alert">{error}</p>}
      </section>
      {data && <>
        <section className="grid">
          {[
            ["Players", data.counts.players],
            ["Queued", data.counts.queued_players],
            ["Active matches", data.counts.active_matches],
            ["Matches · 24h", data.counts.matches_last_24h]
          ].map(([label, value]) => (
            <article className="panel" key={label}><div className="panel-kicker">{label}</div><h2>{Number(value).toLocaleString()}</h2></article>
          ))}
        </section>
        <section className="result">
          <div className="panel-kicker">MATCH STATUS</div>
          <pre>{JSON.stringify(data.matches_by_status, null, 2)}</pre>
        </section>
        <section className="result">
          <div className="panel-kicker">RECENT MATCHES · {data.region}</div>
          <div className="admin-table-wrap">
            <table className="admin-table">
              <thead><tr><th>Match</th><th>Status</th><th>Mode</th><th>Players</th><th>Result</th><th>Created</th></tr></thead>
              <tbody>{data.recent_matches.map((match) => (
                <tr key={match.id}>
                  <td><code>{match.id.slice(0, 8)}</code></td><td>{match.status}</td><td>{match.mode}</td>
                  <td>{match.participants}/10</td><td>{match.result ?? "—"}</td>
                  <td>{new Date(match.created_at).toLocaleString()}</td>
                </tr>
              ))}</tbody>
            </table>
          </div>
          <small>Updated {new Date(data.generated_at).toLocaleString()}. Refresh to fetch current data.</small>
        </section>
      </>}
    </main>
  );
}
