import { jwtVerify, SignJWT } from "jose";
export type DucheSession = { playerId: string; accountToken: string; displayName: string };
function authKey(): Uint8Array {
  const secret = process.env.DUCHE_AUTH_SECRET ?? "";
  if (secret.length < 32) throw new Error("DUCHE_AUTH_SECRET must contain at least 32 characters");
  return new TextEncoder().encode(secret);
}
export async function createSessionToken(session: DucheSession): Promise<string> {
  return new SignJWT({ account_token: session.accountToken, display_name: session.displayName })
    .setProtectedHeader({ alg: "HS256", typ: "JWT" }).setSubject(session.playerId)
    .setIssuer("duche-web").setAudience("duche-api").setIssuedAt().setExpirationTime("2h").sign(authKey());
}
export async function readSession(request: Request): Promise<DucheSession | null> {
  const authorization = request.headers.get("authorization") ?? "";
  const token = authorization.startsWith("Bearer ") ? authorization.slice(7) : "";
  if (!token) return null;
  try {
    const { payload } = await jwtVerify(token, authKey(), { issuer: "duche-web", audience: "duche-api" });
    if (typeof payload.sub !== "string" || typeof payload.account_token !== "string" || typeof payload.display_name !== "string") return null;
    return { playerId: payload.sub, accountToken: payload.account_token, displayName: payload.display_name };
  } catch { return null; }
}