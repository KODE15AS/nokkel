# Testrigg port

Portmotor fra Ovitor Oy (type KVRF05MI-22, 3~400/230 V, 0,5 kW) med
styrekort i lokket, i dag styrt av en 433 MHz-mottaker. Mottakeren byttes
mot Shelly 2PM Gen4 ([`../shelly-2pm-gen4/`](../shelly-2pm-gen4/)) slik at
porten kan åpnes fra nokkel. Første dør i etappe 1.

![Koblingsskjema](koblingsskjema.svg)

## Bilder (2026-12-07)

| Bilde | Viser |
|---|---|
| [`01-oversikt-portmotor.jpeg`](01-oversikt-portmotor.jpeg) | Motor og åpen styreboks |
| [`02-styreboks-og-mottaker-rs433.jpeg`](02-styreboks-og-mottaker-rs433.jpeg) | Mottaker RS433 (13270040) med typeskilt |
| [`03-rekkeklemmer-styrekort.jpeg`](03-rekkeklemmer-styrekort.jpeg) | Rekkeklemmer: 24VDC OUTPUT, PHOTO, SAFETY DEVICE, OPEN, CLOSE |
| [`04-typeskilt-ovitor-motor.jpeg`](04-typeskilt-ovitor-motor.jpeg) | Typeskilt motor |

## Dagens mottaker (fra typeskiltet)

RS433, 433,92 MHz, art.nr. 13270040, V2.1:

| Leder | Funksjon |
|---|---|
| Nr. 5 brun | +24 V ac/dc (forsyning) |
| Nr. 6 blå | 24 V ac/dc (forsyning) |
| Nr. 3–4 sort | Potensialfri relékontakt (kommando) |

## Koblingen (revidert 2026-12-07)

Styrekortet gir **24 V DC** (trykt «24VDC OUTPUT» på kortet, bekreftet av
Jørn). Shelly 2PM Gen4 i DC-drift (datablad s. 10): klemme **N = +24 V**,
klemmene **L = Ʇ (0 V)**, og relé 1 slutter **O1 mot L, altså mot 0 V**.
O1 trekker dermed OPEN ned til 0 V — samme virkning som mottakerens
relékontakt mellom OPEN og felles, så lenge felles er styrekortets 0 V.
Da trengs **ikke mellomrelé**.

| Fra | Til |
|---|---|
| Styrekort 24VDC OUTPUT + | Shelly `N` (+) |
| Styrekort 24VDC OUTPUT − | Shelly `L` (Ʇ) |
| Shelly `O1` | Klemmen der sort nr. 3 satt (OPEN) |
| — | Klemmen der sort nr. 4 satt (felles) brukes ikke; felles = 0 V |
| (Etappe 2) 0 V via magnetkontakt | Shelly `S1` |
| +24 V → LED-lampe (+) | LED-lampe (−) → Shelly `O2` |
| 0 V → trykknapp innside (slutte) | Shelly `S2` |

### Trykknapp på S2 (betjening fra innsiden)

Ønsket oppførsel ved trykk:

| Portens tilstand | Trykk gir |
|---|---|
| Helt nede | Går opp |
| Helt oppe | Går ned |
| I bevegelse | Stopper |
| Stoppet | Går i motsatt retning |

Dette er en vanlig **steglogikk** i portstyringer, og fjernkontrollen
(én knapp, én relékontakt) bruker trolig allerede den samme inngangen. Derfor
gjør knappen nøyaktig det fjernkontrollen gjør: [`shelly-skript.js`](shelly-skript.js)
gir én puls på O1 ved trykk på S2, og styrekortet står for sekvensen.
Skriptet kjører lokalt i Shellyen og virker uten nett og uten nokkel.

Knappen er en vanlig slutte-trykknapp mellom 0 V og S2 (24 V DC i
ledningen).

### LED-lampe på O2 (kvittering ved porten)

O2 slutter mot 0 V som O1, så en 24 V DC LED-lampe kobles mellom +24 V og
O2 — slik Shelly tegner lasten i DC-skjemaet. Ingen ekstra komponenter.

- **Lampe:** 24 V DC LED-signallampe for utendørs bruk (IP65), f.eks. en
  22 mm indikator eller et lite varsellys. Typisk 20–100 mA (0,5–2,4 W).
- **Bruk:** tennes i samme øyeblikk som O1 gir puls — fra nokkel eller fra
  knappen — og lyser i portens gangtid (`GANGTID_S` i skriptet, minst
  3–5 s). Brukeren ser da ved porten at kommandoen kom fram før porten
  begynner å gå, og lampen lyser mens porten går. nokkel trenger bare å
  pulse O1; skriptet tenner lampen.
