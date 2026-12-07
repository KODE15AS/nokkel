<script>
  import { api } from './api.js'
  import { smuler } from './smuler.js'

  smuler.set([{ navn: 'Admin' }])

  let o = null
  let feil = ''
  let melding = ''
  let fane = 'personer'
  let redigerer = null // person-id
  let utkast = { r: [], d: [] }
  let lenker = {}
  let dorUtkast = null
  let dorStatus = {}
  let hendelser = []

  async function last() {
    try {
      o = await api('/api/admin/oversikt')
      feil = ''
    } catch (e) {
      feil = e.message
    }
  }
  last()

  async function gjor(fn) {
    melding = ''
    try {
      await fn()
    } catch (e) {
      melding = e.message
    }
  }

  const synk = () => gjor(async () => {
    const s = await api('/api/admin/synk', { metode: 'POST' })
    melding = `Hentet ${s.antall} personer fra Fiken.`
    await last()
  })

  function rediger(rad) {
    redigerer = rad.person.id
    utkast = { r: [...rad.adgang.r], d: [...rad.adgang.d] }
  }

  function veksle(liste, verdi) {
    return liste.includes(verdi) ? liste.filter((v) => v !== verdi) : [...liste, verdi]
  }

  const bestill = (rad) => gjor(async () => {
    const b = await api(`/api/admin/personer/${rad.person.id}/adgang`, { metode: 'POST', data: utkast })
    melding = `Bestilt (${b.ordre_id}). Godkjenn hos regnskapssjef; endringen gjelder når Fiken er oppdatert.`
    redigerer = null
    await last()
  })

  const sendLenke = (rad) => gjor(async () => {
    const r = await api(`/api/admin/personer/${rad.person.id}/registrering`, { metode: 'POST' })
    lenker = { ...lenker, [rad.person.id]: r }
  })

  const trekkTilbake = (enhet) => gjor(async () => {
    if (!confirm('Trekke tilbake denne telefonen? Den mister adgang med én gang.')) return
    await api(`/api/admin/enheter/${enhet.id}/tilbaketrekk`, { metode: 'POST' })
    await last()
  })

  const nyDor = () => (dorUtkast = { ny: true, id: '', navn: '', shelly_ip: '', kanal: 0, puls_s: 1, dorgruppe: '', aktiv: true })

  const lagreDor = () => gjor(async () => {
    const { ny, ...d } = dorUtkast
    await api(`/api/admin/dorer/${d.id}`, { metode: 'PUT', data: { ...d, kanal: +d.kanal, puls_s: +d.puls_s } })
    dorUtkast = null
    await last()
  })

  const sjekkDor = (d) => gjor(async () => {
    dorStatus = { ...dorStatus, [d.id]: 'sjekker …' }
    try {
      const s = await api(`/api/admin/dorer/${d.id}/status`)
      dorStatus = { ...dorStatus, [d.id]: `Svarer. Wi-Fi ${s.wifi?.ssid ?? '?'} ${s.wifi?.rssi ?? '?'} dBm, rele ${s.kanal?.output ? 'på' : 'av'}` }
    } catch (e) {
      dorStatus = { ...dorStatus, [d.id]: e.message }
    }
  })

  const testDor = (d) => gjor(async () => {
    await api(`/api/dorer/${d.id}/apne`, { metode: 'POST' })
    dorStatus = { ...dorStatus, [d.id]: 'Puls sendt.' }
  })

  const lastLogg = () => gjor(async () => {
    hendelser = (await api('/api/admin/hendelser')).hendelser
  })

  $: if (fane === 'logg') lastLogg()
  $: enheterFor = (pid) => (o ? o.enheter.filter((e) => e.person_id === pid) : [])
  $: venter = (pid) => o?.bestillinger.find((b) => ['mottatt', 'foreslått', 'godkjent'].includes(b.status) && b.personer.some((p) => p.person_id === pid))

  function synkTekst(s) {
    if (!s || s.ok === null) return 'Ikke hentet ennå'
    const tid = new Date(s.tid).toLocaleString('nb-NO')
    return s.ok ? `Hentet ${tid}: ${s.antall} i Fiken` : `Feil ${tid}: ${s.feil} (bruker lagret kopi)`
  }
