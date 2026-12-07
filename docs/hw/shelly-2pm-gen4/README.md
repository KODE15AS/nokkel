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

- **Utgangene er ikke potensialfrie.** Releene slutter O1/O2 mot klemmene
  L. Shellys produktside fraråder 2PM til garasjeporter som krever tørr
  kontakt, og anbefaler Shelly 1 Gen4 der.
- **I 24 V⎓-drift** (datablad s. 10) er **N = +24 V** og **L = Ʇ (0 V)**.
  Da slutter O1/O2 **mot 0 V** — som en kontakt mot jord. Porter med
  kommandoinngang som aktiveres ved å trekke den mot styrekortets 0 V,
  kan derfor styres direkte når Shelly forsynes fra samme 24 V DC
  (se `../testrigg-port/`). Ellers trengs mellomrelé eller Shelly 1 Gen4.
- **Inngangene S1/S2** aktiveres i DC-drift ved å kobles mot 0 V (Ʇ);
  ledningen til en magnetkontakt bærer bare 24 V DC.
- **To kanaler:** kanal 1 = portåpning (puls), kanal 2 = 24 V LED-lampe
  (kvittering ved porten). S1 =
  magnetkontakt mot 0 V, i frakoblet modus (`detached`) slik at inngangen
  bare rapporterer og ikke styrer releet.
- **Puls i selve Shellyen:** auto-av-timer på kanal 1 (f.eks. 1 s), slik
  at releet slipper selv om nokkel feiler midt i en åpning.
- **Sikring:** Shelly Cloud, Matter og Shelly-AP av. Lokalt passord
  (digest-autentisering) er utsatt — Jørn 2026-12-07: ikke passord ennå.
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
