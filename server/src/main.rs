mod db;
mod regnskapssjef;
mod shelly;
mod sms;

use anyhow::Context;
use axum::{
    extract::{Path, Query, Request, State},
    http::{header, HeaderMap, Method, StatusCode},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{get, post, put},
    Json, Router,
};
use rusqlite::Connection;
use serde::Deserialize;
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tower_http::services::{ServeDir, ServeFile};
use tower_http::set_header::SetResponseHeaderLayer;

use db::{Adgang, Adresse2, Dor, Person};

const COOKIE: &str = "nokkel_enhet";

struct App {
    db: Mutex<Connection>,
    base_url: String,
    cookie_secure: bool,
    hendelser_token: String,
    rs: regnskapssjef::Regnskapssjef,
    sms: sms::Sms,
    synk: Mutex<Value>,
}

type Delt = Arc<App>;

struct Feil(StatusCode, String);

impl IntoResponse for Feil {
    fn into_response(self) -> Response {
        (self.0, Json(json!({ "feil": self.1 }))).into_response()
    }
}

impl From<anyhow::Error> for Feil {
    fn from(e: anyhow::Error) -> Self {
        tracing::error!("{e:#}");
        Feil(StatusCode::INTERNAL_SERVER_ERROR, "intern feil".into())
    }
}

fn feil(kode: StatusCode, tekst: &str) -> Feil {
    Feil(kode, tekst.into())
}

type Svar<T> = Result<T, Feil>;

fn env(navn: &str, standard: &str) -> String {
    std::env::var(navn).ok().filter(|v| !v.is_empty()).unwrap_or_else(|| standard.into())
}

/// Bitvordr leverer hemmeligheter som filer. `<NAVN>_FIL` peker på fila;
/// uten den leses `<NAVN>` fra miljøet. En fil som mangler er en feil.
fn hemmelighet(navn: &str) -> anyhow::Result<String> {
    match std::env::var(format!("{navn}_FIL")).ok().filter(|v| !v.is_empty()) {
        Some(sti) => std::fs::read_to_string(&sti)
            .map(|v| v.trim().to_string())
            .map_err(|e| anyhow::anyhow!("{navn}_FIL kan ikke leses ({sti}): {e}")),
        None => Ok(env(navn, "")),
    }
}