- **Ikke blink med releet:** hvert blink er et mekanisk relé-slag og
  sliter på releet. Ønskes blink, velg en lampe med innebygd blink og la
  Shelly bare slå den på og av.
- Lampen belaster 24VDC OUTPUT i tillegg til Shelly (se belastning under).

**Under test** kan O1 kobles **parallelt** med mottakerens sorte nr. 3,
med mottakeren fortsatt på plass. Da virker fjernkontrollene fortsatt, og
mottakeren fjernes når nokkel er verifisert.

**Hvis felles ikke er 0 V** (f.eks. en isolert inngang): bruk et 24 V
DC-mellomrelé — spole mellom N (+24 V) og O1, sluttekontakten på klemmene
der sort nr. 3 og 4 satt.

## Før kobling — må bekreftes

- [x] **24 V DC** på 24VDC OUTPUT — trykt på kortet, bekreftet av Jørn.
- [ ] **Felles = 0 V:** mål motstand (strømløst, ~0 Ω) eller spenning
      (påslått, 0 V) mellom klemmen der sort nr. 4 satt og 24VDC OUTPUT −.
- [ ] **Hvilken klemme sort nr. 3 sitter i** (OPEN eller impuls/steg),
      og spenningen på den mot 0 V i hvile (forventet positiv, f.eks. 24 V).
- [ ] **Steglogikk:** test fjernkontrollen i dag — gir én knapp åpne –
      stopp – lukke – stopp – motsatt? Hvis ja, virker S2 som ønsket. Hvis
      inngangen bare åpner, må sekvensen lages i Shelly med egne utganger
      til CLOSE og STOP (ikke ledige når O2 brukes til LED).
- [ ] **Gangtid:** mål tiden porten bruker fra helt nede til helt oppe, og
      sett `GANGTID_S` i skriptet.
- [ ] **Polaritet** + og − på 24VDC OUTPUT, og at spenningen ligger i
      21,6–26,4 V.
- [ ] **Belastning:** Shelly < 1,4 W pluss LED-lampen (opptil ~2,4 W), i
      tillegg til fotocelle/sikkerhetslist. Sjekk hva 24VDC OUTPUT tåler.
- [ ] Arbeid i styreboksen gjøres **strømløst** (230/400 V til motoren).
      Arbeid på fast installasjon utføres av kvalifisert person.

## Installert enhet (benktest på kontoret 2026-12-07)

| | |
|---|---|
| Navn | `nokkel-testrigg-port` |
| ID / MAC | `shelly2pmg4-58e6c5366a78` / 58:E6:C5:36:6A:78 |
| IP | 10.10.0.18 på KODE15 (DHCP; reservasjon ikke lagt inn ennå) |
| Firmware | 2.1.1 (oppdatert fra 1.7.99) |
| Profil | `switch` (levert som `cover`) |
| Sikring | Shelly-AP av, Cloud av, Matter av. **Lokalt passord av** (Jørn 2026-12-07: ikke passord ennå) |
| Nås fra | raven (wlo1) og docker-nettet `enhetsnett` — verifisert |

Verifisert på benken med 24 V DC og LED på O2: puls på O1 slo av etter
1 s, LED-en lyste i 20 s (bekreftet visuelt av Jørn). S2 kortsluttet mot
0 V ga puls på O1 og LED i 20 s (bekreftet av Jørn) — hele kjeden
knapp → skript → O1 → LED virker. Porten og selve trykknappen er ikke
koblet ennå.

Lærdom (fra perioden med passord på): `curl --digest` med `POST`-kropp ga
«Bad Request» mot Shellyen; `GET /rpc/<metode>?<parametre>` med digest
virket. Gjelder når passord slås på senere.

## Shelly-oppsett

- Profil: to kanaler (switch), ikke cover-modus.
- Kanal 1 (O1): `in_mode` `detached`, auto-av etter 1 s, oppstart av.
- Kanal 2 (O2, LED): `in_mode` `detached`, oppstart av.
- S1 (etappe 2): magnetkontakt mellom 0 V og S1, rapporterer bare.
- S2: inngangstype `button`; trykknappen mellom 0 V og S2.
- Skript: [`shelly-skript.js`](shelly-skript.js), aktivert og satt til å
  starte ved oppstart.
- Lokalt passord av inntil videre (Jørn 2026-12-07); Shelly Cloud av; fast IP på kontor-wifi.
