import { db } from "@/lib/db";

type RateLimitRow = { request_count: number; window_started_at: Date | string };

export async function consumeRateLimit(bucket: string, limit: number, windowSeconds: number) {
  if (!bucket || !Number.isInteger(limit) || limit < 1 || !Number.isInteger(windowSeconds) || windowSeconds < 1) {
    throw new Error("invalid rate-limit configuration");
  }
  const result = await db.query<RateLimitRow>(
    "INSERT INTO api_rate_limits (bucket_key, window_started_at, request_count, updated_at) " +
    "VALUES ($1, NOW(), 1, NOW()) " +
    "ON CONFLICT (bucket_key) DO UPDATE SET " +
    "request_count = CASE WHEN api_rate_limits.window_started_at <= NOW() - ($2::int * INTERVAL '1 second') " +
    "THEN 1 ELSE api_rate_limits.request_count + 1 END, " +
    "window_started_at = CASE WHEN api_rate_limits.window_started_at <= NOW() - ($2::int * INTERVAL '1 second') " +
    "THEN NOW() ELSE api_rate_limits.window_started_at END, updated_at = NOW() " +
    "RETURNING request_count, window_started_at",
    [bucket, windowSeconds]
  );
  const row = result.rows[0];
  const elapsed = Math.max(0, (Date.now() - new Date(row.window_started_at).getTime()) / 1000);
  return {
    allowed: row.request_count <= limit,
    remaining: Math.max(0, limit - row.request_count),
    retryAfterSeconds: Math.max(1, Math.ceil(windowSeconds - elapsed))
  };
}
