import { randomUUID, createHash } from "node:crypto";
import { db } from "@/lib/db";
import { readSession } from "@/lib/auth";
import { createJoinTicket } from "@/lib/tickets";
import { allocateAgonesGameServer } from "@/lib/agones";
import { expireStaleMatches } from "@/lib/matchmaking";
import { consumeRateLimit } from "@/lib/rate-limit";
export const runtime = "nodejs";
export const dynamic = "force-dynamic";
export const maxDuration = 30;
type QueuePlayer = { player_id: string; account_hash: string; rating: number; ranked: boolean; created_at: string };
function localEndpoint() {
  const value = process.env.DUCHE_LOCAL_GAME_SERVER_ENDPOINT;
  if (!value) return null;
  const split = value.lastIndexOf(":");
  if (split <= 0) throw new Error("DUCHE_LOCAL_GAME_SERVER_ENDPOINT must be host:port");
  const address = value.slice(0, split); const port = Number(value.slice(split + 1));
  if (!address || !Number.isInteger(port) || port < 1 || port > 65535) throw new Error("local endpoint is invalid");
  const udpPort = Number(process.env.DUCHE_LOCAL_GAME_SERVER_UDP_PORT ?? "7412");
  if (!Number.isInteger(udpPort) || udpPort < 1 || udpPort > 65535) throw new Error("local UDP endpoint port is invalid");
  return { address, port, udpPort };
}
async function activeMatch(playerId: string) {
  const result = await db.query(
    `SELECT m.id, m.status, m.server_address, m.server_port, m.server_udp_port, m.ranked, mp.slot
       FROM match_players mp JOIN matches m ON m.id = mp.match_id
      WHERE mp.player_id = $1 AND m.status IN ('allocating', 'ready', 'running')
      ORDER BY m.created_at DESC LIMIT 1`, [playerId]);
  return result.rows[0] ?? null;
}
function slotsForPlayer(playerId: string, players: QueuePlayer[]): number {
  const sorted = [...players].sort((a, b) => b.rating - a.rating);
  const slots = [0, 5, 1, 6, 2, 7, 3, 8, 4, 9];
  return slots[sorted.findIndex((player) => player.player_id === playerId)] ?? -1;
}
export async function POST(request: Request) {
  const session = await readSession(request);
  if (!session) return Response.json({ error: "unauthorized" }, { status: 401 });
  const rate = await consumeRateLimit("queue:" + session.playerId, 8, 60);
  if (!rate.allowed) return Response.json({ error: "rate limit exceeded", retry_after_seconds: rate.retryAfterSeconds }, { status: 429, headers: { "Retry-After": String(rate.retryAfterSeconds) } });
  let input: { ranked?: boolean; mode?: string; region?: string };
  try { input = await request.json(); } catch { input = {}; }
  const mode = input.mode ?? "ice_breakout_5v5";
  const region = input.region ?? process.env.DUCHE_DEFAULT_REGION ?? "asia-northeast1";
  const ranked = input.ranked ?? true;
  if (typeof ranked !== "boolean") return Response.json({ error: "ranked must be boolean" }, { status: 400 });
  if (mode !== "ice_breakout_5v5") return Response.json({ error: "unsupported mode" }, { status: 400 });
  if (region !== "asia-northeast1") return Response.json({ error: "region is not enabled yet" }, { status: 400 });

  await expireStaleMatches();
  const local = localEndpoint();
  if (local) return Response.json({
    status: "ready", local: true, mode, ranked: false, address: local.address, port: local.port, udp_port: local.udpPort, join_ticket: null,
    command: ["cargo", "run", "-p", "nemesis-client", "--", "--ice", "--online=" + local.address + ":" + local.port, "--udp=" + local.address + ":" + local.udpPort].join(" ")
  });

  const accountHash = createHash("sha256").update(session.accountToken).digest("hex");
  await db.query("INSERT INTO players (id, display_name, account_hash) VALUES ($1, $2, $3) ON CONFLICT (id) DO UPDATE SET display_name = EXCLUDED.display_name", [session.playerId, session.displayName, accountHash]);
  const existing = await activeMatch(session.playerId);
  if (existing?.status === "ready" && existing.server_address && existing.server_port && existing.server_udp_port) {
    const ticket = await createJoinTicket({ playerId: session.playerId, accountToken: session.accountToken, matchId: existing.id, slot: existing.slot, ranked: existing.ranked });
    return Response.json({ status: "ready", match_id: existing.id, address: existing.server_address, port: existing.server_port, udp_port: existing.server_udp_port, join_ticket: ticket });
  }
  if (existing) return Response.json({ status: existing.status, match_id: existing.id });

  const client = await db.connect();
  let selected: QueuePlayer[] = [];
  let matchId: string | null = null;
  let matchRanked = ranked;
  try {
    await client.query("BEGIN");
    await client.query(
      `INSERT INTO match_queue (player_id, mode, region, rating, status, ranked)
       VALUES ($1, $2, $3, COALESCE((SELECT rating FROM players WHERE id = $1), 1000), 'queued', $4)
       ON CONFLICT (player_id) DO UPDATE SET mode = EXCLUDED.mode, region = EXCLUDED.region, status = 'queued', ranked = EXCLUDED.ranked, created_at = CASE WHEN (match_queue.mode, match_queue.region, match_queue.ranked) IS DISTINCT FROM (EXCLUDED.mode, EXCLUDED.region, EXCLUDED.ranked) THEN NOW() ELSE match_queue.created_at END`,
      [session.playerId, mode, region, ranked]);
    const anchorResult = await client.query(
      `SELECT q.player_id, p.account_hash, p.rating, q.ranked, q.created_at
         FROM match_queue q JOIN players p ON p.id = q.player_id
        WHERE q.mode = $1 AND q.region = $2 AND q.status = 'queued'
        ORDER BY q.created_at ASC LIMIT 1 FOR UPDATE SKIP LOCKED`, [mode, region]);
    if (anchorResult.rows.length === 0) {
      await client.query("COMMIT");
      return Response.json({ status: "queued", queue_position: 1 });
    }
    const anchor = anchorResult.rows[0] as QueuePlayer;
    matchRanked = anchor.ranked;
    const waitedMs = Math.max(0, Date.now() - new Date(anchor.created_at).getTime());
    const ratingTolerance = Math.min(600, 250 + Math.floor(waitedMs / 10_000) * 50);
    const others = await client.query(
      `SELECT q.player_id, p.account_hash, p.rating, q.ranked, q.created_at
         FROM match_queue q JOIN players p ON p.id = q.player_id
        WHERE q.mode = $1 AND q.region = $2 AND q.status = 'queued' AND q.ranked = $3
          AND q.player_id <> $4 AND p.rating BETWEEN $5 AND $6
        ORDER BY ABS(p.rating - $7), q.created_at ASC LIMIT 9 FOR UPDATE SKIP LOCKED`,
      [mode, region, anchor.ranked, anchor.player_id, anchor.rating - ratingTolerance, anchor.rating + ratingTolerance, anchor.rating]);
    selected = [anchor, ...(others.rows as QueuePlayer[])];
    if (selected.length < 10) {
      const count = await client.query("SELECT COUNT(*)::int AS count FROM match_queue WHERE mode = $1 AND region = $2 AND ranked = $3 AND status = 'queued'", [mode, region, anchor.ranked]);
      await client.query("COMMIT");
      return Response.json({ status: "queued", queue_position: count.rows[0].count });
    }
    matchId = randomUUID();
    await client.query("INSERT INTO matches (id, mode, region, status, ranked) VALUES ($1, $2, $3, 'allocating', $4)", [matchId, mode, region, anchor.ranked]);
    const sorted = [...selected].sort((a, b) => b.rating - a.rating);
    const slots = [0, 5, 1, 6, 2, 7, 3, 8, 4, 9];
    const ids: string[] = [];
    for (let index = 0; index < sorted.length; index++) {
      const player = sorted[index]; ids.push(player.player_id);
      await client.query("INSERT INTO match_players (match_id, player_id, slot, account_hash) VALUES ($1, $2, $3, $4)", [matchId, player.player_id, slots[index], player.account_hash]);
    }
    await client.query("UPDATE match_queue SET status = 'allocating' WHERE player_id = ANY($1::uuid[])", [ids]);
    await client.query("COMMIT");
  } catch (error) {
    await client.query("ROLLBACK").catch(() => undefined);
    return Response.json({ error: error instanceof Error ? error.message : "matchmaking failed" }, { status: 500 });
  } finally { client.release(); }

  if (!matchId) return Response.json({ status: "queued" });
  let allocation: { address: string; port: number; udpPort: number };
  try { allocation = await allocateAgonesGameServer(); }
  catch (error) {
    await db.query("UPDATE matches SET status = 'failed' WHERE id = $1", [matchId]);
    await db.query("UPDATE match_queue SET status = 'queued' WHERE player_id = ANY($1::uuid[])", [selected.map((p) => p.player_id)]);
    await db.query("DELETE FROM match_players WHERE match_id = $1", [matchId]);
    return Response.json({ error: error instanceof Error ? error.message : "server allocation failed" }, { status: 503 });
  }
  await db.query("UPDATE matches SET status = 'ready', server_address = $2, server_port = $3, server_udp_port = $4 WHERE id = $1", [matchId, allocation.address, allocation.port, allocation.udpPort]);
  await db.query("DELETE FROM match_queue WHERE player_id = ANY($1::uuid[])", [selected.map((p) => p.player_id)]);
  const slot = slotsForPlayer(session.playerId, selected);
  if (slot < 0) return Response.json({ status: "queued" });
  const ticket = await createJoinTicket({ playerId: session.playerId, accountToken: session.accountToken, matchId, slot, ranked: matchRanked });
  return Response.json({ status: "ready", match_id: matchId, address: allocation.address, port: allocation.port, udp_port: allocation.udpPort, join_ticket: ticket });
}