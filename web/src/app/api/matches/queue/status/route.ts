import { db } from "@/lib/db";
import { readSession } from "@/lib/auth";
import { createJoinTicket } from "@/lib/tickets";
import { expireStaleMatches } from "@/lib/matchmaking";
import { consumeRateLimit } from "@/lib/rate-limit";
export const runtime = "nodejs";
export const dynamic = "force-dynamic";
export async function GET(request: Request) {
  const session = await readSession(request);
  if (!session) return Response.json({ error: "unauthorized" }, { status: 401 });
  const rate = await consumeRateLimit("status:" + session.playerId, 30, 60);
  if (!rate.allowed) return Response.json({ error: "rate limit exceeded", retry_after_seconds: rate.retryAfterSeconds }, { status: 429, headers: { "Retry-After": String(rate.retryAfterSeconds) } });
  await expireStaleMatches();
  const local = process.env.DUCHE_LOCAL_GAME_SERVER_ENDPOINT;
  if (local) {
    const split = local.lastIndexOf(":");
    return Response.json({ status: "ready", local: true, address: local.slice(0, split), port: Number(local.slice(split + 1)), udp_port: Number(process.env.DUCHE_LOCAL_GAME_SERVER_UDP_PORT ?? "7412"), join_ticket: null });
  }
  const result = await db.query(
    `SELECT m.id, m.status, m.server_address, m.server_port, m.server_udp_port, m.ranked, mp.slot
       FROM match_players mp JOIN matches m ON m.id = mp.match_id
      WHERE mp.player_id = $1 AND m.status IN ('allocating', 'ready', 'running') ORDER BY m.created_at DESC LIMIT 1`, [session.playerId]);
  if (result.rows.length > 0) {
    const match = result.rows[0];
    if ((match.status === "ready" || match.status === "running") && match.server_address && match.server_port && match.server_udp_port) {
      const ticket = await createJoinTicket({ playerId: session.playerId, accountToken: session.accountToken, matchId: match.id, slot: match.slot, ranked: match.ranked });
      return Response.json({ status: "ready", match_id: match.id, address: match.server_address, port: match.server_port, udp_port: match.server_udp_port, join_ticket: ticket });
    }
    return Response.json({ status: match.status, match_id: match.id });
  }
  const queued = await db.query("SELECT created_at, mode, region, ranked FROM match_queue WHERE player_id = $1 AND status = 'queued'", [session.playerId]);
  if (queued.rows.length === 0) return Response.json({ status: "not_queued" });
  const position = await db.query("SELECT COUNT(*)::int AS count FROM match_queue WHERE mode = $1 AND region = $2 AND ranked = $3 AND status = 'queued' AND created_at <= $4", [queued.rows[0].mode, queued.rows[0].region, queued.rows[0].ranked, queued.rows[0].created_at]);
  return Response.json({ status: "queued", queue_position: position.rows[0].count });
}