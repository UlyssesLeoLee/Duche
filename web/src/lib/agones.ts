import https from "node:https";
export type AllocatedGameServer = { address: string; port: number; gameServerName?: string };
type AllocatorResponse = { address?: string; gameServerName?: string; ports?: Array<{ name?: string; port?: number }> };
export async function allocateAgonesGameServer(): Promise<AllocatedGameServer> {
  if (process.env.NODE_ENV !== "production" && process.env.DUCHE_FAKE_AGONES_ALLOCATOR === "1") {
    const address = process.env.DUCHE_FAKE_AGONES_ADDRESS ?? "127.0.0.1";
    const port = Number(process.env.DUCHE_FAKE_AGONES_PORT ?? "7411");
    if (!Number.isInteger(port) || port < 1 || port > 65535) throw new Error("Fake Agones endpoint port is invalid");
    return { address, port, gameServerName: "duche-local-fake-agones" };
  }
  const baseUrl = process.env.AGONES_ALLOCATOR_URL;
  const cert = process.env.AGONES_ALLOCATOR_CLIENT_CERT;
  const key = process.env.AGONES_ALLOCATOR_CLIENT_KEY;
  const ca = process.env.AGONES_ALLOCATOR_CA;
  if (!baseUrl || !cert || !key || !ca) throw new Error("Agones allocator mTLS environment is incomplete");
  const target = new URL("/gameserverallocation", baseUrl);
  const body = JSON.stringify({ namespace: process.env.AGONES_NAMESPACE ?? "duche-prod" });
  const response = await new Promise<{ status: number; body: string }>((resolve, reject) => {
    const request = https.request(target, { method: "POST", cert, key, ca, rejectUnauthorized: true,
      headers: { "content-type": "application/json", "content-length": Buffer.byteLength(body) } }, (incoming) => {
      let data = ""; incoming.setEncoding("utf8"); incoming.on("data", (chunk: string) => { data += chunk; });
      incoming.on("end", () => resolve({ status: incoming.statusCode ?? 0, body: data }));
    });
    request.setTimeout(10_000, () => request.destroy(new Error("Agones allocator timeout")));
    request.on("error", reject); request.write(body); request.end();
  });
  if (response.status < 200 || response.status >= 300) throw new Error("Agones allocator returned HTTP " + response.status + ": " + response.body.slice(0, 300));
  const allocation = JSON.parse(response.body) as AllocatorResponse;
  const port = allocation.ports?.find((item) => item.name === "default")?.port ?? allocation.ports?.[0]?.port;
  if (!allocation.address || !port || port < 1 || port > 65535) throw new Error("Agones allocator response has no usable address/port");
  return { address: allocation.address, port, gameServerName: allocation.gameServerName };
}