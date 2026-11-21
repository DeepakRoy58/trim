"use client";

import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";

interface Sample {
  mem: { total_kb: number; available_kb: number; swap_total_kb: number; swap_free_kb: number };
  pressure: { some_avg10: number; full_avg10: number };
  cpu: { usage_percent: number; temp_c: number | null };
}

function fmtGiB(kb: number): string {
  const gib = kb / 1024 / 1024;
  if (gib >= 1) return gib.toFixed(2) + " GiB";
  return (kb / 1024).toFixed(0) + " MiB";
}

function pressureLabel(p: number): string {
  if (p < 5) return "Calm";
  if (p < 15) return "Rising";
  return "High";
}

export default function Home() {
  const [sample, setSample] = useState<Sample | null>(null);
  const [error, setError] = useState("");

  useEffect(() => {
    const refresh = async () => {
      try {
        const raw = await invoke<string>("get_sample");
        setSample(JSON.parse(raw));
        setError("");
      } catch (e) {
        setError(String(e));
      }
    };
    refresh();
    const id = setInterval(refresh, 1000);
    return () => clearInterval(id);
  }, []);

  return (
    <div style={{ display: "flex", height: "100vh", background: "var(--ground)", color: "var(--text)" }}>
      <aside style={{ width: 220, background: "var(--sidebar)", padding: "16px 12px", borderRight: "1px solid var(--line)", display: "flex", flexDirection: "column" }}>
        <div style={{ fontWeight: 500, fontSize: 15, marginBottom: 12 }}>trim</div>
        <button style={{ background: "transparent", border: "none", color: "var(--muted)", textAlign: "left", padding: "6px 8px", borderRadius: 4, cursor: "pointer", fontSize: 13 }}>Overview</button>
        <button style={{ background: "transparent", border: "none", color: "var(--muted)", textAlign: "left", padding: "6px 8px", borderRadius: 4, cursor: "pointer", fontSize: 13 }}>Crash reports</button>
        <button style={{ background: "transparent", border: "none", color: "var(--muted)", textAlign: "left", padding: "6px 8px", borderRadius: 4, cursor: "pointer", fontSize: 13 }}>Setup</button>
      </aside>
      <main style={{ flex: 1, display: "flex", flexDirection: "column" }}>
        <header style={{ height: 44, borderBottom: "1px solid var(--line)", display: "flex", alignItems: "center", justifyContent: "space-between", padding: "0 16px" }}>
          <span style={{ fontWeight: 500 }}>Overview</span>
        </header>
        <div style={{ padding: 24, flex: 1, overflow: "auto" }}>
          {error && <p style={{ color: "var(--danger)" }}>{error}</p>}
          {sample ? (
            <>
              <div style={{ fontSize: 48, fontWeight: 500, fontVariantNumeric: "tabular-nums" }}>
                {((sample.mem.total_kb - sample.mem.available_kb) / 1024 / 1024).toFixed(2)}
                <span style={{ fontSize: 16, color: "var(--muted)" }}> GiB</span>
              </div>
              <div style={{ color: "var(--muted)", marginBottom: 12 }}>
                of {(sample.mem.total_kb / 1024 / 1024).toFixed(2)} GiB in use
              </div>
              <div style={{ display: "flex", gap: 16, color: "var(--muted)", fontSize: 12, marginBottom: 12, flexWrap: "wrap" }}>
                <span>Free {(sample.mem.available_kb / 1024 / 1024).toFixed(2)} GiB</span>
                <span>Memory pressure {pressureLabel(sample.pressure.some_avg10)}, {sample.pressure.some_avg10.toFixed(1)}%</span>
                <span>Swap {(sample.mem.swap_free_kb / 1024 / 1024).toFixed(2)} of {(sample.mem.swap_total_kb / 1024 / 1024).toFixed(2)} GiB</span>
                <span>CPU {sample.cpu.usage_percent.toFixed(1)}%</span>
                <span>Temp {sample.cpu.temp_c != null ? sample.cpu.temp_c.toFixed(0) + " \u00b0C" : "Unavailable"}</span>
              </div>
              <div style={{ height: "var(--bar-h)", background: "var(--line)", borderRadius: 6, overflow: "hidden" }}>
                <div style={{ height: "100%", width: (((sample.mem.total_kb - sample.mem.available_kb) / sample.mem.total_kb) * 100).toFixed(1) + "%", background: "var(--accent)", transition: "width 0.5s ease-out" }} />
              </div>
            </>
          ) : (
            <p>loading...</p>
          )}
        </div>
      </main>
    </div>
  );
}