fn er_slug(s: &str) -> bool {
    !s.is_empty() && s.len() <= 40 && s.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

// ---------- Innlogging: registrert enhet i informasjonskapsel ----------

fn enhetstoken(headers: &HeaderMap) -> Option<String> {
    headers.get_all(header::COOKIE).iter().filter_map(|v| v.to_str().ok()).find_map(|v| {
        v.split(';').find_map(|del| del.trim().strip_prefix(&format!("{COOKIE}=")).map(str::to_string))
    })
}

fn enhetsperson(app: &App, headers: &HeaderMap) -> Svar<Option<Person>> {
    let Some(token) = enhetstoken(headers) else { return Ok(None) };
    Ok(db::person_for_enhet(&app.db.lock().unwrap(), &token)?)
}

fn innlogget(app: &App, headers: &HeaderMap) -> Svar<Person> {
    match enhetsperson(app, headers)? {
        None => Err(feil(StatusCode::UNAUTHORIZED, "Denne telefonen er ikke registrert.")),
        Some(p) if !p.aktiv() => Err(feil(StatusCode::FORBIDDEN, "Du har ikke adgang nå.")),
        Some(p) => Ok(p),
    }
}

fn admin(app: &App, headers: &HeaderMap) -> Svar<Person> {
    let p = innlogget(app, headers)?;
    if !p.er_admin() {
        return Err(feil(StatusCode::FORBIDDEN, "Krever admin."));
    }
    Ok(p)
}

/// Endrende kall må ha `X-Nokkel: 1`. Andre nettsteder kan ikke sette den uten CORS, så dette stopper CSRF.
async fn krev_egen_header(req: Request, next: Next) -> Response {
    let endrer = !matches!(*req.method(), Method::GET | Method::HEAD);
    if endrer && req.uri().path().starts_with("/api/") && req.headers().get("x-nokkel").map(|v| v == "1") != Some(true) {
        return feil(StatusCode::FORBIDDEN, "mangler X-Nokkel").into_response();
    }
    next.run(req).await
}

// ---------- Synk mot regnskapssjef ----------

async fn synk(app: &App, fersk: bool) -> anyhow::Result<(usize, usize)> {
    let resultat = app.rs.personer(fersk).await;
    let mut status = app.synk.lock().unwrap();
    match resultat {
        Ok(liste) => {
            let (antall, borte) = db::synk_personer(&mut app.db.lock().unwrap(), &liste)?;
            *status = json!({ "ok": true, "tid": chrono::Utc::now(), "antall": antall, "borte": borte });
            Ok((antall, borte))
        }
        Err(e) => {
            let forrige = status.get("sist_ok").or(status.get("tid")).cloned().unwrap_or(Value::Null);
            *status = json!({ "ok": false, "tid": chrono::Utc::now(), "feil": e.to_string(), "sist_ok": forrige });
            Err(e)
        }
    }
}

async fn folg_bestillinger(app: &App) {
    let aapne = match db::bestillinger(&app.db.lock().unwrap(), true) {
        Ok(v) => v,
        Err(e) => return tracing::error!("bestillinger: {e:#}"),
    };
    let mut utfort = false;
    for b in aapne {
        let Ok(o) = app.rs.ordre(&b.ordre_id).await else { continue };
        let melding = o.melding.unwrap_or_default();
        let db = app.db.lock().unwrap();
        if db::oppdater_bestilling(&db, &o.ordre_id, &o.status, &melding).unwrap_or(false) {
            db::logg(&db, "bestilling", None, None, &format!("{} → {}", o.ordre_id, o.status));
            utfort |= o.status == "utført";
        }
    }
    if utfort {
        let _ = synk(app, true).await;
    }
}

async fn bakgrunn(app: Delt) {
    let mut runde: u64 = 0;
    loop {
        if runde % 10 == 0 {
            if let Err(e) = synk(&app, false).await {
                tracing::warn!("synk mot regnskapssjef: {e:#}");
            }
        }
        folg_bestillinger(&app).await;
        runde += 1;
        tokio::time::sleep(Duration::from_secs(30)).await;
    }
}

// ---------- Offentlige kall ----------

async fn meg(State(app): State<Delt>, headers: HeaderMap) -> Svar<Json<Value>> {
    let Some(p) = enhetsperson(&app, &headers)? else {
        return Ok(Json(json!({ "registrert": false })));
    };
    let dorer: Vec<Value> = db::dorer(&app.db.lock().unwrap())?
        .iter()
        .filter(|d| p.har_tilgang(d))
        .map(|d| json!({ "id": d.id, "navn": d.navn }))
        .collect();
    Ok(Json(json!({
        "registrert": true,
        "aktiv": p.aktiv(),
        "admin": p.er_admin(),
        "navn": p.navn,
        "roller": p.adgang().r,
        "dorer": dorer,
    })))
}

async fn dor_info(State(app): State<Delt>, headers: HeaderMap, Path(id): Path<String>) -> Svar<Json<Value>> {
    let d = db::dor(&app.db.lock().unwrap(), &id)?.ok_or(feil(StatusCode::NOT_FOUND, "Ukjent dør."))?;
    let tilgang = enhetsperson(&app, &headers)?.is_some_and(|p| p.har_tilgang(&d));
    Ok(Json(json!({ "id": d.id, "navn": d.navn, "aktiv": d.aktiv, "tilgang": tilgang })))
}

async fn apne(State(app): State<Delt>, headers: HeaderMap, Path(id): Path<String>) -> Svar<Json<Value>> {
    let p = innlogget(&app, &headers)?;
    let d = db::dor(&app.db.lock().unwrap(), &id)?.ok_or(feil(StatusCode::NOT_FOUND, "Ukjent dør."))?;
    if !p.har_tilgang(&d) {
        db::logg(&app.db.lock().unwrap(), "avvist", Some(&d.id), Some(p.id), "ingen tilgang");
        return Err(feil(StatusCode::FORBIDDEN, "Du har ikke adgang til denne døren."));
    }
    match shelly::puls(&d).await {
        Ok(()) => {
            db::logg(&app.db.lock().unwrap(), "apnet", Some(&d.id), Some(p.id), "");
            Ok(Json(json!({ "ok": true, "navn": d.navn })))
        }
        Err(e) => {
            db::logg(&app.db.lock().unwrap(), "feil", Some(&d.id), Some(p.id), &e.to_string());
            Err(feil(StatusCode::BAD_GATEWAY, "Fikk ikke kontakt med døren. Prøv igjen, eller ring."))
        }
    }
}

#[derive(Deserialize)]
struct Registrering {
    token: String,
}

async fn registrer(State(app): State<Delt>, headers: HeaderMap, Json(r): Json<Registrering>) -> Svar<Response> {
    let ua = headers.get(header::USER_AGENT).and_then(|v| v.to_str().ok()).unwrap_or("");
    let beskrivelse: String = ua.chars().take(120).collect();
    let db = app.db.lock().unwrap();
    let Some((enhet, person_id)) = db::bruk_registrering(&db, &r.token, &beskrivelse)? else {
        return Err(feil(StatusCode::BAD_REQUEST, "Lenken er brukt, utløpt eller ugyldig. Be om en ny."));
    };
    db::logg(&db, "enhet_registrert", None, Some(person_id), &beskrivelse);
    let secure = if app.cookie_secure { "; Secure" } else { "" };
    let cookie = format!("{COOKIE}={enhet}; Path=/; HttpOnly; SameSite=Strict; Max-Age=31536000{secure}");
    Ok(([(header::SET_COOKIE, cookie)], Json(json!({ "ok": true }))).into_response())
}

#[derive(Deserialize)]
struct Etter {
    #[serde(default)]
    etter: i64,
}

/// For sikkerhetssjef: `Authorization: Bearer <HENDELSER_TOKEN>`.
async fn hendelser_tilsyn(State(app): State<Delt>, headers: HeaderMap, Query(q): Query<Etter>) -> Svar<Json<Value>> {
    let gitt = headers.get(header::AUTHORIZATION).and_then(|v| v.to_str().ok()).unwrap_or("");
    if app.hendelser_token.is_empty() || gitt != format!("Bearer {}", app.hendelser_token) {
        return Err(feil(StatusCode::UNAUTHORIZED, "feil token"));
    }
    Ok(Json(json!({ "hendelser": db::hendelser(&app.db.lock().unwrap(), q.etter, 1000)? })))
}

// ---------- Admin ----------

async fn oversikt(State(app): State<Delt>, headers: HeaderMap) -> Svar<Json<Value>> {
    admin(&app, &headers)?;
    let synk = app.synk.lock().unwrap().clone();
    let db = app.db.lock().unwrap();
    let dorer = db::dorer(&db)?;
    let mut grupper: Vec<&str> = dorer.iter().map(|d| d.dorgruppe.as_str()).collect();
    grupper.sort();
    grupper.dedup();
    Ok(Json(json!({
        "personer": db::personer(&db)?.iter().map(|p| json!({
            "person": p, "aktiv": p.aktiv(), "adgang": p.adgang(),
        })).collect::<Vec<_>>(),
        "enheter": db::enheter(&db)?,
        "bestillinger": db::bestillinger(&db, false)?,
        "dorer": dorer,
        "dorgrupper": grupper,
        "roller": db::ROLLER,
        "synk": synk,
        "base_url": app.base_url,
    })))
}

async fn synk_na(State(app): State<Delt>, headers: HeaderMap) -> Svar<Json<Value>> {
    admin(&app, &headers)?;
    match synk(&app, true).await {
        Ok((antall, borte)) => Ok(Json(json!({ "antall": antall, "borte": borte }))),
        Err(e) => Err(Feil(StatusCode::BAD_GATEWAY, format!("Fikk ikke hentet personer: {e}. Bruker lagret kopi."))),
    }
}

async fn bestill_adgang(
    State(app): State<Delt>,
    headers: HeaderMap,
    Path(id): Path<i64>,
    Json(a): Json<Adgang>,
) -> Svar<Json<Value>> {
    let meg = admin(&app, &headers)?;
    if let Some(r) = a.r.iter().find(|r| !db::ROLLER.contains(&r.as_str())) {
        return Err(Feil(StatusCode::BAD_REQUEST, format!("Ukjent rolle: {r}")));
    }
    if let Some(d) = a.d.iter().find(|d| !er_slug(d)) {
        return Err(Feil(StatusCode::BAD_REQUEST, format!("Ugyldig dørgruppe: {d}")));
    }
    let p = db::person(&app.db.lock().unwrap(), id)?.ok_or(feil(StatusCode::NOT_FOUND, "Ukjent person."))?;
    if !p.i_fiken {
        return Err(feil(StatusCode::CONFLICT, "Personen er ikke lenger i Fiken."));
    }
    if p.adresse2 == Adresse2::Fremmed {
        return Err(feil(
            StatusCode::CONFLICT,
            "«Adresse 2» har ekte adressetekst i Fiken. Flytt den til «Adresse 1» i Fiken først.",
        ));
    }
    let tekst = db::skriv_adresse2(&a);
    if tekst.chars().count() > 250 {
        return Err(feil(StatusCode::BAD_REQUEST, "For mange roller og dørgrupper (over 250 tegn)."));
    }
    let personer = json!([{ "contactId": p.contact_id, "contactPersonId": p.contact_person_id, "adresse2": tekst }]);
    let merknad = format!("Adgang for {}: roller {:?}, dørgrupper {:?}", p.navn, a.r, a.d);
    let merknad: String = merknad.chars().take(200).collect();
    let ordre = app
        .rs
        .bestill_adresse2(&personer, &merknad)
        .await
        .map_err(|e| Feil(StatusCode::BAD_GATEWAY, format!("Bestillingen ble ikke tatt imot: {e}")))?;
    let db = app.db.lock().unwrap();
    db::lagre_bestilling(&db, &ordre.ordre_id, &ordre.status, &json!([{ "person_id": p.id, "navn": p.navn, "adgang": a }]))?;
    db::logg(&db, "adgang_bestilt", None, Some(p.id), &format!("{} av {}", ordre.ordre_id, meg.navn));
    Ok(Json(json!({ "ordre_id": ordre.ordre_id, "status": ordre.status })))
}

async fn registreringslenke(State(app): State<Delt>, headers: HeaderMap, Path(id): Path<i64>) -> Svar<Json<Value>> {
    let meg = admin(&app, &headers)?;
    let (p, lenke) = {
        let db = app.db.lock().unwrap();
        let p = db::person(&db, id)?.ok_or(feil(StatusCode::NOT_FOUND, "Ukjent person."))?;
        if !p.aktiv() {
            return Err(feil(StatusCode::CONFLICT, "Personen har ikke adgang ennå (mangler rolle, mobil eller er inaktiv)."));
        }
        let token = db::lag_registrering(&db, p.id, 24)?;
        db::logg(&db, "registrering_sendt", None, Some(p.id), &format!("av {}", meg.navn));
        (p, format!("{}/r/{token}", app.base_url))
    };
    let tekst = format!("KODE15 nøkkel: trykk for å registrere denne mobilen (gyldig i 24 timer): {lenke}");
    let sms_sendt = match app.sms.send(p.mobil.as_deref().unwrap_or(""), &tekst).await {
        Ok(sendt) => sendt,
        Err(e) => {
            tracing::warn!("SMS til person {}: {e:#}", p.id);
            false
        }
    };
    Ok(Json(json!({ "lenke": lenke, "sms_sendt": sms_sendt })))
}

async fn trekk_tilbake(State(app): State<Delt>, headers: HeaderMap, Path(id): Path<i64>) -> Svar<Json<Value>> {
    let meg = admin(&app, &headers)?;
    let db = app.db.lock().unwrap();
    if !db::trekk_tilbake_enhet(&db, id)? {
        return Err(feil(StatusCode::NOT_FOUND, "Ukjent enhet."));
    }
    db::logg(&db, "enhet_tilbaketrukket", None, None, &format!("enhet {id} av {}", meg.navn));
    Ok(Json(json!({ "ok": true })))
}

async fn lagre_dor(
    State(app): State<Delt>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(mut d): Json<Dor>,
) -> Svar<Json<Value>> {
    let meg = admin(&app, &headers)?;
    d.id = id;
    if !er_slug(&d.id) || !er_slug(&d.dorgruppe) {
        return Err(feil(StatusCode::BAD_REQUEST, "Id og dørgruppe: små bokstaver, tall og bindestrek."));
    }
    if d.shelly_ip.parse::<std::net::Ipv4Addr>().is_err() {
        return Err(feil(StatusCode::BAD_REQUEST, "Ugyldig IP-adresse."));
    }
    if !(0.1..=10.0).contains(&d.puls_s) || !(0..=3).contains(&d.kanal) || d.navn.trim().is_empty() {
        return Err(feil(StatusCode::BAD_REQUEST, "Sjekk navn, kanal (0–3) og puls (0,1–10 s)."));
    }
    let db = app.db.lock().unwrap();
    db::lagre_dor(&db, &d)?;
    db::logg(&db, "dor_lagret", Some(&d.id), None, &format!("av {}", meg.navn));
    Ok(Json(json!({ "ok": true })))
}

async fn dor_status(State(app): State<Delt>, headers: HeaderMap, Path(id): Path<String>) -> Svar<Json<Value>> {
    admin(&app, &headers)?;
    let d = db::dor(&app.db.lock().unwrap(), &id)?.ok_or(feil(StatusCode::NOT_FOUND, "Ukjent dør."))?;
    let s = shelly::status(&d).await.map_err(|e| Feil(StatusCode::BAD_GATEWAY, format!("Shelly svarer ikke: {e}")))?;
    Ok(Json(json!({
        "wifi": s.get("wifi"),
        "sys": { "uptime": s.pointer("/sys/uptime"), "fw": s.pointer("/sys/available_updates") },
        "kanal": s.get(format!("switch:{}", d.kanal)),
    })))
}

async fn qr(State(app): State<Delt>, headers: HeaderMap, Path(id): Path<String>) -> Svar<Response> {
    admin(&app, &headers)?;
    let d = db::dor(&app.db.lock().unwrap(), &id)?.ok_or(feil(StatusCode::NOT_FOUND, "Ukjent dør."))?;
    let kode = qrcode::QrCode::with_error_correction_level(
        format!("{}/d/{}", app.base_url, d.id),
        qrcode::EcLevel::M,
    )
    .context("QR")?;
    let svg = kode.render::<qrcode::render::svg::Color>().min_dimensions(400, 400).quiet_zone(true).build();
    Ok(([(header::CONTENT_TYPE, "image/svg+xml")], svg).into_response())
}

async fn admin_hendelser(State(app): State<Delt>, headers: HeaderMap, Query(q): Query<Etter>) -> Svar<Json<Value>> {
    admin(&app, &headers)?;
    Ok(Json(json!({ "hendelser": db::hendelser(&app.db.lock().unwrap(), q.etter, 200)? })))
}

// ---------- Oppstart ----------

fn app_fra_env() -> anyhow::Result<App> {
    let db = db::apne(&env("DB_STI", "/data/nokkel.db"))?;
    if let Ok(ip) = std::env::var("SHELLY_TESTRIGG_PORT_IP") {
        if !ip.is_empty() && db::dor(&db, "testrigg-port")?.is_none() {
            db::lagre_dor(&db, &Dor {
                id: "testrigg-port".into(),
                navn: "Testrigg port".into(),
                shelly_ip: ip,
                kanal: 0,
                puls_s: 1.0,
                dorgruppe: "port".into(),
                aktiv: true,
            })?;
        }
    }
    Ok(App {
        db: Mutex::new(db),
        base_url: env("BASE_URL", "https://nokkel.kode15.app").trim_end_matches('/').into(),
        cookie_secure: env("COOKIE_SECURE", "true") != "false",
        hendelser_token: hemmelighet("HENDELSER_TOKEN")?,
        rs: regnskapssjef::Regnskapssjef {
            url: env("REGNSKAPSSJEF_API_URL", "http://regnskapssjef.rutr.kode15.app").trim_end_matches('/').into(),
            token: hemmelighet("REGNSKAPSSJEF_API_TOKEN")?,
        },
        sms: sms::Sms {
            token: hemmelighet("GATEWAYAPI_TOKEN")?,
            avsender: env("SMS_SENDER", "KODE15"),
            aktiv: env("SMS_AKTIV", "false") == "true",
        },
        synk: Mutex::new(json!({ "ok": null })),
    })
}

/// `nokkel registreringslenke <contactId> [contactPersonId]` — første admin, før noen kan logge inn.
async fn cli_registreringslenke(app: &App, args: &[String]) -> anyhow::Result<()> {
    let contact_id: i64 = args.first().context("mangler contactId")?.parse()?;
    let contact_person_id: Option<i64> = args.get(1).map(|s| s.parse()).transpose()?;
    if let Err(e) = synk(app, true).await {
        eprintln!("Advarsel: synk feilet ({e:#}); bruker lagret kopi.");
    }
    let db = app.db.lock().unwrap();
    let p = db::person_fiken(&db, contact_id, contact_person_id)?.context("personen finnes ikke i Fiken-lista")?;
    if !p.aktiv() {
        anyhow::bail!("{} har ikke adgang ennå: adresse2={:?}, mobil={:?}, inaktiv={}", p.navn, p.adresse2, p.mobil, p.inaktiv);
    }
    let token = db::lag_registrering(&db, p.id, 24)?;
    db::logg(&db, "registrering_sendt", None, Some(p.id), "fra kommandolinjen");
    println!("{} ({}): {}/r/{token}", p.navn, p.adgang().r.join(", "), app.base_url);
    Ok(())
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .init();

    let app = Arc::new(app_fra_env()?);
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("registreringslenke") => return cli_registreringslenke(&app, &args[1..]).await,
        Some("synk") => {
            let (antall, borte) = synk(&app, true).await?;
            println!("{antall} personer i Fiken, {borte} borte");
            return Ok(());
        }
        Some(annet) => anyhow::bail!("ukjent kommando: {annet}"),
        None => {}
    }

    tokio::spawn(bakgrunn(app.clone()));

    let ui_dir = env("UI_DIR", "/srv/ui");
    let statisk = tower::ServiceBuilder::new()
        .layer(SetResponseHeaderLayer::if_not_present(
            header::CACHE_CONTROL,
            header::HeaderValue::from_static("no-cache"),
        ))
        .service(ServeDir::new(&ui_dir).fallback(ServeFile::new(format!("{ui_dir}/index.html"))));
    let ruter = Router::new()
        .route("/healthz", get(|| async { "ok" }))
        .route("/api/meg", get(meg))
        .route("/api/registrer", post(registrer))
        .route("/api/dorer/:id", get(dor_info))
        .route("/api/dorer/:id/apne", post(apne))
        .route("/api/hendelser", get(hendelser_tilsyn))
        .route("/api/admin/oversikt", get(oversikt))
        .route("/api/admin/synk", post(synk_na))
        .route("/api/admin/personer/:id/adgang", post(bestill_adgang))
        .route("/api/admin/personer/:id/registrering", post(registreringslenke))
        .route("/api/admin/enheter/:id/tilbaketrekk", post(trekk_tilbake))
        .route("/api/admin/dorer/:id", put(lagre_dor))
        .route("/api/admin/dorer/:id/status", get(dor_status))
        .route("/api/admin/dorer/:id/qr.svg", get(qr))
        .route("/api/admin/hendelser", get(admin_hendelser))
        .fallback_service(statisk)
        .layer(middleware::from_fn(krev_egen_header))
        .with_state(app);

    let port = env("PORT", "8110");
    let lytter = tokio::net::TcpListener::bind(format!("0.0.0.0:{port}")).await?;
    tracing::info!("nokkel lytter på {port}");
    axum::serve(lytter, ruter).await?;
    Ok(())
}
