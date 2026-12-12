import { createHmac, timingSafeEqual } from "node:crypto";
import { db } from "@/lib/db";
export const runtime = "nodejs";
export const dynamic = "force-dynamic";
export const maxDuration = 15;
export async function POST(request: Request) {
  const secret = process.env.DUCHE_RESULT_WEBHOOK_SECRET ?? "";
  if (secret.length < 32) return Response.json({ error: "match webhook is not configured" }, { status: 503 });
  const body = await request.text();
  const supplied = (request.headers.get("x-duche-signature") ?? "").replace(/^sha256=/, "");
  const expected = createHmac("sha256", secret).update(body).digest("hex");
  const suppliedBytes = Buffer.from(supplied, "hex"); const expectedBytes = Buffer.from(expected, "hex");
  if (suppliedBytes.length !== expectedBytes.length || !timingSafeEqual(suppliedBytes, expectedBytes)) return Response.json({ error: "invalid signature" }, { status: 401 });
  let payload: { match_id?: string };
  try { payload = JSON.parse(body) as { match_id?: string }; } catch { return Response.json({ error: "invalid JSON" }, { status: 400 }); }
  if (!payload.match_id) return Response.json({ error: "match_id is required" }, { status: 400 });
  const result = await db.query(
    "UPDATE matches SET status = 'running' WHERE id = $1 AND status = 'ready' RETURNING id",
    [payload.match_id]
  );
  if (result.rowCount === 1) return Response.json({ status: "running", match_id: payload.match_id });
  const existing = await db.query("SELECT status FROM matches WHERE id = $1", [payload.match_id]);
  if (existing.rows[0]?.status === "running") return Response.json({ status: "already_running", match_id: payload.match_id });
  return Response.json({ error: "match is not in ready state" }, { status: 409 });
}
