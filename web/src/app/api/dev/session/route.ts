import { createHash, randomBytes, randomUUID } from "node:crypto";
import { db } from "@/lib/db";
import { createSessionToken } from "@/lib/auth";
export const runtime = "nodejs";
export const dynamic = "force-dynamic";
export async function POST() {
  if (process.env.NODE_ENV === "production" || process.env.DUCHE_DEV_AUTH_ENABLED !== "1") return Response.json({ error: "development authentication is disabled" }, { status: 404 });
  const playerId = randomUUID();
  const accountToken = randomBytes(32).toString("hex");
  const accountHash = createHash("sha256").update(accountToken).digest("hex");
  const displayName = "Local Racer " + playerId.slice(0, 6);
  await db.query("INSERT INTO players (id, display_name, account_hash) VALUES ($1, $2, $3) ON CONFLICT (id) DO NOTHING", [playerId, displayName, accountHash]);
  const accessToken = await createSessionToken({ playerId, accountToken, displayName });
  return Response.json({ access_token: accessToken, token_type: "Bearer", expires_in: 7200, player: { id: playerId, display_name: displayName } });
}