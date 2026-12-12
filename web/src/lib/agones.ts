import https from "node:https";
export type AllocatedGameServer = { address: string; port: number; udpPort: number; gameServerName?: string };
type AllocatorResponse = { address?: string; gameServerName?: string; ports?: Array<{ name?: string; port?: number }> };
export async function allocateAgonesGameServer(): Promise<AllocatedGameServer> {
  if (process.env.NODE_ENV !== "production" && process.env.DUCHE_FAKE_AGONES_ALLOCATOR === "1") {
    const address = process.env.DUCHE_FAKE_AGONES_ADDRESS ?? "127.0.0.1";
    const port = Number(process.env.DUCHE_FAKE_AGONES_PORT ?? "7411");
    const udpPort = Number(process.env.DUCHE_FAKE_AGONES_UDP_PORT ?? "7412");
    if (!Number.isInteger(port) || port < 1 || port > 65535 || !Number.isInteger(udpPort) || udpPort < 1 || udpPort > 65535) throw new Error("Fake Agones TCP/UDP endpoint port is invalid");
    return { address, port, udpPort, gameServerName: "duche-local-fake-agones" };
  }
  const baseUrl = process.env.AGONES_ALLOCATOR_URL;
  const cert = process.env.AGONES_ALLOCATOR_CLIENT_CERT;
  const key = process.env.AGONES_ALLOCATOR_CLIENT_KEY;
  const ca = process.env.AGONES_ALLOCATOR_CA;
  if (!baseUrl || !cert || !key || !ca) throw new Error("Agones allocator mTLS environment is incomplete");
  const target = new URL("/gameserverallocation", baseUrl);
  const body = JSON.stringify({ namespace: process.env.AGONES_NAMESPACE ?? "duche-prod" });
  const response = await new Promise<{ status: number; body: string }>((resolve, reject) => {
    const request = https.request(target, {
      method: "POST", cert, key, ca, rejectUnauthorized: true,
      headers: { "content-type": "application/json", "content-length": Buffer.byteLength(body) }
    }, (incoming) => {
      let data = "";
      incoming.setEncoding("utf8");
      incoming.on("data", (chunk: string) => { data += chunk; });
      incoming.on("end", () => resolve({ status: incoming.statusCode ?? 0, body: data }));
    });
    request.setTimeout(10_000, () => request.destroy(new Error("Agones allocator timeout")));
    request.on("error", reject);
    request.write(body);
    request.end();
  });
  if (response.status < 200 || response.status >= 300) throw new Error("Agones allocator returned HTTP " + response.status + ": " + response.body.slice(0, 300));
  const allocation = JSON.parse(response.body) as AllocatorResponse;
  const port = allocation.ports?.find((item) => item.name === "default")?.port;
  const udpPort = allocation.ports?.find((item) => item.name === "udp")?.port;
  if (!allocation.address || !port || port < 1 || port > 65535 || !udpPort || udpPort < 1 || udpPort > 65535) {
    throw new Error("Agones allocation must provide named default TCP and udp ports");
  }
  return { address: allocation.address, port, udpPort, gameServerName: allocation.gameServerName };
}
