"use client";
import { LiveLineChart } from "@/components/ui/live-line-chart";

export default function Home() {
  const initial = Array.from({ length: 120 }, () => 0);
  return (
    <div className="grid grid-cols-1 gap-4 md:grid-cols-2">
      <LiveLineChart initial={initial} windowSeconds={120} intervalMs={1000} height={160} unit="GiB" color="var(--chart-memory)" ariaLabel="memory" />
      <LiveLineChart initial={initial} windowSeconds={120} intervalMs={1000} height={160} unit="%" color="var(--chart-pressure)" ariaLabel="pressure" />
      <LiveLineChart initial={initial} windowSeconds={120} intervalMs={1000} height={160} unit="%" color="var(--chart-cpu)" ariaLabel="cpu" />
      <LiveLineChart initial={initial} windowSeconds={120} intervalMs={1000} height={160} unit="°C" color="var(--chart-temperature)" ariaLabel="temperature" />
    </div>
  );
}
