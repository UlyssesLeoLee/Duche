import { readdir, readFile } from "node:fs/promises";
import path from "node:path";
import { fileURLToPath } from "node:url";
import pg from "pg";

const connectionString = process.env.DATABASE_URL;
if (!connectionString) throw new Error("DATABASE_URL is required");
const sqlDirectory = fileURLToPath(new URL("../sql/", import.meta.url));
const migrations = (await readdir(sqlDirectory))
  .filter((name) => /^\d+_[a-z0-9_-]+\.sql$/i.test(name))
  .sort((a, b) => a.localeCompare(b, "en"));

const pool = new pg.Pool({
  connectionString,
  ssl: connectionString.includes("sslmode=require") ? { rejectUnauthorized: true } : undefined
});
try {
  for (const migration of migrations) {
    const sql = await readFile(path.join(sqlDirectory, migration), "utf8");
    await pool.query(sql);
    process.stdout.write("Applied idempotent schema: " + migration + "\n");
  }
  process.stdout.write("Duche database schema is up to date.\n");
} finally {
  await pool.end();
}
