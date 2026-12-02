use reqwest::header::{AUTHORIZATION, CONTENT_TYPE, USER_AGENT};

use crate::discord_api::{
    api_object::GatewayObject, client::DiscordClient, error::DiscordAPIError,
};

const BASE_URL: &str = "https://discord.com/api";
const API_VER: &str = "v10";

pub async fn get_gateway(client: &DiscordClient) -> Result<GatewayObject, DiscordAPIError> {
    let url = format!("{BASE_URL}/{API_VER}/gateway/bot");
    let auth_value = format!("Bot {}", &client.token);
    let package_version = env!("CARGO_PKG_VERSION");
    let agent_url = dotenvy::var("AGENT_URL").expect("AGENT_URLの取得に失敗しました");
    let user_agent = format!("DiscordBot ({agent_url}, {package_version})");

    let client = reqwest::Client::new();
    let response_result = client
        .get(&url)
        .header(AUTHORIZATION, auth_value)
        .header(USER_AGENT, user_agent)
        .header(CONTENT_TYPE, "application/json")
        .send()
        .await
        .map_err(|err| DiscordAPIError::GatewayRequestError(err))?;

    let response = response_result
        .json::<GatewayObject>()
        .await
        .map_err(|err| DiscordAPIError::JsonParseError(err))?;

    Ok(response)
}
