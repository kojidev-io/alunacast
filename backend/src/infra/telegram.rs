//! Sends alerts through a Telegram bot.

use std::time::Duration;

use anyhow::Result;

use crate::env_or;

#[derive(Clone)]
pub struct Telegram {
    pub base_url: String,
    pub bot_token: String,
    pub chat_id: String,
}

impl Telegram {
    /// `None` unless both the bot token and the chat are set.
    pub fn from_env() -> Option<Self> {
        let bot_token = env_or("TELEGRAM_BOT_TOKEN", "");
        let chat_id = env_or("TELEGRAM_CHAT_ID", "");
        (!bot_token.is_empty() && !chat_id.is_empty()).then(|| Self {
            base_url: "https://api.telegram.org".to_owned(),
            bot_token,
            chat_id,
        })
    }

    pub async fn send(&self, text: &str) -> Result<()> {
        let url = format!("{}/bot{}/sendMessage", self.base_url, self.bot_token);
        let sent = reqwest::Client::new()
            .post(url)
            .timeout(Duration::from_secs(10))
            .form(&[("chat_id", self.chat_id.as_str()), ("text", text)])
            .send()
            .await
            .and_then(|r| r.error_for_status());
        // The address holds the bot token, so it stays out of the error.
        sent.map_err(|e| e.without_url())?;
        Ok(())
    }
}
