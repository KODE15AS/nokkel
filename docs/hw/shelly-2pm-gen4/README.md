# Shelly 2PM Gen4 — «Testrigg port»

| | |
|---|---|
| Modell | Shelly 2PM Gen4, `S4SW-002P16EU` |
| Bruk i nokkel | Testrigg port (etappe 1) |
| Kjøpt | Komplett, faktura 9004513543 (20.11.2026), varenr. 1341364, kr 239,20 eks. mva — [`faktura-komplett-9004513543.pdf`](faktura-komplett-9004513543.pdf) |
| Montert i | [`../testrigg-port/`](../testrigg-port/) (koblingsskjema og bilder) |
| Datablad | [`datablad.pdf`](datablad.pdf) — Shellys datablad (11 s., april 2026), sha256 `414f932e…` |
| Brukerveiledning | [`brukerveiledning.pdf`](brukerveiledning.pdf) — flerspråklig, sha256 `22eeb435…` |
| Kilde på nett | https://kb.shelly.cloud/knowledge-base/shelly-2pm-gen4 |

## Det viktigste for nokkel

- **Utgangene er ikke potensialfrie.** O1/O2 slår spenningen fra L (eller
  +24 V) ut på lasten. Shelly skriver selv at 2PM Gen3/Gen4 ikke passer
  til garasjeport-styring som krever tørr kontakt, og anbefaler Shelly 1
  Gen4. Porter og dørautomater med potensialfri «start»-inngang trenger
  derfor et mellomrelé, eller en Shelly 1 Gen4 i stedet.
- **Strømforsyning 110–240 V~ eller 24 V⎓ ±10 %.** I testriggen brukes
  24 V⎓: da ligger også inngangene S1/S2 på 24 V, så ledningen til en
  magnetkontakt (dør åpen/lukket) ikke bærer nettspenning.
- **To kanaler:** kanal 1 = portåpning (puls), kanal 2 = ledig. S1 =
  magnetkontakt, i frakoblet modus (`detached`) slik at inngangen bare
  rapporterer og ikke styrer releet.
- **Puls i selve Shellyen:** auto-av-timer på kanal 1 (f.eks. 1 s), slik
  at releet slipper selv om nokkel feiler midt i en åpning.
- **Sikring:** lokalt passord (digest-autentisering) på, Shelly Cloud av.
- Lokal RPC-API (Gen2+), webhooks (20), skript og MQTT. Wi-Fi 802.11
  b/g/n/ax 2,4 GHz, Bluetooth 5.0, Zigbee, Matter.

## Nøkkeltall

| | |
|---|---|
| Maks koblingsstrøm | 10 A per kanal AC/DC, 16 A totalt AC |
| Maks koblingsspenning | 240 V~ / 30 V⎓ |
| Egenforbruk | < 1,4 W |
| Driftstemperatur | −20 til 40 °C, 30–70 % RF (innendørs boks) |
| Mål | 37 × 42 × 16 mm, 30 g |
