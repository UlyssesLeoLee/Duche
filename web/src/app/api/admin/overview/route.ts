import { timingSafeEqual } from "node:crypto";
import { db } from "@/lib/db";

export const runtime = "nodejs";
export const dynamic = "force-dynamic";
export const maxDuration = 15;

function authorized(request: Request): boolean {
  const expected = process.env.DUCHE_ADMIN_TOKEN ?? "";
  const supplied = (request.headers.get("authorization") ?? "").replace(/^Bearer\s+/i, "");
  if (expected.length < 32 || supplied.length !== expected.length) return false;
  return timingSafeEqual(Buffer.from(supplied), Buffer.from(expected));
}

export async function GET(request: Request) {
  if (!authorized(request)) return Response.json({ error: "unauthorized" }, { status: 401 });
  try {
    const [players, queued, active, recent, statuses, matches] = await Promise.all([
      db.query("SELECT COUNT(*)::int AS count FROM players"),
      db.query("SELECT COUNT(*)::int AS count FROM match_queue WHERE status = 'queued'"),
      db.query("SELECT COUNT(*)::int AS count FROM matches WHERE status IN ('allocating','ready','running')"),
      db.query("SELECT COUNT(*)::int AS count FROM matches WHERE created_at >= NOW() - INTERVAL '24 hours'"),
      db.query("SELECT status, COUNT(*)::int AS count FROM matches GROUP BY status ORDER BY status"),
      db.query(
        "SELECT m.id::text, m.mode, m.region, m.status, m.ranked, m.result, m.created_at, m.finished_at, " +
        "COUNT(mp.player_id)::int AS participants FROM matches m " +
        "LEFT JOIN match_players mp ON mp.match_id = m.id " +
        "GROUP BY m.id ORDER BY m.created_at DESC LIMIT 20"
      )
    ]);
    return Response.json({
      generated_at: new Date().toISOString(),
      region: process.env.VERCEL_REGION ?? "local",
      counts: {
        players: players.rows[0].count,
        queued_players: queued.rows[0].count,
        active_matches: active.rows[0].count,
        matches_last_24h: recent.rows[0].count
      },
      matches_by_status: statuses.rows,
      recent_matches: matches.rows
    }, { headers: { "Cache-Control": "no-store" } });
  } catch {
    return Response.json({ error: "operations overview unavailable" }, { status: 503 });
  }
}