</script>

{#if feil}
  <section class="k15-card">
    <h1>Admin</h1>
    <p class="melding feil">{feil}</p>
  </section>
{:else if !o}
  <p>Laster …</p>
{:else}
  <p class="k15-kicker">Drengr · adgang</p>
  <h1>Admin</h1>
  <nav class="faner">
    {#each [['personer', 'Personer'], ['dorer', 'Dører'], ['bestillinger', 'Bestillinger'], ['logg', 'Logg']] as [id, navn]}
      <button class:aktiv={fane === id} on:click={() => (fane = id)}>{navn}</button>
    {/each}
  </nav>
  {#if melding}<p class="melding">{melding}</p>{/if}

  {#if fane === 'personer'}
    <p class="hjelp">
      Personene kommer fra Fiken. Nye personer legges inn i Fiken: ansatte og studenter som leverandør uten orgnr med mobil,
      leietagere som kontaktperson under kunden. {synkTekst(o.synk)}.
      <button class="lenkeknapp" on:click={synk}>Hent nå</button>
    </p>
    {#each o.personer as rad (rad.person.id)}
      {@const p = rad.person}
      <article class="k15-card person" class:borte={!p.i_fiken}>
        <div class="linje">
          <strong>{p.navn}</strong>
          <span class="merke" class:gronn={rad.aktiv}>{rad.aktiv ? 'adgang' : 'ingen adgang'}</span>
        </div>
        <div class="detaljer">
          {p.mobil ?? 'mangler mobil'} · {p.contact_person_id ? 'leietager' : 'ansatt/student'}
          {#if !p.i_fiken} · ikke lenger i Fiken{/if}
          {#if p.inaktiv} · inaktiv i Fiken{/if}
        </div>
        {#if p.adresse2 === 'fremmed'}
          <p class="melding feil">«Adresse 2» har adressetekst i Fiken. Flytt den til «Adresse 1» før adgang kan settes.</p>
        {:else}
          <div class="detaljer">
            Roller: {rad.adgang.r.join(', ') || '–'} · Dørgrupper: {rad.adgang.d.join(', ') || '–'}
            {#if venter(p.id)}<span class="merke gul">venter: {venter(p.id).status}</span>{/if}
          </div>
        {/if}

        {#if redigerer === p.id}
          <fieldset>
            <legend>Roller</legend>
            {#each o.roller as r}
              <label><input type="checkbox" checked={utkast.r.includes(r)} on:change={() => (utkast.r = veksle(utkast.r, r))} /> {r}</label>
            {/each}
          </fieldset>
          <fieldset>
            <legend>Dørgrupper</legend>
            {#each o.dorgrupper as g}
              <label><input type="checkbox" checked={utkast.d.includes(g)} on:change={() => (utkast.d = veksle(utkast.d, g))} /> {g}</label>
            {/each}
          </fieldset>
          <div class="knapper">
            <button class="k15-btn k15-btn-primary" on:click={() => bestill(rad)}>Bestill endring i Fiken</button>
            <button class="k15-btn k15-btn-secondary" on:click={() => (redigerer = null)}>Avbryt</button>
          </div>
        {:else if p.i_fiken && p.adresse2 !== 'fremmed'}
          <div class="knapper">
            <button class="k15-btn k15-btn-secondary" on:click={() => rediger(rad)}>Endre adgang</button>
            {#if rad.aktiv}
              <button class="k15-btn k15-btn-secondary" on:click={() => sendLenke(rad)}>Send registreringslenke</button>
            {/if}
          </div>
        {/if}

        {#if lenker[p.id]}
          <p class="melding">
            {lenker[p.id].sms_sendt ? 'SMS sendt.' : 'SMS ikke sendt (ikke aktivert ennå).'} Lenke, gyldig i 24 timer:
            <code>{lenker[p.id].lenke}</code>
          </p>
        {/if}

        {#each enheterFor(p.id) as e}
          <div class="enhet">
            <span>Telefon registrert {e.opprettet}{e.sist_brukt ? `, sist brukt ${e.sist_brukt}` : ''}</span>
            <button class="lenkeknapp" on:click={() => trekkTilbake(e)}>Trekk tilbake</button>
          </div>
        {/each}
      </article>
    {:else}
      <p>Ingen personer hentet fra Fiken ennå.</p>
    {/each}

  {:else if fane === 'dorer'}
    <div class="knapper">
      <button class="k15-btn k15-btn-secondary" on:click={nyDor}>Ny dør</button>
      <a class="k15-btn k15-btn-secondary" href="/admin/etiketter" target="_blank">Skriv ut QR-etiketter</a>
    </div>
    {#if dorUtkast}
      <form class="k15-card skjema" on:submit|preventDefault={lagreDor}>
        <label>Id (i lenken /d/…) <input bind:value={dorUtkast.id} disabled={!dorUtkast.ny} required pattern="[a-z0-9-]+" /></label>
        <label>Navn <input bind:value={dorUtkast.navn} required /></label>
        <label>Shelly IP <input bind:value={dorUtkast.shelly_ip} required /></label>
        <label>Kanal (0 = O1) <input type="number" min="0" max="3" bind:value={dorUtkast.kanal} /></label>
        <label>Puls, sekunder <input type="number" step="0.1" min="0.1" max="10" bind:value={dorUtkast.puls_s} /></label>
        <label>Dørgruppe <input bind:value={dorUtkast.dorgruppe} required pattern="[a-z0-9-]+" /></label>
        <label class="rad"><input type="checkbox" bind:checked={dorUtkast.aktiv} /> Aktiv</label>
        <div class="knapper">
          <button class="k15-btn k15-btn-primary">Lagre</button>
          <button type="button" class="k15-btn k15-btn-secondary" on:click={() => (dorUtkast = null)}>Avbryt</button>
        </div>
      </form>
    {/if}
    {#each o.dorer as d (d.id)}
      <article class="k15-card">
        <div class="linje">
          <strong>{d.navn}</strong>
          <span class="merke" class:gronn={d.aktiv}>{d.aktiv ? 'aktiv' : 'av'}</span>
        </div>
        <div class="detaljer">/d/{d.id} · {d.shelly_ip} kanal {d.kanal} · puls {d.puls_s} s · gruppe {d.dorgruppe}</div>
        {#if dorStatus[d.id]}<div class="detaljer">{dorStatus[d.id]}</div>{/if}
        <div class="knapper">
          <button class="k15-btn k15-btn-secondary" on:click={() => sjekkDor(d)}>Sjekk Shelly</button>
          <button class="k15-btn k15-btn-secondary" on:click={() => testDor(d)}>Åpne</button>
          <button class="k15-btn k15-btn-secondary" on:click={() => (dorUtkast = { ...d })}>Endre</button>
        </div>
      </article>
    {/each}

  {:else if fane === 'bestillinger'}
    <p class="hjelp">Endringer i «Adresse 2» godkjennes av Jørn hos regnskapssjef før de skrives i Fiken.</p>
    <table>
      <thead><tr><th>Ordre</th><th>Gjelder</th><th>Status</th></tr></thead>
      <tbody>
        {#each o.bestillinger as b}
          <tr>
            <td>{b.ordre_id}<br /><small>{b.opprettet}</small></td>
            <td>{b.personer.map((p) => p.navn).join(', ')}</td>
            <td>{b.status}{#if b.melding}<br /><small>{b.melding}</small>{/if}</td>
          </tr>
        {:else}
          <tr><td colspan="3">Ingen bestillinger.</td></tr>
        {/each}
      </tbody>
    </table>

  {:else if fane === 'logg'}
    <table>
      <thead><tr><th>Tid (UTC)</th><th>Hendelse</th><th>Dør</th><th>Person</th><th>Detaljer</th></tr></thead>
      <tbody>
        {#each hendelser as h}
          <tr><td>{h.tid}</td><td>{h.type}</td><td>{h.dor_id ?? ''}</td><td>{h.person ?? ''}</td><td>{h.detaljer}</td></tr>
        {/each}
      </tbody>
    </table>
  {/if}
{/if}
