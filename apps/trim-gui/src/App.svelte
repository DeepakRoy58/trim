<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  let sample: any = null;
  let err = '';
  async function refresh() {
    try {
      const raw = await invoke<string>('get_sample');
      sample = JSON.parse(raw);
    } catch (e) {
      err = String(e);
    }
  }
  refresh();
  setInterval(refresh, 2000);
</script>

<div style="background:#0f1011; color:#f7f8f8; padding:40px; min-height:100vh; font-family:sans-serif;">
  <h1 style="color:#5e6ad2; font-size:48px;">trim</h1>
  {#if err}
    <p style="color:#eb5757;">{err}</p>
  {:else if sample}
    <p style="color:#8a8f98;">ram: {((sample.mem.total_kb - sample.mem.available_kb)/1024/1024).toFixed(2)} of {(sample.mem.total_kb/1024/1024).toFixed(2)} gib</p>
    <p style="color:#8a8f98;">pressure: {sample.pressure.some_avg10}</p>
    <p style="color:#8a8f98;">cpu: {sample.cpu.usage_percent.toFixed(1)} temp: {sample.cpu.temp_c}</p>
  {:else}
    <p style="color:#8a8f98;">loading...</p>
  {/if}
</div>
