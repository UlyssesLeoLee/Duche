import { SignJWT } from "jose";
function ticketKey(): Uint8Array {
  const secret = process.env.DUCHE_JOIN_TICKET_SECRET ?? "";
  if (secret.length < 32) throw new Error("DUCHE_JOIN_TICKET_SECRET must contain at least 32 characters");
  return new TextEncoder().encode(secret);
}
export async function createJoinTicket(input: { playerId: string; accountToken: string; matchId: string; slot: number; ranked: boolean }): Promise<string> {
  return new SignJWT({ account_token: input.accountToken, match_id: input.matchId, slot: input.slot, ranked: input.ranked })
    .setProtectedHeader({ alg: "HS256", typ: "JWT" }).setSubject(input.playerId)
    .setIssuer("duche-vercel-api").setAudience("duche-game-server").setIssuedAt().setExpirationTime("15m").sign(ticketKey());
}