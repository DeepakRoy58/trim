import type { Metadata } from "next";
import "./globals.css";

export const metadata: Metadata = {
  title: "trim",
  description: "keep a low-end linux laptop smooth",
};

export default function RootLayout({
  children,
}: {
  children: React.ReactNode;
}) {
  return (
    <html lang="en">
      <body>{children}</body>
    </html>
  );
}