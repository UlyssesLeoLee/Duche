import type { Metadata } from "next";
import "./globals.css";
export const metadata: Metadata = { title: "Duche Control Plane", description: "Duche multiplayer game services and match operations" };
export default function RootLayout({ children }: Readonly<{ children: React.ReactNode }>) {
  return <html lang="en"><body>{children}</body></html>;
}