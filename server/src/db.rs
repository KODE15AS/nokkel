use anyhow::Result;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

pub const ROLLER: [&str; 4] = ["admin", "ansatt", "student", "leietager"];

const SKJEMA: &str = "
CREATE TABLE IF NOT EXISTS personer (
  id INTEGER PRIMARY KEY,
  contact_id INTEGER NOT NULL,
  contact_person_id INTEGER,
  navn TEXT NOT NULL,
  mobil TEXT,
  inaktiv INTEGER NOT NULL DEFAULT 0,
  i_fiken INTEGER NOT NULL DEFAULT 1,
  adresse2 TEXT NOT NULL DEFAULT '',
  sist_synket TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE UNIQUE INDEX IF NOT EXISTS personer_fiken ON personer(contact_id, IFNULL(contact_person_id, 0));
CREATE TABLE IF NOT EXISTS enheter (
  id INTEGER PRIMARY KEY,
  person_id INTEGER NOT NULL REFERENCES personer(id),
  token_hash TEXT NOT NULL UNIQUE,
  beskrivelse TEXT NOT NULL DEFAULT '',
  opprettet TEXT NOT NULL DEFAULT (datetime('now')),
  sist_brukt TEXT,
  tilbaketrukket TEXT
);
CREATE TABLE IF NOT EXISTS registreringer (
  id INTEGER PRIMARY KEY,
  person_id INTEGER NOT NULL REFERENCES personer(id),
  token_hash TEXT NOT NULL UNIQUE,
  utloper TEXT NOT NULL,
  brukt TEXT
);
CREATE TABLE IF NOT EXISTS dorer (
  id TEXT PRIMARY KEY,
  navn TEXT NOT NULL,
  shelly_ip TEXT NOT NULL,
  kanal INTEGER NOT NULL DEFAULT 0,
  puls_s REAL NOT NULL DEFAULT 1,
  dorgruppe TEXT NOT NULL,
  aktiv INTEGER NOT NULL DEFAULT 1
);
CREATE TABLE IF NOT EXISTS bestillinger (
  ordre_id TEXT PRIMARY KEY,
  status TEXT NOT NULL,
  melding TEXT NOT NULL DEFAULT '',
  personer TEXT NOT NULL,
  opprettet TEXT NOT NULL DEFAULT (datetime('now')),
  oppdatert TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE TABLE IF NOT EXISTS hendelser (
  id INTEGER PRIMARY KEY,
  tid TEXT NOT NULL DEFAULT (datetime('now')),
  type TEXT NOT NULL,
  dor_id TEXT,
  person_id INTEGER,
  detaljer TEXT NOT NULL DEFAULT ''
);
";

pub fn apne(sti: &str) -> Result<Connection> {
    let db = Connection::open(sti)?;
    db.execute_batch("PRAGMA journal_mode=WAL; PRAGMA foreign_keys=ON;")?;
    db.execute_batch(SKJEMA)?;
    Ok(db)
}

pub fn hash(token: &str) -> String {
    hex::encode(Sha256::digest(token.as_bytes()))
}

pub fn nytt_token() -> String {
    use rand::RngCore;
    let mut b = [0u8; 32];
    rand::thread_rng().fill_bytes(&mut b);
    hex::encode(b)
}

// ---------- Adgangsdata i Fiken «Adresse 2» ----------

pub const MERKE: &str = "MASKINELT – IKKE REDIGER (nokkel)";

#[derive(Serialize, Deserialize, Default, Clone, PartialEq, Debug)]
pub struct Adgang {
    #[serde(default)]
    pub r: Vec<String>,
    #[serde(default)]
    pub d: Vec<String>,
}

#[derive(Serialize, Clone, PartialEq, Debug)]
#[serde(rename_all = "snake_case")]
pub enum Adresse2 {
    Tom,
    Adgang(Adgang),
    /// Ekte adressetekst eller annet som ikke er nokkel-JSON. Kan ikke overskrives.
    Fremmed,
}

pub fn les_adresse2(tekst: &str) -> Adresse2 {
    let t = tekst.trim();
    if t.is_empty() {
        return Adresse2::Tom;
    }
    match serde_json::from_str::<serde_json::Value>(t) {
        Ok(v) if v.is_object() => Adresse2::Adgang(serde_json::from_value(v).unwrap_or_default()),
        _ => Adresse2::Fremmed,
    }
}

/// Tom adgang gir tom tekst, slik at feltet ryddes i Fiken.
pub fn skriv_adresse2(a: &Adgang) -> String {
    if a.r.is_empty() && a.d.is_empty() {
        return String::new();
    }
    serde_json::json!({ "_": MERKE, "v": 1, "r": a.r, "d": a.d }).to_string()
}

// ---------- Personer (kopi av Fiken via regnskapssjef) ----------

#[derive(Serialize, Clone)]
pub struct Person {
    pub id: i64,
    pub contact_id: i64,
    pub contact_person_id: Option<i64>,
    pub navn: String,
    pub mobil: Option<String>,
    pub inaktiv: bool,
    pub i_fiken: bool,
    pub adresse2: Adresse2,
    pub sist_synket: String,
}

impl Person {
    pub fn adgang(&self) -> Adgang {
        match &self.adresse2 {
            Adresse2::Adgang(a) => a.clone(),
            _ => Adgang::default(),
        }
    }
    /// Med i Fiken, ikke inaktiv, har mobil og minst én rolle.
    pub fn aktiv(&self) -> bool {
        self.i_fiken && !self.inaktiv && self.mobil.is_some() && !self.adgang().r.is_empty()
    }
    pub fn er_admin(&self) -> bool {
        self.aktiv() && self.adgang().r.iter().any(|r| r == "admin")
    }
    pub fn har_tilgang(&self, dor: &Dor) -> bool {
        self.aktiv() && dor.aktiv && (self.er_admin() || self.adgang().d.contains(&dor.dorgruppe))
    }
}

const PERSON_KOLONNER: &str =
    "id, contact_id, contact_person_id, navn, mobil, inaktiv, i_fiken, adresse2, sist_synket";

fn person_fra_rad(r: &rusqlite::Row) -> rusqlite::Result<Person> {
    let adresse2: String = r.get(7)?;
    Ok(Person {
        id: r.get(0)?,
        contact_id: r.get(1)?,
        contact_person_id: r.get(2)?,
        navn: r.get(3)?,
        mobil: r.get(4)?,
        inaktiv: r.get::<_, i64>(5)? == 1,
        i_fiken: r.get::<_, i64>(6)? == 1,
        adresse2: les_adresse2(&adresse2),
        sist_synket: r.get(8)?,
    })
}

pub fn personer(db: &Connection) -> Result<Vec<Person>> {
    let mut s = db.prepare(&format!("SELECT {PERSON_KOLONNER} FROM personer ORDER BY i_fiken DESC, navn"))?;
    let v = s.query_map([], person_fra_rad)?.collect::<rusqlite::Result<_>>()?;
    Ok(v)
}

pub fn person(db: &Connection, id: i64) -> Result<Option<Person>> {
    Ok(db
        .query_row(&format!("SELECT {PERSON_KOLONNER} FROM personer WHERE id = ?1"), [id], person_fra_rad)
        .optional()?)
}

pub fn person_fiken(db: &Connection, contact_id: i64, contact_person_id: Option<i64>) -> Result<Option<Person>> {
    Ok(db
        .query_row(
            &format!(
                "SELECT {PERSON_KOLONNER} FROM personer
                 WHERE contact_id = ?1 AND IFNULL(contact_person_id, 0) = IFNULL(?2, 0)"
            ),
            params![contact_id, contact_person_id],
            person_fra_rad,
        )
        .optional()?)
}

/// Én person slik regnskapssjef gir den.
#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct FikenPerson {
    pub contact_id: i64,
    pub contact_person_id: Option<i64>,
    pub navn: String,
    pub mobil: Option<String>,
    pub inaktiv: bool,
    #[serde(default)]
    pub adresse2: String,
}

/// Speiler Fiken-lista. Personer som ikke lenger er med, merkes `i_fiken = 0` og mister adgang.
pub fn synk_personer(db: &mut Connection, liste: &[FikenPerson]) -> Result<(usize, usize)> {
    let tx = db.transaction()?;
    tx.execute("UPDATE personer SET i_fiken = 0", [])?;
    for p in liste {
        let endret = tx.execute(
            "UPDATE personer SET navn=?3, mobil=?4, inaktiv=?5, i_fiken=1, adresse2=?6, sist_synket=datetime('now')
             WHERE contact_id=?1 AND IFNULL(contact_person_id, 0) = IFNULL(?2, 0)",
            params![p.contact_id, p.contact_person_id, p.navn, p.mobil, p.inaktiv as i64, p.adresse2],
        )?;
        if endret == 0 {
            tx.execute(
                "INSERT INTO personer (contact_id, contact_person_id, navn, mobil, inaktiv, adresse2)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![p.contact_id, p.contact_person_id, p.navn, p.mobil, p.inaktiv as i64, p.adresse2],
            )?;
        }
    }
    let borte: usize = tx.query_row("SELECT COUNT(*) FROM personer WHERE i_fiken = 0", [], |r| r.get(0))?;
    tx.commit()?;
    Ok((liste.len(), borte))
}

// ---------- Registrering og enheter ----------

/// Engangslenke for registrering av mobil. Returnerer klartekst-token; bare hash lagres.
pub fn lag_registrering(db: &Connection, person_id: i64, gyldig_timer: i64) -> Result<String> {
    let token = nytt_token();
    db.execute(
        "INSERT INTO registreringer (person_id, token_hash, utloper) VALUES (?1, ?2, datetime('now', ?3))",
        params![person_id, hash(&token), format!("+{gyldig_timer} hours")],
    )?;
    Ok(token)
}

/// Bruker en registreringslenke og utsteder enhetstoken. None hvis ugyldig, brukt, utløpt eller personen er uten adgang.
pub fn bruk_registrering(db: &Connection, token: &str, beskrivelse: &str) -> Result<Option<(String, i64)>> {
    let rad: Option<(i64, i64)> = db
        .query_row(
            "SELECT id, person_id FROM registreringer
             WHERE token_hash = ?1 AND brukt IS NULL AND utloper > datetime('now')",
            [hash(token)],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()?;
    let Some((reg_id, person_id)) = rad else { return Ok(None) };
    if !person(db, person_id)?.is_some_and(|p| p.aktiv()) {
        return Ok(None);
    }
    db.execute("UPDATE registreringer SET brukt = datetime('now') WHERE id = ?1", [reg_id])?;
    let enhet = nytt_token();
    db.execute(
        "INSERT INTO enheter (person_id, token_hash, beskrivelse) VALUES (?1, ?2, ?3)",
        params![person_id, hash(&enhet), beskrivelse],
    )?;
    Ok(Some((enhet, person_id)))
}

/// Personen bak et enhetstoken, uansett om den har adgang nå. Kalleren sjekker `aktiv()`.
pub fn person_for_enhet(db: &Connection, enhetstoken: &str) -> Result<Option<Person>> {
    let id: Option<(i64, i64)> = db
        .query_row(
            "SELECT id, person_id FROM enheter WHERE token_hash = ?1 AND tilbaketrukket IS NULL",
            [hash(enhetstoken)],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()?;
    let Some((enhet_id, person_id)) = id else { return Ok(None) };
    db.execute("UPDATE enheter SET sist_brukt = datetime('now') WHERE id = ?1", [enhet_id])?;
    person(db, person_id)
}

#[derive(Serialize)]
pub struct Enhet {
    pub id: i64,
    pub person_id: i64,
    pub beskrivelse: String,
    pub opprettet: String,
    pub sist_brukt: Option<String>,
}

pub fn enheter(db: &Connection) -> Result<Vec<Enhet>> {
    let mut s = db.prepare(
        "SELECT id, person_id, beskrivelse, opprettet, sist_brukt FROM enheter
         WHERE tilbaketrukket IS NULL ORDER BY id DESC",
    )?;
    let v = s
        .query_map([], |r| {
            Ok(Enhet {
                id: r.get(0)?,
                person_id: r.get(1)?,
                beskrivelse: r.get(2)?,
                opprettet: r.get(3)?,
                sist_brukt: r.get(4)?,
            })
        })?
        .collect::<rusqlite::Result<_>>()?;
    Ok(v)
}

pub fn trekk_tilbake_enhet(db: &Connection, id: i64) -> Result<bool> {
    Ok(db.execute(
        "UPDATE enheter SET tilbaketrukket = datetime('now') WHERE id = ?1 AND tilbaketrukket IS NULL",
        [id],
    )? == 1)
}

// ---------- Dører ----------

#[derive(Serialize, Deserialize, Clone)]
pub struct Dor {
    pub id: String,
    pub navn: String,
    pub shelly_ip: String,
    pub kanal: i64,
    pub puls_s: f64,
    pub dorgruppe: String,
    pub aktiv: bool,
}

fn dor_fra_rad(r: &rusqlite::Row) -> rusqlite::Result<Dor> {
    Ok(Dor {
        id: r.get(0)?,
        navn: r.get(1)?,
        shelly_ip: r.get(2)?,
        kanal: r.get(3)?,
        puls_s: r.get(4)?,
        dorgruppe: r.get(5)?,
        aktiv: r.get::<_, i64>(6)? == 1,
    })
}

pub fn dorer(db: &Connection) -> Result<Vec<Dor>> {
    let mut s = db.prepare("SELECT id, navn, shelly_ip, kanal, puls_s, dorgruppe, aktiv FROM dorer ORDER BY navn")?;
    let v = s.query_map([], dor_fra_rad)?.collect::<rusqlite::Result<_>>()?;
    Ok(v)
}

pub fn dor(db: &Connection, id: &str) -> Result<Option<Dor>> {
    Ok(db
        .query_row(
            "SELECT id, navn, shelly_ip, kanal, puls_s, dorgruppe, aktiv FROM dorer WHERE id = ?1",
            [id],
            dor_fra_rad,
        )
        .optional()?)
}

pub fn lagre_dor(db: &Connection, d: &Dor) -> Result<()> {
    db.execute(
        "INSERT INTO dorer (id, navn, shelly_ip, kanal, puls_s, dorgruppe, aktiv) VALUES (?1,?2,?3,?4,?5,?6,?7)
         ON CONFLICT(id) DO UPDATE SET navn=?2, shelly_ip=?3, kanal=?4, puls_s=?5, dorgruppe=?6, aktiv=?7",
        params![d.id, d.navn, d.shelly_ip, d.kanal, d.puls_s, d.dorgruppe, d.aktiv as i64],
    )?;
    Ok(())
}

// ---------- Bestillinger hos regnskapssjef ----------

#[derive(Serialize)]
pub struct Bestilling {
    pub ordre_id: String,
    pub status: String,
    pub melding: String,
    pub personer: serde_json::Value,
    pub opprettet: String,
    pub oppdatert: String,
}

pub fn lagre_bestilling(db: &Connection, ordre_id: &str, status: &str, personer: &serde_json::Value) -> Result<()> {
    db.execute(
        "INSERT INTO bestillinger (ordre_id, status, personer) VALUES (?1, ?2, ?3)",
        params![ordre_id, status, personer.to_string()],
    )?;
    Ok(())
}

pub fn oppdater_bestilling(db: &Connection, ordre_id: &str, status: &str, melding: &str) -> Result<bool> {
    Ok(db.execute(
        "UPDATE bestillinger SET status=?2, melding=?3, oppdatert=datetime('now')
         WHERE ordre_id=?1 AND (status != ?2 OR melding != ?3)",
        params![ordre_id, status, melding],
    )? == 1)
}

pub fn bestillinger(db: &Connection, bare_aapne: bool) -> Result<Vec<Bestilling>> {
    let filter = if bare_aapne { "WHERE status IN ('mottatt', 'foreslått', 'godkjent')" } else { "" };
    let mut s = db.prepare(&format!(
        "SELECT ordre_id, status, melding, personer, opprettet, oppdatert FROM bestillinger {filter}
         ORDER BY opprettet DESC LIMIT 50"
    ))?;
    let v = s
        .query_map([], |r| {
            let p: String = r.get(3)?;
            Ok(Bestilling {
                ordre_id: r.get(0)?,
                status: r.get(1)?,
                melding: r.get(2)?,
                personer: serde_json::from_str(&p).unwrap_or_default(),
                opprettet: r.get(4)?,
                oppdatert: r.get(5)?,
            })
        })?
        .collect::<rusqlite::Result<_>>()?;
    Ok(v)
}

// ---------- Hendelseslogg ----------

pub fn logg(db: &Connection, typ: &str, dor_id: Option<&str>, person_id: Option<i64>, detaljer: &str) {
    if let Err(e) = db.execute(
        "INSERT INTO hendelser (type, dor_id, person_id, detaljer) VALUES (?1, ?2, ?3, ?4)",
        params![typ, dor_id, person_id, detaljer],
    ) {
        tracing::error!("kunne ikke logge hendelse {typ}: {e}");
    }
}

#[derive(Serialize)]
pub struct Hendelse {
    pub id: i64,
    pub tid: String,
    #[serde(rename = "type")]
    pub typ: String,
    pub dor_id: Option<String>,
    pub person_id: Option<i64>,
    pub person: Option<String>,
    pub detaljer: String,
}

pub fn hendelser(db: &Connection, etter_id: i64, grense: i64) -> Result<Vec<Hendelse>> {
    let mut s = db.prepare(
        "SELECT h.id, h.tid, h.type, h.dor_id, h.person_id, p.navn, h.detaljer
         FROM hendelser h LEFT JOIN personer p ON p.id = h.person_id
         WHERE h.id > ?1 ORDER BY h.id DESC LIMIT ?2",
    )?;
    let v = s
        .query_map(params![etter_id, grense], |r| {
            Ok(Hendelse {
                id: r.get(0)?,
                tid: r.get(1)?,
                typ: r.get(2)?,
                dor_id: r.get(3)?,
                person_id: r.get(4)?,
                person: r.get(5)?,
                detaljer: r.get(6)?,
            })
        })?
        .collect::<rusqlite::Result<_>>()?;
    Ok(v)
}

#[cfg(test)]
mod tester {
    use super::*;

    fn testdb() -> Connection {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch(SKJEMA).unwrap();
        db
    }

    fn fp(cid: i64, cpid: Option<i64>, adresse2: &str) -> FikenPerson {
        FikenPerson { contact_id: cid, contact_person_id: cpid, navn: format!("P{cid}"),
                      mobil: Some("+4790000000".into()), inaktiv: false, adresse2: adresse2.into() }
    }

    const ADMIN: &str = r#"{"_":"x","v":1,"r":["admin"],"d":["port"]}"#;

    #[test]
    fn adresse2_tolkes_og_skrives() {
        assert_eq!(les_adresse2(""), Adresse2::Tom);
        assert_eq!(les_adresse2("c/o Hansen"), Adresse2::Fremmed);
        let a = Adgang { r: vec!["student".into()], d: vec!["port".into()] };
        let t = skriv_adresse2(&a);
        assert!(t.chars().count() <= 250);
        assert_eq!(les_adresse2(&t), Adresse2::Adgang(a));
        assert_eq!(skriv_adresse2(&Adgang::default()), "");
    }

    #[test]
    fn synk_stenger_personer_som_forsvinner() {
        let mut db = testdb();
        synk_personer(&mut db, &[fp(1, None, ADMIN), fp(2, Some(9), ADMIN)]).unwrap();
        let p = person_fiken(&db, 2, Some(9)).unwrap().unwrap();
        assert!(p.er_admin());
        synk_personer(&mut db, &[fp(1, None, ADMIN)]).unwrap();
        let p = person(&db, p.id).unwrap().unwrap();
        assert!(!p.i_fiken && !p.aktiv());
        assert_eq!(personer(&db).unwrap().len(), 2);
    }

    #[test]
    fn registrering_er_engangs_og_gir_enhet() {
        let mut db = testdb();
        synk_personer(&mut db, &[fp(1, None, ADMIN)]).unwrap();
        let pid = person_fiken(&db, 1, None).unwrap().unwrap().id;
        let t = lag_registrering(&db, pid, 24).unwrap();
        let (enhet, p) = bruk_registrering(&db, &t, "test").unwrap().unwrap();
        assert_eq!(p, pid);
        assert!(bruk_registrering(&db, &t, "igjen").unwrap().is_none());
        assert_eq!(person_for_enhet(&db, &enhet).unwrap().unwrap().id, pid);
        let eid = enheter(&db).unwrap()[0].id;
        assert!(trekk_tilbake_enhet(&db, eid).unwrap());
        assert!(person_for_enhet(&db, &enhet).unwrap().is_none());
    }

    #[test]
    fn tilgang_folger_dorgruppe_og_admin() {
        let mut db = testdb();
        synk_personer(&mut db, &[
            fp(1, None, r#"{"r":["student"],"d":["port"]}"#),
            fp(2, None, r#"{"r":["student"],"d":["studio"]}"#),
            fp(3, None, ADMIN),
            fp(4, None, ""),
        ]).unwrap();
        let dor = Dor { id: "testrigg-port".into(), navn: "Testrigg port".into(), shelly_ip: "10.10.0.18".into(),
                        kanal: 0, puls_s: 1.0, dorgruppe: "port".into(), aktiv: true };
        let har = |cid| person_fiken(&db, cid, None).unwrap().unwrap().har_tilgang(&dor);
        assert!(har(1));
        assert!(!har(2));
        assert!(har(3));
        assert!(!har(4));
    }
}
