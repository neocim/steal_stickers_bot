use telers::{
    Bot,
    event::{EventReturn, telegram::HandlerResult},
    fsm::{Context, Storage},
    types::MessageText,
    utils::text::html_text_link,
};

use crate::presentation::commands::common::send_text_and_remove_keyboard;

pub async fn source_handler<S: Storage>(
    bot: Bot,
    message: MessageText,
    fsm: Context<S>,
) -> HandlerResult {
    fsm.finish().await.map_err(Into::into)?;

    send_text_and_remove_keyboard(
        &bot,
        message.chat.id(),
        format!(
            "Source code of the bot {here}.",
            here = html_text_link("here", "github.com/neocim/steal_stickers_bot")
        ),
    )
    .await?;

    Ok(EventReturn::Finish)
}
