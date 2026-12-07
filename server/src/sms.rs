use anyhow::{bail, Result};
use serde_json::json;

pub struct Sms {
    pub token: String,
    pub avsender: String,
    pub aktiv: bool,
}

/// Norsk mobil til internasjonalt format uten «+»: «412 34 567» → 4741234567.
pub fn msisdn(mobil: &str) -> Option<u64> {
    let siffer: String = mobil.chars().filter(|c| c.is_ascii_digit()).collect();
    let full = match siffer.len() {
        8 => format!("47{siffer}"),
        10 if siffer.starts_with("47") => siffer,
        12 if siffer.starts_with("0047") => siffer[2..].to_string(),
        _ => return None,
    };
    full.parse().ok()
}

impl Sms {
    /// Sender via GatewayAPI. URL-er i teksten må være hvitelistet hos GatewayAPI.
    pub async fn send(&self, mobil: &str, tekst: &str) -> Result<bool> {
        if !self.aktiv || self.token.is_empty() {
            tracing::info!("SMS ikke aktiv — ville sendt til {mobil}");
            return Ok(false);
        }
        let Some(mottaker) = msisdn(mobil) else { bail!("ugyldig mobilnummer: {mobil}") };
        let svar = reqwest::Client::new()
            .post("https://gatewayapi.com/rest/mtsms")
            .header("Authorization", format!("Token {}", self.token))
            .json(&json!({ "sender": self.avsender, "message": tekst, "recipients": [{ "msisdn": mottaker }] }))
            .send()
            .await?;
        if !svar.status().is_success() {
            bail!("GatewayAPI svarte HTTP {}: {}", svar.status(), svar.text().await.unwrap_or_default());
        }
        Ok(true)
    }
}

#[cfg(test)]
mod tester {
    use super::msisdn;

    #[test]
    fn normaliserer_norske_nummer() {
        assert_eq!(msisdn("412 34 567"), Some(4741234567));
        assert_eq!(msisdn("+47 412 34 567"), Some(4741234567));
        assert_eq!(msisdn("0047 41234567"), Some(4741234567));
        assert_eq!(msisdn("1234"), None);
    }
}
