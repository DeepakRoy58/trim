"use client";

import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";

interface Sample {
  mem: { total_kb: number; available_kb: number; swap_total_kb: number; swap_free_kb: number };
  pressure: { some_avg10: number; full_avg10: number };
  cpu: { usage_percent: number; temp_c: number | null };
  app_groups: { name: string; pss_kb: number; approx: boolean; focused: boolean; color: string; pid_count: number }[];
  sysmem_kb: number;
}

function truncGiB(kb: number): string {
  return (Math.floor(kb / 1024 / 1024 * 100) / 100).toFixed(2);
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

  if (error) return <div style={{ padding: 24, color: "var(--danger)" }}>{error}</div>;
  if (!sample) return <div style={{ padding: 24, color: "var(--muted)" }}>Reading your system</div>;

  const used = sample.mem.total_kb - sample.mem.available_kb;
  const total = sample.mem.total_kb;
  const free = sample.mem.available_kb;
  const pressure = sample.pressure.some_avg10;
  const pLabel = pressureLabel(pressure);
  const pColor = pressure < 5 ? "var(--text)" : pressure < 15 ? "var(--warning)" : "var(--danger)";
  const temp = sample.cpu.temp_c;
  const tempStr = temp != null && temp >= 10 && temp <= 120 ? temp.toFixed(0) + " \u00b0C" : "Unavailable";
  const tColor = temp != null && temp > 92 ? "var(--danger)" : temp != null && temp > 85 ? "var(--warning)" : "var(--text)";
  const swapUsed = sample.mem.swap_total_kb - sample.mem.swap_free_kb;
  const cpu = sample.cpu.usage_percent;

  const groups = sample.app_groups || [];
  const focused = groups.find((g) => g.focused);
  const others = groups.filter((g) => !g.focused).sort((a, b) => b.pss_kb - a.pss_kb);
  const big = others.filter((g) => (g.pss_kb * 1024 / total) >= 0.012);
  const small = others.filter((g) => (g.pss_kb * 1024 / total) < 0.012);
  const colors = ["#e59c4a", "#d9788b", "#7cc49a", "#c3cf6a", "#d6b68d", "#e5815a", "#a8a560", "#c4675a", "#e5b86a"];

  return (
    <div style={{ display: "flex", height: "100vh" }}>
      <aside style={{ width: 240, background: "var(--sidebar)", borderRight: "1px solid var(--line)", padding: "16px 12px", display: "flex", flexDirection: "column", gap: 2 }}>
        <div style={{ fontWeight: 500, fontSize: 15, marginBottom: 12, display: "flex", alignItems: "center", gap: 8, padding: "0 8px" }}>
          <img src="/trim-icon.png" alt="trim" style={{ width: 24, height: 24, borderRadius: 4 }} />
          Trim
        </div>
        <button style={{ height: 36, border: "1px solid var(--line)", background: "transparent", color: "var(--muted)", borderRadius: 6, padding: "0 12px", fontSize: 14, cursor: "pointer", display: "flex", alignItems: "center", justifyContent: "space-between", width: "100%", marginBottom: 8 }}>
          Search <span style={{ fontSize: 11, color: "var(--muted)", background: "var(--hover)", padding: "1px 6px", borderRadius: 3 }}>Ctrl K</span>
        </button>
        <button style={{ background: "var(--hover)", border: "none", color: "var(--text)", textAlign: "left", padding: "0 8px", borderRadius: 6, cursor: "pointer", fontSize: 15, width: "100%", height: 36, display: "flex", alignItems: "center", fontWeight: 500 }}>Overview</button>
        <button style={{ background: "transparent", border: "none", color: "var(--muted)", textAlign: "left", padding: "0 8px", borderRadius: 6, cursor: "pointer", fontSize: 15, width: "100%", height: 36, display: "flex", alignItems: "center" }}>Profiles</button>
        <button style={{ background: "transparent", border: "none", color: "var(--muted)", textAlign: "left", padding: "0 8px", borderRadius: 6, cursor: "pointer", fontSize: 15, width: "100%", height: 36, display: "flex", alignItems: "center" }}>Crash reports</button>
        <button style={{ background: "transparent", border: "none", color: "var(--muted)", textAlign: "left", padding: "0 8px", borderRadius: 6, cursor: "pointer", fontSize: 15, width: "100%", height: 36, display: "flex", alignItems: "center" }}>Setup</button>
      </aside>
      <main style={{ flex: 1, display: "flex", flexDirection: "column", minWidth: 0 }}>
        <header style={{ height: 48, borderBottom: "1px solid var(--line)", display: "flex", alignItems: "center", padding: "0 32px", flexShrink: 0 }}>
          <span style={{ fontWeight: 500, fontSize: 15 }}>Overview</span>
        </header>
        <div style={{ padding: "24px 32px", flex: 1, overflow: "auto" }}>
          <div style={{ fontSize: 40, fontWeight: 600, fontVariantNumeric: "tabular-nums", lineHeight: "44px" }}>
            {truncGiB(used * 1024 * 1024)} <span style={{ fontSize: 15, color: "var(--muted)", fontWeight: 400, marginLeft: 8 }}>GiB</span>
          </div>
          <div style={{ color: "var(--muted)", margin: "4px 0 8px", fontSize: 15 }}>
            of {truncGiB(total * 1024 * 1024)} GiB in use
          </div>
          <div style={{ display: "flex", gap: 24, color: "var(--muted)", fontSize: 14, marginBottom: 20, flexWrap: "wrap" }}>
            <span>Free <span style={{ color: "var(--text)", fontWeight: 500 }}>{truncGiB(free * 1024 * 1024)} GiB</span></span>
            <span>Memory pressure <span style={{ color: pColor, fontWeight: 500 }}>{pLabel}, {pressure.toFixed(1)}%</span></span>
            <span>Swap <span style={{ color: "var(--text)", fontWeight: 500 }}>{truncGiB(swapUsed * 1024 * 1024)} of {truncGiB(sample.mem.swap_total_kb)} GiB</span></span>
            <span>CPU <span style={{ color: "var(--text)", fontWeight: 500 }}>{Math.round(cpu)}%</span></span>
            <span>Temp <span style={{ color: tColor, fontWeight: 500 }}>{tempStr}</span></span>
          </div>
          <div style={{ margin: "20px 0" }}>
            <div style={{ height: "var(--bar-h)", background: "var(--line)", borderRadius: 6, overflow: "hidden", display: "flex", gap: 2 }}>
              {focused && <div style={{ minWidth: 3, borderRadius: 4, flexBasis: `${(focused.pss_kb * 1024 / total / 1024 / 1024 * 100).toFixed(2)}%`, background: "var(--text)" }} title={`${focused.name}: ${(focused.pss_kb / 1024 / 1024).toFixed(2)} GiB`} />}
              {big.map((g, i) => (
                <div key={g.name} style={{ minWidth: 3, borderRadius: 4, flexBasis: `${(g.pss_kb * 1024 / total / 1024 / 1024 * 100).toFixed(2)}%`, background: colors[i % colors.length] }} title={`${g.name}: ${(g.pss_kb / 1024 / 1024).toFixed(2)} GiB`} />
              ))}
              {small.length > 0 && <div style={{ minWidth: 3, borderRadius: 4, flexBasis: `${(small.reduce((a, g) => a + g.pss_kb, 0) * 1024 / total / 1024 / 1024 * 100).toFixed(2)}%`, background: "var(--other)" }} title={`Other apps (${small.length})`} />}
              <div style={{ minWidth: 3, borderRadius: 4, flexBasis: `${(sample.sysmem_kb * 1024 / total / 1024 / 1024 * 100).toFixed(2)}%`, background: "var(--sys)" }} title="System" />
              <div style={{ borderRadius: 4, flexBasis: `${(free / total * 100).toFixed(2)}%`, background: "repeating-linear-gradient(135deg, var(--hover) 0 5px, transparent 5px 10px)" }} title="Free" />
            </div>
            <div style={{ fontSize: 14, color: "var(--muted)", marginTop: 6, textAlign: "right" }}>{truncGiB(free * 1024 * 1024)} GiB free</div>
          </div>
          {focused && (
            <>
              <div style={{ fontSize: 14, fontWeight: 500, color: "var(--muted)", margin: "16px 0 8px", display: "flex", alignItems: "center", gap: 8 }}>In focus <span style={{ color: "var(--muted)", fontWeight: 400 }}>{1}</span></div>
              <div style={{ height: 48, display: "flex", alignItems: "center", gap: 12, padding: "0 8px", borderRadius: 6 }}>
                <div style={{ width: 10, height: 10, borderRadius: 3, flexShrink: 0, background: "var(--text)" }} />
                <span style={{ fontSize: 15, fontWeight: 500, minWidth: 160 }}>{focused.name}</span>
                <span style={{ fontSize: 14, color: "var(--muted)", flex: 1 }}>In focus, protected</span>
                <span style={{ fontVariantNumeric: "tabular-nums", fontSize: 15, width: 96, textAlign: "right" }}>{(focused.pss_kb / 1024 / 1024).toFixed(2)} GiB</span>
              </div>
            </>
          )}
          {groups.filter((g) => !g.focused).length > 0 && (
            <>
              <div style={{ fontSize: 14, fontWeight: 500, color: "var(--muted)", margin: "16px 0 8px", display: "flex", alignItems: "center", gap: 8 }}>Background <span style={{ color: "var(--muted)", fontWeight: 400 }}>{groups.filter((g) => !g.focused).length}</span></div>
              {groups.filter((g) => !g.focused).map((g, i) => (
                <div key={g.name} style={{ height: 48, display: "flex", alignItems: "center", gap: 12, padding: "0 8px", borderRadius: 6 }}>
                  <div style={{ width: 10, height: 10, borderRadius: 3, flexShrink: 0, background: colors[i % colors.length] }} />
                  <span style={{ fontSize: 15, fontWeight: 500, minWidth: 160 }}>{g.name}</span>
                  <span style={{ fontSize: 14, color: "var(--muted)", flex: 1 }}>Background</span>
                  <span style={{ fontVariantNumeric: "tabular-nums", fontSize: 15, width: 96, textAlign: "right" }}>{(g.pss_kb / 1024 / 1024).toFixed(2)} GiB</span>
                </div>
              ))}
            </>
          )}
        </div>
      </main>
      <div style={{ width: 320, borderLeft: "1px solid var(--line)", padding: "24px 16px", overflow: "auto" }}>
        <div style={{ fontSize: 15, fontWeight: 500, marginBottom: 12 }}>Activity</div>
        <div style={{ color: "var(--muted)", fontSize: 14, padding: "24px 0" }}>Nothing yet. Trim explains every action here.</div>
      </div>
    </div>
  );
}