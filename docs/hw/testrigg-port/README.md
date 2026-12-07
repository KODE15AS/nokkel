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
- [ ] **Polaritet** + og − på 24VDC OUTPUT, og at spenningen ligger i
      21,6–26,4 V.
- [ ] **Belastning:** Shelly < 1,4 W i tillegg til fotocelle/sikkerhetslist.
- [ ] Arbeid i styreboksen gjøres **strømløst** (230/400 V til motoren).
      Arbeid på fast installasjon utføres av kvalifisert person.

## Shelly-oppsett

- Profil: to kanaler (switch), ikke cover-modus.
- Kanal 1: auto-av etter 1 s (puls), oppstartstilstand av.
- Kanal 2: ikke i bruk.
- S1 (etappe 2): frakoblet modus (`detached`) — rapporterer bare.
  Magnetkontakten kobles mellom 0 V og S1.
- Lokalt passord på, Shelly Cloud av, fast IP i `enhetsnett`/kontor-wifi.
