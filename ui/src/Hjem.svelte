<script>
  import { api } from './api.js'

  let meg = null
  let feil = ''
  let status = {}

  api('/api/meg').then((m) => (meg = m)).catch((e) => (feil = e.message))

  async function apne(dor) {
    status = { ...status, [dor.id]: 'apner' }
    try {
      await api(`/api/dorer/${dor.id}/apne`, { metode: 'POST' })
      status = { ...status, [dor.id]: 'apnet' }
      setTimeout(() => (status = { ...status, [dor.id]: '' }), 5000)
    } catch (e) {
      status = { ...status, [dor.id]: e.message }
    }
  }
</script>

{#if feil}
  <p class="melding feil">{feil}</p>
{:else if !meg}
  <p>Laster …</p>
{:else if !meg.registrert}
  <section class="k15-card">
    <h1>Ikke registrert</h1>
    <p>Denne telefonen er ikke registrert hos KODE15 Nøkkel. Be en admin om en registreringslenke på SMS.</p>
  </section>
{:else if !meg.aktiv}
  <section class="k15-card">
    <h1>Hei, {meg.navn}</h1>
    <p>Du har ikke adgang nå. Ta kontakt med KODE15.</p>
  </section>
{:else}
  <h1>Hei, {meg.navn}</h1>
  {#if meg.dorer.length === 0}
    <p>Du har ikke adgang til noen dører ennå.</p>
  {/if}
  <div class="dorer">
    {#each meg.dorer as dor}
      <button class="dorknapp" class:ok={status[dor.id] === 'apnet'} disabled={status[dor.id] === 'apner'} on:click={() => apne(dor)}>
        <span class="navn">{dor.navn}</span>
        <span class="tilstand">
          {#if status[dor.id] === 'apner'}Åpner …{:else if status[dor.id] === 'apnet'}Åpnet{:else if status[dor.id]}{status[dor.id]}{:else}Trykk for å åpne{/if}
        </span>
      </button>
    {/each}
  </div>
  {#if meg.admin}
    <p class="lenker"><a href="/admin">Admin</a></p>
  {/if}
{/if}
