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

## Koblingen

Shelly 2PM Gen4 har **ikke** potensialfri kontakt; O1 legger ut +24 V.
Derfor styrer O1 et mellomrelé K1, og K1s sluttekontakt tar plassen til
mottakerens sorte ledere nr. 3–4.

| Fra | Til |
|---|---|
| Styrekort 24VDC OUTPUT + | Shelly `+` |
| Styrekort 24VDC OUTPUT − | Shelly `Ʇ` og K1 `A2` |
| Shelly `O1` | K1 `A1` |
| K1 `COM (11)` | Klemmen der sort nr. 3 satt |
| K1 `NO (14)` | Klemmen der sort nr. 4 satt |
| (Etappe 2) +24 V via magnetkontakt | Shelly `S1` |

**K1:** et smalt 24 V DC-relémodul med én sluttekontakt og innebygd
frihjulsdiode (f.eks. Finder 38.51 med 24 V DC-spole, eller tilsvarende
grensesnittrelé). Kontakten belastes bare med styrekortets
inngangssignal.

**Under test** kan K1-kontakten kobles **parallelt** med mottakerens sorte
ledere i stedet for å erstatte dem. Da virker fjernkontrollene fortsatt,
og mottakeren fjernes når nokkel er verifisert.

## Før kobling — må bekreftes

- [ ] **Hvilken inngang mottakeren går til.** Bildene viser sorte ledere på
      OPEN/CLOSE-klemmene og felles; les merkingen og noter nøyaktig hvilke
      to klemmer nr. 3 og 4 sitter i. Er det en impuls-/steg-inngang
      (åpne–stopp–lukke), blir oppførselen den samme som fjernkontrollen.
- [ ] **Spenningen på 24VDC OUTPUT** med multimeter: Shelly krever
      24 V DC ±10 % (21,6–26,4 V) og riktig polaritet. Er utgangen AC eller
      utenfor området, trengs egen 24 V DC-forsyning.
- [ ] **Strøm fra 24VDC OUTPUT:** Shelly < 1,4 W og K1-spolen ca. 0,5 W.
      Sjekk at utgangen tåler det i tillegg til fotocelle/sikkerhetslist.
- [ ] Arbeid i styreboksen gjøres **strømløst** (230/400 V til motoren).
      Arbeid på fast installasjon utføres av kvalifisert person.

## Shelly-oppsett

- Profil: to kanaler (switch), ikke cover-modus.
- Kanal 1: auto-av etter 1 s (puls), oppstartstilstand av.
- Kanal 2: ikke i bruk.
- S1: frakoblet modus (`detached`) — rapporterer bare.
- Lokalt passord på, Shelly Cloud av, fast IP i `enhetsnett`/kontor-wifi.
