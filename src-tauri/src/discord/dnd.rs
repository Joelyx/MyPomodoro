use reqwest::blocking::Client;

pub struct DndManager {
    client: Client,
    token: String,
    saved_status: Option<String>,
}

impl DndManager {
    pub fn new(token: &str) -> Self {
        Self {
            client: Client::new(),
            token: token.to_string(),
            saved_status: None,
        }
    }

    pub fn save_current_status(&mut self) -> Result<(), String> {
        if self.token.is_empty() {
            return Err("No Discord token configured".to_string());
        }
        let resp = self.client
            .get("https://discord.com/api/v9/users/@me/settings")
            .header("Authorization", &self.token)
            .send()
            .map_err(|e| format!("Request error: {}", e))?;

        if !resp.status().is_success() {
            return Err(format!("Discord API error: {}", resp.status()));
        }

        let body: serde_json::Value = resp.json()
            .map_err(|e| format!("Parse error: {}", e))?;
        self.saved_status = body.get("status")
            .and_then(|s| s.as_str())
            .map(|s| s.to_string());
        Ok(())
    }

    pub fn set_dnd(&self) -> Result<(), String> {
        if self.token.is_empty() {
            return Err("No Discord token configured".to_string());
        }
        let resp = self.client
            .patch("https://discord.com/api/v9/users/@me/settings")
            .header("Authorization", &self.token)
            .header("Content-Type", "application/json")
            .body(r#"{"status":"dnd"}"#)
            .send()
            .map_err(|e| format!("Request error: {}", e))?;

        if !resp.status().is_success() {
            return Err(format!("Discord API error: {}", resp.status()));
        }
        Ok(())
    }

    pub fn restore_status(&self) -> Result<(), String> {
        if self.token.is_empty() {
            return Err("No Discord token configured".to_string());
        }
        let status = self.saved_status.as_deref().unwrap_or("online");
        let body = format!(r#"{{"status":"{}"}}"#, status);
        let resp = self.client
            .patch("https://discord.com/api/v9/users/@me/settings")
            .header("Authorization", &self.token)
            .header("Content-Type", "application/json")
            .body(body)
            .send()
            .map_err(|e| format!("Request error: {}", e))?;

        if !resp.status().is_success() {
            return Err(format!("Discord API error: {}", resp.status()));
        }
        Ok(())
    }
}