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

<div id="root">
  <h1>trim</h1>
  {#if err}
    <p class="err">{err}</p>
  {:else if sample}
    <p>ram: {((sample.mem.total_kb - sample.mem.available_kb)/1024/1024).toFixed(2)} of {(sample.mem.total_kb/1024/1024).toFixed(2)} gib</p>
    <p>pressure: {sample.pressure.some_avg10}</p>
    <p>cpu: {sample.cpu.usage_percent.toFixed(1)} temp: {sample.cpu.temp_c}</p>
  {:else}
    <p>loading...</p>
  {/if}
</div>

<style>
  :global(html), :global(body), #root { background: #0f1011; color: #f7f8f8; margin: 0; min-height: 100vh; font-family: system-ui, sans-serif; }
  h1 { color: #5e6ad2; font-size: 48px; }
  p { color: #8a8f98; }
  .err { color: #eb5757; }
</style>
