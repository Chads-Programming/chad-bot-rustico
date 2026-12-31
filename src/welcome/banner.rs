use std::path::Path;

use chrono::Utc;
use gen_image::Theme;
use serenity::all::{Context, GuildId, Member};
use tracing::error as log_error;

use crate::{consts, utils};

const BOLD_FONT: &[u8] = include_bytes!("../../assets/fonts/JetBrainsMono-Bold.ttf");
const EXTRA_BOLD_FONT: &[u8] = include_bytes!("../../assets/fonts/JetBrainsMono-ExtraBold.ttf");

pub async fn send_welcome_banner(guild_id: &GuildId, ctx: &Context, member: &Member) {
    let response = reqwest::get(member.face()).await.unwrap();
    let avatar = response.bytes().await.unwrap();

    let position_number = guild_id
        .to_guild_cached(&ctx)
        .map(|g| g.member_count as usize)
        .unwrap_or(1);

    let output_path = format!("/tmp/{}_welcome.png", member.user.name);

    let dt = Utc::now();
    let timestamp: String = dt.timestamp().to_string();

    let digits: Vec<_> = timestamp
        .chars()
        .map(|d| d.to_digit(10).unwrap_or(5))
        .collect();

    let random_number = *digits.last().unwrap_or(&5);

    let (theme, banner) = if random_number > 3 {
        (Theme::NORMAL, "./assets/welcome_banner.jpg")
    } else {
        (Theme::PRIDE, "./assets/pride_banner.png")
    };

    // Si el nombre visible no se puede dibujar (otro alfabeto, solo emojis) se usa el username.
    let name = gen_image::printable_name(EXTRA_BOLD_FONT, member.display_name())
        .unwrap_or_else(|| member.user.name.clone());

    if let Err(err) = gen_image::generate(
        &avatar,
        banner,
        &theme,
        &name,
        position_number,
        &output_path,
        BOLD_FONT,
        EXTRA_BOLD_FONT,
    ) {
        log_error!("{err:?}");
    }

    let send_result = utils::send_file_message_to_channel(
        &ctx.http,
        consts::WELCOME_CHANNEL_ID,
        &format!("Bienvenido a este humilde servidor: <@{}>", member.user.id),
        Path::new(&output_path),
    )
    .await;

    if let Err(err) = send_result {
        log_error!("{err:?}");
    }
}
