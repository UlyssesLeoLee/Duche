import { db } from "@/lib/db";

export async function expireStaleMatches(): Promise<number> {
  const client = await db.connect();
  try {
    await client.query("BEGIN");
    const stale = await client.query(
      `SELECT id, mode, region, ranked
         FROM matches
        WHERE (status = 'allocating' AND created_at < NOW() - INTERVAL '2 minutes')
           OR (status = 'ready' AND created_at < NOW() - INTERVAL '10 minutes')
           OR (status = 'running' AND created_at < NOW() - INTERVAL '60 minutes')
        ORDER BY created_at ASC
        LIMIT 20
        FOR UPDATE SKIP LOCKED`
    );
    for (const match of stale.rows) {
      await client.query("UPDATE matches SET status = 'failed' WHERE id = $1", [match.id]);
      await client.query(
        `INSERT INTO match_queue (player_id, mode, region, rating, status, ranked, created_at)
         SELECT mp.player_id, $2, $3, p.rating, 'queued', $4, NOW()
           FROM match_players mp JOIN players p ON p.id = mp.player_id
          WHERE mp.match_id = $1
         ON CONFLICT (player_id) DO UPDATE
           SET mode = EXCLUDED.mode, region = EXCLUDED.region, rating = EXCLUDED.rating,
               status = 'queued', ranked = EXCLUDED.ranked, created_at = NOW()`,
        [match.id, match.mode, match.region, match.ranked]
      );
    }
    await client.query("COMMIT");
    return stale.rows.length;
  } catch (error) {
    await client.query("ROLLBACK").catch(() => undefined);
    throw error;
  } finally {
    client.release();
  }
}
