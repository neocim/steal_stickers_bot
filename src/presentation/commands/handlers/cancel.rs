use telers::{
    Bot,
    event::{EventReturn, telegram::HandlerResult},
    fsm::{Context, Storage},
    types::MessageText,
};

use crate::presentation::commands::common::send_text_and_remove_keyboard;

pub async fn cancel_handler<S: Storage>(
    bot: Bot,
    message: MessageText,
    fsm: Context<S>,
) -> HandlerResult {
    fsm.finish().await.map_err(Into::into)?;

    send_text_and_remove_keyboard(&bot, message.chat.id(), "Last command was cancelled.").await?;

    Ok(EventReturn::Finish)
}
