use anyhow::{bail, Result};
use serde::Deserialize;
use serde_json::{json, Value};
use std::time::Duration;

use crate::db::FikenPerson;

/// Person-API-et hos regnskapssjef (`regnskapssjef/docs/person-api.md`).
pub struct Regnskapssjef {
    pub url: String,
    pub token: String,
}

#[derive(Deserialize)]
struct Liste {
    personer: Vec<FikenPerson>,
}

#[derive(Deserialize)]
pub struct Ordre {
    pub ordre_id: String,
    pub status: String,
    #[serde(default)]
    pub melding: Option<String>,
}

impl Regnskapssjef {
    fn klient(&self) -> reqwest::Client {
        reqwest::Client::builder().timeout(Duration::from_secs(30)).build().expect("http-klient")
    }

    async fn svar(svar: reqwest::Response) -> Result<Value> {
        let status = svar.status();
        let kropp: Value = svar.json().await.unwrap_or(Value::Null);
        if !status.is_success() {
            let feil = kropp.get("feil").and_then(Value::as_str).unwrap_or("ukjent feil");
            bail!("regnskapssjef svarte {}: {feil}", status.as_u16());
        }
        Ok(kropp)
    }

    pub async fn personer(&self, fersk: bool) -> Result<Vec<FikenPerson>> {
        if self.token.is_empty() {
            bail!("REGNSKAPSSJEF_API_TOKEN mangler");
        }
        let url = format!("{}/api/personer{}", self.url, if fersk { "?fersk=1" } else { "" });
        let svar = self.klient().get(url).bearer_auth(&self.token).send().await?;
        Ok(serde_json::from_value::<Liste>(Self::svar(svar).await?)?.personer)
    }

    /// `personer` er `[{contactId, contactPersonId, adresse2}]`, høyst 20.
    pub async fn bestill_adresse2(&self, personer: &Value, merknad: &str) -> Result<Ordre> {
        let svar = self
            .klient()
            .post(format!("{}/api/adresse2", self.url))
            .bearer_auth(&self.token)
            .json(&json!({ "personer": personer, "merknad": merknad }))
            .send()
            .await?;
        Ok(serde_json::from_value(Self::svar(svar).await?)?)
    }

    pub async fn ordre(&self, ordre_id: &str) -> Result<Ordre> {
        let svar = self
            .klient()
            .get(format!("{}/api/ordre/{ordre_id}", self.url))
            .bearer_auth(&self.token)
            .send()
            .await?;
        Ok(serde_json::from_value(Self::svar(svar).await?)?)
    }
}
