use poise::serenity_prelude as serenity;
use sqlx::{Row, SqlitePool};
use sqlx::sqlite::{SqlitePoolOptions, SqliteConnectOptions};
use std::str::FromStr;
use dotenvy;

struct Data {
    db: SqlitePool,
    base_url: String,
}
type Error = Box<dyn std::error::Error + Send + Sync>;
type Context<'a> = poise::Context<'a, Data, Error>;

#[poise::command(slash_command)]
async fn gif(
    ctx: Context<'_>,
    #[description = "Search for an image"]
    #[autocomplete = "autocomplete_image"]
    name: String,
) -> Result<(), Error> {
    let image_url = format!("{}{}", ctx.data().base_url, name);

    ctx.send(
        poise::CreateReply::default()
            .content(format!("**Preview:** {}", image_url))
            .embed(serenity::CreateEmbed::new().image(&image_url).color(0x2f3136))
            .components(vec![serenity::CreateActionRow::Buttons(vec![
                serenity::CreateButton::new(format!("send_gif:{}", name))
                    .style(serenity::ButtonStyle::Success)
                    .label("Send to Channel"),
            ])])
            .ephemeral(true),
    )
        .await?;

    Ok(())
}

#[poise::command(slash_command)]
async fn browse(ctx: Context<'_>) -> Result<(), Error> {
    let channel_id = ctx.channel_id();

    let url = format!("{}/?channel={}", ctx.data().base_url, channel_id);

    ctx.send(
        poise::CreateReply::default()
            .content(format!(
                "🌐 **[Open Web Gallery]({})**\nBrowse images and click **Send to Channel** to post one here.",
                url
            ))
            .ephemeral(true),
    )
        .await?;

    Ok(())
}

async fn autocomplete_image<'a>(
    ctx: Context<'_>,
    partial: &'a str,
) -> Vec<String> {
    let db = &ctx.data().db;
    let rows = sqlx::query("SELECT file_path FROM images WHERE file_path LIKE ? LIMIT 10")
        .bind(format!("%{}%", partial))
        .fetch_all(db)
        .await
        .unwrap_or_default();

    rows.into_iter()
        .map(|r| r.get::<String, _>("file_path"))
        .collect()
}

async fn event_handler(
    ctx: &serenity::Context,
    event: &serenity::FullEvent,
    _framework: poise::FrameworkContext<'_, Data, Error>,
    data: &Data,
) -> Result<(), Error> {
    if let serenity::FullEvent::InteractionCreate { interaction } = event {
        if let Some(m) = interaction.as_message_component() {
            if m.data.custom_id.starts_with("send_gif:") {
                let image_path = m.data.custom_id.replacen("send_gif:", "", 1);
                let image_url = format!("{}{}", data.base_url, image_path);

                m.channel_id.say(&ctx.http, &image_url).await?;

                m.create_response(
                    &ctx.http,
                    serenity::CreateInteractionResponse::Acknowledge,
                )
                    .await?;
            }

            if m.data.custom_id.starts_with("web_gif:") {
                let image_path = m.data.custom_id.replacen("web_gif:", "", 1);
                let image_url = format!("{}{}", data.base_url, image_path);

                m.channel_id.say(&ctx.http, &image_url).await?;

                m.create_response(
                    &ctx.http,
                    serenity::CreateInteractionResponse::Acknowledge,
                )
                    .await?;
            }
        }
    }
    Ok(())
}

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    let db_path = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let base_url = std::env::var("BASE_URL")
        .expect("BASE_URL must be set")
        .trim_end_matches('/')
        .to_string();

    let opts = SqliteConnectOptions::from_str(&db_path)
        .unwrap()
        .busy_timeout(std::time::Duration::from_millis(5000));

    let db = SqlitePoolOptions::new()
        .max_connections(5)
        .after_connect(|conn, _meta| Box::pin(async move {
            sqlx::query("PRAGMA journal_mode = WAL;").execute(conn).await?;
            Ok(())
        }))
        .connect_with(opts)
        .await
        .expect("Failed to connect to the shared database");

    println!("✅ Bot is connected to the server's database in WAL mode!");

    let token = std::env::var("BOT_TOKEN").expect("BOT_TOKEN must be set");

    let options = poise::FrameworkOptions {
        commands: vec![gif(), browse()],
        event_handler: |ctx, event, framework, data| {
            Box::pin(event_handler(ctx, event, framework, data))
        },
        ..Default::default()
    };

    let framework = poise::Framework::builder()
        .options(options)
        .setup(move |ctx, _ready, framework| {
            Box::pin(async move {
                poise::builtins::register_globally(ctx, &framework.options().commands).await?;
                Ok(Data { db, base_url })
            })
        })
        .build();

    let mut client = serenity::ClientBuilder::new(token, serenity::GatewayIntents::non_privileged())
        .framework(framework)
        .await
        .expect("Failed to create client");

    client.start().await.expect("Failed to start client");
}