// Endrende kall må ha X-Nokkel: 1 (serverens CSRF-sperre).
export async function api(sti, { metode = 'GET', data } = {}) {
  const svar = await fetch(sti, {
    method: metode,
    headers: { 'X-Nokkel': '1', ...(data !== undefined && { 'Content-Type': 'application/json' }) },
    body: data !== undefined ? JSON.stringify(data) : undefined,
    credentials: 'same-origin',
  })
  const kropp = await svar.json().catch(() => ({}))
  if (!svar.ok) {
    const feil = new Error(kropp.feil || `HTTP ${svar.status}`)
    feil.status = svar.status
    throw feil
  }
  return kropp
}
