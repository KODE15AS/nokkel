<script>
  import { api } from './api.js'
  import { smuler } from './smuler.js'

  export let meg = null
  export let feil = ''

  smuler.set([])

  let status = {}

  async function apne(dor) {
    status = { ...status, [dor.id]: 'apner' }
    try {
      await api(`/api/dorer/${dor.id}/apne`, { metode: 'POST' })
      status = { ...status, [dor.id]: 'apnet' }
      setTimeout(() => (status = { ...status, [dor.id]: '' }), 6000)
    } catch (e) {
      status = { ...status, [dor.id]: e.message }
    }
  }

  const nr = (i) => String(i + 1).padStart(2, '0')
  $: inne = meg?.registrert && meg?.aktiv
</script>

<section class="k-helt" class:kompakt={inne}>
  <img class="k-helt-bilde" src="/nokkel-logo.jpg" alt="Nøkkelen med KODE15-ruten og runer i hodet" />
  <div class="k-helt-tekst">
    <p class="k15-kicker">Drengr · adgang</p>
    <h1>{inne ? `Hei, ${meg.navn.split(' ')[0]}` : 'Nøkkel'}</h1>
    <p class="k-helt-linje">
      {inne ? 'Velg døren du vil åpne.' : 'Mobilen er nøkkelen. Døren vet hvem du er.'}
    </p>
  </div>
</section>

{#if feil}
  <p class="melding feil">{feil}</p>
{:else if !meg}
  <p class="k-sentrert">Laster …</p>
{:else if inne}
  <h2 class="k-tittel">Mine dører</h2>
  {#if meg.dorer.length === 0}
    <p class="k-sentrert">Du har ikke adgang til noen dører ennå. Ta kontakt med KODE15.</p>
  {/if}
  <div class="k15-ruter k-dorer">
    {#each meg.dorer as dor, i (dor.id)}
      <button
        class="k15-rute k-dor"
        class:ok={status[dor.id] === 'apnet'}
        class:feilet={status[dor.id] && !['apner', 'apnet'].includes(status[dor.id])}
        disabled={status[dor.id] === 'apner'}
        on:click={() => apne(dor)}
      >
        <span class="k15-nummer">{nr(i)}</span>
        <h3>{dor.navn}</h3>
        <p>
          {#if status[dor.id] === 'apner'}Åpner …{:else if status[dor.id] === 'apnet'}Åpnet. Lampen ved døren bekrefter.{:else if status[dor.id]}{status[dor.id]}{:else}Trykk for å åpne{/if}
        </p>
      </button>
    {/each}
  </div>
  <p class="k-hint">Tips: legg Nøkkel på hjemskjermen, eller skann QR-koden på døren.</p>
{:else}
  <div class="k-intro">
    <p>
      Nøkkel er drengen som passer dørene og portene hos KODE15. Den har ingen nøkkelknippe og
      ingen kodelås. Den kjenner mobilen din, vet hvilke dører du skal inn, og glemmer aldri hvem
      som låste opp, og når.
    </p>
    {#if meg.registrert}
      <p class="melding">Telefonen er registrert på {meg.navn}, men har ikke adgang nå. Ta kontakt med KODE15.</p>
    {:else}
      <p class="melding">
        Denne telefonen er ikke registrert. Får du adgang, kommer det en lenke på SMS til nummeret ditt.
        Åpne den på denne telefonen, så er den din nøkkel.
      </p>
    {/if}
  </div>

  <p class="k-punchline">Ingen nøkkelknippe. Ingen kodelås. Bare deg og mobilen.</p>

  <h2 class="k-tittel">Slik virker det</h2>
  <div class="k15-ruter">
    <div class="k15-rute">
      <span class="k15-nummer">01</span>
      <h3>Registrert mobil</h3>
      <p>Nummeret ditt hos KODE15 får én lenke på SMS. Den gjør telefonen til nøkkelen din.</p>
    </div>
    <div class="k15-rute">
      <span class="k15-nummer">02</span>
      <h3>Skann døren</h3>
      <p>Hver dør og port har sin QR-kode. Skann den, så åpner døren seg.</p>
    </div>
    <div class="k15-rute">
      <span class="k15-nummer">03</span>
      <h3>Lampen svarer</h3>
      <p>Ved porten lyser en lampe når kommandoen er mottatt, før porten begynner å gå.</p>
    </div>
    <div class="k15-rute">
      <span class="k15-nummer">04</span>
      <h3>Alt logges</h3>
      <p>Hver åpning blir ført, og Sikkerhetssjefen holder øye med loggen.</p>
    </div>
  </div>
{/if}
