use anyhow::{bail, Result};
use std::time::Duration;

use crate::db::Dor;

fn klient() -> reqwest::Client {
    reqwest::Client::builder().timeout(Duration::from_secs(4)).build().expect("http-klient")
}

/// Puls på releet. Shellyen har også egen auto-av; `toggle_after` er dobbel sikring.
pub async fn puls(dor: &Dor) -> Result<()> {
    let url = format!(
        "http://{}/rpc/Switch.Set?id={}&on=true&toggle_after={}",
        dor.shelly_ip, dor.kanal, dor.puls_s
    );
    let svar = klient().get(&url).send().await?;
    if !svar.status().is_success() {
        bail!("Shelly svarte HTTP {}", svar.status());
    }
    Ok(())
}

pub async fn status(dor: &Dor) -> Result<serde_json::Value> {
    let url = format!("http://{}/rpc/Shelly.GetStatus", dor.shelly_ip);
    let svar = klient().get(&url).send().await?;
    if !svar.status().is_success() {
        bail!("Shelly svarte HTTP {}", svar.status());
    }
    Ok(svar.json().await?)
}
