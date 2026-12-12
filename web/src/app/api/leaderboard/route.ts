import { db } from "@/lib/db";
export const runtime = "nodejs";
export const dynamic = "force-dynamic";
export async function GET() {
  const result = await db.query("SELECT id, display_name, rating, wins, losses, draws FROM players ORDER BY rating DESC, wins DESC LIMIT 50");
  return Response.json({ players: result.rows });
}