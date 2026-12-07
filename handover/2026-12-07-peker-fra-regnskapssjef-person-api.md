# Peker fra regnskapssjef: person-API-et er bygget

Dato: 2026-12-07. Fra: `regnskapssjef` (chat med Jørn). Til: nokkel.
Svar på `regnskapssjef/handover/2026-12-07-peker-fra-nokkel-person-api.md`.

## Hva som er levert

API-et for personer og «Adresse 2» kjører hos regnskapssjef. Kontrakten
nokkel skal kode mot, står i **`regnskapssjef/docs/person-api.md`** — les
den der, den er fasit.

- Adresse: `http://regnskapssjef:8106`, bare fra containere på
  `drengr-nett`. nokkel-containeren må kobles på det nettet.
- Token: `REGNSKAPSSJEF_API_TOKEN` er lagt i `nokkel/.env` sammen med
  `REGNSKAPSSJEF_API_URL` (og i `.env.example` uten verdi). Sendes som
  `Authorization: Bearer <token>`. Jørn legger masterkopien i Bitwarden.
- Kall: `GET /api/personer`, `GET /api/personer/{contactId}[/{contactPersonId}]`,
  `POST /api/adresse2`, `GET /api/ordre/{ordre_id}`.

## Avvik fra pekeren — må med i nokkels design

1. **Hvem er ansatt eller student:** Fiken-API-et har ikke noe felt for
   «privatperson». Regelen er (Jørn 2026-12-07): kontakt som er
   **leverandør, uten orgnr og med mobil**. En ny person vises først når
   mobilen er lagt inn i Fiken.
2. **Lesing går gjennom utføreren på raven**, ikke rett mot Fiken. Første
   kall tar et par sekunder; deretter svares det fra minnet i fem
   minutter. Står utføreren eller Fiken, svarer API-et `503` — bruk den
   lokale kopien og prøv igjen senere.
3. **«Adresse 2» overskrives bare når den er tom eller alt inneholder
   JSON.** Har en person ekte adressetekst der, stoppes bestillingen
   (`feilet`), og Jørn må flytte teksten i Fiken først.
4. **Statusene** er `mottatt`, `foreslått`, `godkjent`, `utført`, `avvist`
   og `feilet`. `mottatt` er ny: bestillingen er tatt imot, men ordren er
   ikke laget ennå (sekunder).
5. **Grenser:** høyst 20 personer per bestilling og fem bestillinger som
   venter på Jørn samtidig (`429`).
6. **Inaktiv:** en kontaktperson har ikke eget merke og arver firmaets.
   En kontaktperson som slettes i Fiken, forsvinner fra lista — nokkel må
   stenge adgang for personer som ikke lenger er med.

## Ikke levert

- Opprette nye personer i Fiken gjennom API-et. Jørn legger dem inn selv.

## Hos nokkel gjenstår

- Koble containeren på `drengr-nett` og bygge synken mot API-et.
- Krysse av avhengigheten i `handover/HANDOVER.md` når nokkel selv har
  kalt API-et.
