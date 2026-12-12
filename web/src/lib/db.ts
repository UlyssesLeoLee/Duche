import { Pool } from "pg";
const globalForDuche = globalThis as typeof globalThis & { duchePool?: Pool };
function createPool(): Pool {
  const connectionString = process.env.DATABASE_URL;
  if (!connectionString) throw new Error("DATABASE_URL is required for the Duche control plane");
  const ssl = connectionString.includes("sslmode=require") ? { rejectUnauthorized: true } : undefined;
  return new Pool({ connectionString, max: 5, idleTimeoutMillis: 20_000, connectionTimeoutMillis: 5_000, ssl });
}
export const db = globalForDuche.duchePool ?? createPool();
if (process.env.NODE_ENV !== "production") globalForDuche.duchePool = db;