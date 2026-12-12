import { readFile } from "node:fs/promises";
import pg from "pg";
const connectionString = process.env.DATABASE_URL;
if (!connectionString) throw new Error("DATABASE_URL is required");
const pool = new pg.Pool({ connectionString, ssl: connectionString.includes("sslmode=require") ? { rejectUnauthorized: true } : undefined });
try { const sql = await readFile(new URL("../sql/001_init.sql", import.meta.url), "utf8"); await pool.query(sql); process.stdout.write("Duche database schema is up to date.\\n"); }
finally { await pool.end(); }