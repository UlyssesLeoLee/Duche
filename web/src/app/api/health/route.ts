import { db } from "@/lib/db";
export const runtime = "nodejs";
export const dynamic = "force-dynamic";
export async function GET() {
  try {
    await db.query("SELECT 1");
    return Response.json({ status: "ok", service: "duche-control-plane", database: "ready", region: process.env.VERCEL_REGION ?? "local" });
  } catch (error) {
    return Response.json({ status: "degraded", service: "duche-control-plane", database: "unavailable", error: error instanceof Error ? error.message : "database error" }, { status: 503 });
  }
}