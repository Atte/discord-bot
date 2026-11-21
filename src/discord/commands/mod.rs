use std::time::Duration;

use crate::Result;
use color_eyre::eyre::eyre;
use poise::{Command, command};

mod gib;
mod help;
mod ranks;
mod roll;

use super::{Context, PoiseData};

/// pong
#[command(prefix_command, track_deletion)]
async fn ping(ctx: Context<'_>) -> Result<()> {
    ctx.reply("Pong!").await?;
    Ok(())
}

/// Toggle showing "thinking" when generating LLM responses to you (if supported by the current model)
#[cfg(feature = "openai")]
#[command(prefix_command, track_deletion)]
async fn think(ctx: Context<'_>) -> Result<()> {
    use crate::discord::{DbKey, get_data};
    use bson::{Document, doc};

    let collection = get_data::<DbKey>(ctx.serenity_context())
        .await?
        .collection::<Document>("openai-thinkers");

    let is_thinker = collection
        .find_one(doc! {
            "user.id": ctx.author().id.to_string(),
            "think": true
        })
        .await?
        .is_some();

    if is_thinker {
        collection
            .update_one(
                doc! {
                    "user.id": ctx.author().id.to_string(),
                },
                doc! {
                    "$set": {
                        "think": false
                    }
                },
            )
            .await?;
        ctx.reply("No thoughts. Head empty.").await?;
    } else {
        collection
            .update_one(
                doc! {
                    "user.id": ctx.author().id.to_string(),
                },
                doc! {
                    "$set": {
                        "think": true
                    }
                },
            )
            .upsert(true)
            .await?;
        ctx.reply("<:hmmm:1125492264492335134>").await?;
    }

    Ok(())
}

pub(super) fn get_all() -> crate::Result<Vec<Command<PoiseData, crate::Error>>> {
    let mut commands = vec![
        gib::gib(),
        ranks::join(),
        ranks::leave(),
        ranks::rank(),
        ranks::ranks(),
        roll::roll(),
        ping(),
        #[cfg(feature = "openai")]
        think(),
        help::help(),
    ];
    for command in &mut commands {
        let mut cooldowns = command
            .cooldown_config
            .write()
            .map_err(|_| eyre!("poisoned lock"))?;
        if cooldowns.user.is_none() {
            cooldowns.user = Some(Duration::from_secs(1));
        }
    }
    Ok(commands)
}
