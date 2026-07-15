use discord_rich_presence::{DiscordIpcClient, DiscordIpc, activity};
use std::sync::Mutex;

pub struct RpcManager {
    client: Option<Mutex<DiscordIpcClient>>,
    app_id: String,
}

impl RpcManager {
    pub fn new(app_id: &str) -> Self {
        Self {
            client: None,
            app_id: app_id.to_string(),
        }
    }

    pub fn connect(&mut self) -> Result<(), String> {
        if self.app_id.is_empty() {
            return Err("No Discord App ID configured".to_string());
        }
        let mut client = DiscordIpcClient::new(&self.app_id)
            .map_err(|e| format!("Failed to create Discord client: {}", e))?;
        client.connect()
            .map_err(|e| format!("Failed to connect to Discord: {}", e))?;
        self.client = Some(Mutex::new(client));
        Ok(())
    }

    pub fn update_activity(&self, state: &str, details: &str, end_timestamp: Option<i64>) -> Result<(), String> {
        if let Some(client) = &self.client {
            let mut c = client.lock().map_err(|e| format!("Lock error: {}", e))?;
            let mut activity = activity::Activity::new()
                .state(state)
                .details(details);
            if let Some(end_ts) = end_timestamp {
                activity = activity.timestamps(
                    activity::Timestamps::new().end(end_ts),
                );
            }
            c.set_activity(activity)
                .map_err(|e| format!("Failed to set activity: {}", e))?;
        }
        Ok(())
    }

    pub fn clear_activity(&self) -> Result<(), String> {
        if let Some(client) = &self.client {
            let mut c = client.lock().map_err(|e| format!("Lock error: {}", e))?;
            c.clear_activity()
                .map_err(|e| format!("Failed to clear activity: {}", e))?;
        }
        Ok(())
    }

    pub fn disconnect(&mut self) {
        if let Some(client) = self.client.take() {
            if let Ok(mut c) = client.lock() {
                let _ = c.close();
            }
        }
    }

    pub fn is_connected(&self) -> bool {
        self.client.is_some()
    }
}