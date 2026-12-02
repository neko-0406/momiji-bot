use dotenvy::dotenv;

use crate::discord_api::client::DiscordClient;

mod discord_api;

#[tokio::main]
async fn main() {
    if let Err(err) = dotenv() {
        eprintln!(".envの読み込みに失敗しました：{}", err);
    }

    let token = dotenvy::var("DISCORD_BOT_TOKEN").expect("tokenの読み込みに失敗しました");
    let client = DiscordClient::create(&token);

    if let Err(err) = client.run().await {
        eprintln!("error: {:#?}", err)
    }
}
