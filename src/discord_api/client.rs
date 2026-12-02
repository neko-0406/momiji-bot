use crate::discord_api::{error::DiscordAPIError, http::get_gateway};

#[derive(Debug, Default)]
pub struct DiscordClient {
    pub token: String,
}

impl DiscordClient {
    pub fn create(token: &str) -> Self {
        Self {
            token: token.to_owned(),
        }
    }

    pub fn _set_token(&mut self, token: &str) {
        self.token = token.to_owned();
    }

    pub async fn run(&self) -> Result<(), DiscordAPIError> {
        let gateway_object = get_gateway(&self).await?;
        println!("Gateway Object: {:#?}", gateway_object);
        Ok(())
    }
}
