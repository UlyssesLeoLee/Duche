import { createHmac, timingSafeEqual } from "node:crypto";
import { db } from "@/lib/db";
export const runtime = "nodejs";
export const dynamic = "force-dynamic";
export const maxDuration = 30;
type MatchResult = { match_id: string; account_hashes: string[]; result: "blue" | "red" | "draw" };
export async function POST(request: Request) {
  const secret = process.env.DUCHE_RESULT_WEBHOOK_SECRET ?? "";
  if (secret.length < 32) return Response.json({ error: "result webhook is not configured" }, { status: 503 });
  const body = await request.text();
  const supplied = (request.headers.get("x-duche-signature") ?? "").replace(/^sha256=/, "");
  const expected = createHmac("sha256", secret).update(body).digest("hex");
  const suppliedBytes = Buffer.from(supplied, "hex"); const expectedBytes = Buffer.from(expected, "hex");
  if (suppliedBytes.length !== expectedBytes.length || !timingSafeEqual(suppliedBytes, expectedBytes)) return Response.json({ error: "invalid signature" }, { status: 401 });
  let payload: MatchResult;
  try { payload = JSON.parse(body) as MatchResult; } catch { return Response.json({ error: "invalid JSON" }, { status: 400 }); }
  if (!payload.match_id || !Array.isArray(payload.account_hashes) || payload.account_hashes.length !== 10 || !["blue", "red", "draw"].includes(payload.result)) return Response.json({ error: "invalid match result payload" }, { status: 400 });
  const client = await db.connect();
  try {
    await client.query("BEGIN");
    const matchResult = await client.query("SELECT id, ranked, status FROM matches WHERE id = $1 FOR UPDATE", [payload.match_id]);
    if (matchResult.rows.length !== 1) { await client.query("ROLLBACK"); return Response.json({ error: "match not found" }, { status: 404 }); }
    if (matchResult.rows[0].status === "finished") { await client.query("COMMIT"); return Response.json({ status: "already_processed" }); }
    const participants = await client.query(
      `SELECT p.id, p.rating, mp.slot, mp.account_hash FROM match_players mp JOIN players p ON p.id = mp.player_id WHERE mp.match_id = $1 ORDER BY mp.slot FOR UPDATE OF p`, [payload.match_id]);
    if (participants.rows.length !== 10) { await client.query("ROLLBACK"); return Response.json({ error: "match participant count mismatch" }, { status: 409 }); }
    const storedHashes = participants.rows.map((row) => row.account_hash);
    if (matchResult.rows[0].ranked && payload.account_hashes.some((hash) => !hash)) { await client.query("ROLLBACK"); return Response.json({ error: "ranked match is missing a human participant" }, { status: 409 }); }
    if (storedHashes.some((hash: string, index: number) => payload.account_hashes[index] !== "" && hash !== payload.account_hashes[index])) { await client.query("ROLLBACK"); return Response.json({ error: "match participant signature mismatch" }, { status: 409 }); }
    if (matchResult.rows[0].ranked) {
      const blue = participants.rows.filter((row) => row.slot < 5); const red = participants.rows.filter((row) => row.slot >= 5);
      const avgBlue = blue.reduce((sum, row) => sum + row.rating, 0) / 5; const avgRed = red.reduce((sum, row) => sum + row.rating, 0) / 5;
      const expectedBlue = 1 / (1 + Math.pow(10, (avgRed - avgBlue) / 400));
      const actualBlue = payload.result === "blue" ? 1 : payload.result === "red" ? 0 : 0.5;
      const delta = Math.round(32 * (actualBlue - expectedBlue));
      for (const player of participants.rows) {
        const won = payload.result === "draw" ? null : (player.slot < 5) === (payload.result === "blue");
        const change = payload.result === "draw" ? 0 : (player.slot < 5 ? delta : -delta);
        await client.query(
          `UPDATE players SET rating = GREATEST(0, rating + $2), wins = wins + CASE WHEN $3::boolean THEN 1 ELSE 0 END, losses = losses + CASE WHEN $4::boolean THEN 1 ELSE 0 END, draws = draws + CASE WHEN $5::boolean THEN 1 ELSE 0 END WHERE id = $1`,
          [player.id, change, won === true, won === false && payload.result !== "draw", payload.result === "draw"]);
      }
    }
    await client.query("UPDATE matches SET status = 'finished', result = $2, finished_at = NOW() WHERE id = $1", [payload.match_id, payload.result]);
    await client.query("COMMIT");
    return Response.json({ status: "processed", match_id: payload.match_id });
  } catch (error) {
    await client.query("ROLLBACK").catch(() => undefined);
    return Response.json({ error: error instanceof Error ? error.message : "result processing failed" }, { status: 500 });
  } finally { client.release(); }
}