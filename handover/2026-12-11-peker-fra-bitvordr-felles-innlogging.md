# Peker fra bitvordr: nokkel blir felles innlogging

Dato: 2026-12-11. Fra: `bitvordr` (Chat 0 med Jørn). Til: nokkel.
Normforslaget står i
`raven-platform/handover/2026-12-11-peker-fra-bitvordr-innlogging-og-kontoer.md`.

## Hva som er besluttet

Jørn 11.12.2026: én innlogging skal gjelde alle drenger. Det omgjør
beslutning 1 i `handover/HANDOVER.md` («Alt samles i `nokkel`. Ingen felles
innloggingsdrengr …»). Beslutningen endres først når normen «innlogging» er
vedtatt i `raven-platform`.

## Forslag til rollen

- `nokkel` blir innloggingstjenesten for alle drenger: registrert mobil og
  token på enheten, som i dag.
- Ingen felles cookie for `.kode15.app`. En drengr sender brukeren til
  `nokkel`, som sender tilbake en kortlevd, signert billett som bare
  gjelder den drengen. Drengen sjekker signaturen og setter sin egen
  cookie.
- Roller hentes fra `kontakter`, ikke fra «Adresse 2».

## Første konsument

`bitvordr` (Jørn med rollen «super admin»). Skriving der krever registrert
enhet og kode, ikke bare SMS. Bitvordr bruker Tailscale til felles
innlogging er i drift, så dette haster ikke.

## Ikke gjør ennå

Ikke bygg noe før normen er vedtatt.
