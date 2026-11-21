<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  let sample: any = null;
  let cmdOpen = false;
  async function refresh() {
    const raw = await invoke<string>('get_sample');
    sample = JSON.parse(raw);
  }
  refresh();
  setInterval(refresh, 2000);
  function onKey(e: KeyboardEvent) {
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k') { e.preventDefault(); cmdOpen = !cmdOpen; }
    if (e.key === 'Escape') cmdOpen = false;
  }
</script>

<svelte:window on:keydown={onKey} />

<main>
  <h1>trim</h1>
  {#if sample}
    <p>ram: {((sample.mem.total_kb - sample.mem.available_kb)/1024/1024).toFixed(2)} of {(sample.mem.total_kb/1024/1024).toFixed(2)} gib</p>
    <p>pressure: {sample.pressure.some_avg10} swap free: {sample.mem.swap_free_kb} kb</p>
    <p>cpu: {sample.cpu.usage_percent.toFixed(1)} temp: {sample.cpu.temp_c}</p>
  {:else}
    <p>loading...</p>
  {/if}
  <p>press ctrl+k for command menu</p>
</main>

{#if cmdOpen}
  <div class="overlay" on:click={() => cmdOpen=false}>
    <div class="menu" on:click|stopPropagation>
      <input placeholder="filter commands..." autofocus />
      <ul>
        <li>switch profile: ide</li>
        <li>switch profile: docker</li>
        <li>switch profile: browse</li>
        <li>switch profile: saver</li>
        <li>pause trim</li>
        <li>resume trim</li>
        <li>go to overview</li>
        <li>go to crash reports</li>
        <li>go to setup</li>
      </ul>
    </div>
  </div>
{/if}

<style>
  :global(html) { background: #0f1011; color: #f7f8f8; font-family: 'SF Pro Display', system-ui, sans-serif; font-size: 13px; }
  main { padding: 24px; }
  .overlay { position: fixed; inset: 0; background: rgba(0,0,0,0.5); display: flex; justify-content: center; padding-top: 80px; }
  .menu { background: #16171a; border: 1px solid #232427; border-radius: 8px; width: 560px; padding: 12px; box-shadow: 0 20px 60px rgba(0,0,0,0.5); }
  input { width: 100%; background: #0f1011; border: 1px solid #232427; color: #f7f8f8; padding: 8px; border-radius: 4px; }
  ul { list-style: none; padding: 0; margin: 8px 0 0; }
  li { padding: 6px 8px; border-radius: 4px; }
  li:hover { background: #1c1d20; }
</style>
