use std::borrow::Cow;
use std::fmt::Write as _;

use super::super::Context;
use indexmap::IndexMap;
use poise::{CreateReply, PartialContext, command};
use serenity::{builder::CreateEmbed, utils::MessageBuilder};

async fn get_prefix(ctx: Context<'_>) -> crate::Result<String> {
    let prefix_options = &ctx.framework().options().prefix_options;
    Ok(
        match (&prefix_options.prefix, &prefix_options.dynamic_prefix) {
            (Some(prefix), _) => prefix.clone().into(),
            (None, Some(fun)) => fun(PartialContext::from(ctx))
                .await?
                .unwrap_or_default()
                .into(),
            _ => String::new(),
        },
    )
}

async fn help_single(ctx: Context<'_>, command: &str) -> crate::Result<()> {
    let Some(cmd) = &ctx
        .framework()
        .options()
        .commands
        .iter()
        .find(|cmd| cmd.name == command)
    else {
        ctx.reply("No such command").await?;
        return Ok(());
    };

    let mut parameters = Vec::new();
    let mut param_length = 0usize;
    for param in &cmd.parameters {
        param_length = param_length.max(param.name.len());

        let mut desc: String = param.description.clone().unwrap_or_default().into();
        if !param.required {
            desc.push_str(" (optional)");
        }

        parameters.push((param.name.clone(), desc));
    }

    let mut text = String::new();
    for (name, desc) in parameters {
        writeln!(text, "{name:<param_length$}   {desc}").unwrap();
    }

    let prefix = get_prefix(ctx).await?;
    ctx.send(
        CreateReply::new().embed(
            CreateEmbed::new()
                .title(format!("{prefix}{}", cmd.name))
                .description(cmd.description.clone().unwrap_or_default())
                .field(
                    "Arguments",
                    MessageBuilder::new()
                        .push_codeblock_safe(text, None)
                        .build(),
                    false,
                ),
        ),
    )
    .await?;

    Ok(())
}

async fn help_list<'ctx>(ctx: Context<'ctx>) -> crate::Result<()> {
    let mut cats: IndexMap<Cow<'ctx, str>, Vec<(Cow<'ctx, str>, Cow<'ctx, str>)>> = IndexMap::new();

    let mut command_length = 0usize;
    for cmd in &ctx.framework().options().commands {
        if cmd.hide_in_help {
            continue;
        }
        command_length = command_length.max(cmd.name.len());

        let cat = cmd.category.clone().unwrap_or_else(|| "Misc.".into());
        cats.entry(cat).or_default().push((
            cmd.name.clone(),
            cmd.description.clone().unwrap_or_default(),
        ));
    }

    let prefix = get_prefix(ctx).await?;
    ctx.send(
        CreateReply::new().embed(CreateEmbed::new().fields(cats.into_iter().map(
            |(cat, commands)| {
                let mut text = String::new();
                for (name, desc) in commands {
                    writeln!(text, "{prefix}{name:<command_length$}   {desc}").unwrap();
                }
                (
                    cat,
                    MessageBuilder::new()
                        .push_codeblock_safe(text, None)
                        .build(),
                    false,
                )
            },
        ))),
    )
    .await?;
    Ok(())
}

/// List commands, or show help for a specific command
#[command(prefix_command, invoke_on_edit, track_deletion)]
pub async fn help(
    ctx: Context<'_>,
    #[description = "Specific command to show help about"] command: Option<String>,
) -> crate::Result<()> {
    match command {
        Some(cmd) => help_single(ctx, cmd.as_str()).await,
        None => help_list(ctx).await,
    }
}
