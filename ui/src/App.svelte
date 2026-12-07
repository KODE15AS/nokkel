<script>
  import Hjem from './Hjem.svelte'
  import Dor from './Dor.svelte'
  import Registrer from './Registrer.svelte'
  import Admin from './Admin.svelte'
  import Etiketter from './Etiketter.svelte'

  const deler = location.pathname.split('/').filter(Boolean)
  const [side, param] = deler
</script>

{#if side === 'admin' && param === 'etiketter'}
  <Etiketter />
{:else}
  <header class="topp">
    <a href="/"><img src="/kode15-logo.png" alt="KODE15" /></a>
    <span>Nøkkel</span>
  </header>
  <main>
    {#if side === 'd' && param}
      <Dor id={param} />
    {:else if side === 'r' && param}
      <Registrer token={param} />
    {:else if side === 'admin'}
      <Admin />
    {:else}
      <Hjem />
    {/if}
  </main>
{/if}
