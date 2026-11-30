use serenity::{all::AutocompleteChoice, builder::CreateAutocompleteResponse};
use tracing::error;

use crate::{config::Config, database::{self, DatabaseKey}, features::tts::{make_ephemeral_reply, engine::get_models, PoiseContext}};

#[poise::command(slash_command)]
pub async fn set_model(
    ctx: PoiseContext<'_>,
    #[autocomplete = "autocomplete_model"] model: Option<String>,
) -> Result<(), anyhow::Error> {
    let (config, db) = {
        let data = ctx.serenity_context().data.read().await;
        (
            data.get::<Config>().expect("Config is initialized").clone(),
            data.get::<DatabaseKey>()
                .expect("Database is initialized")
                .clone(),
        )
    };

    // get model list
    if let Some(model) = &model {
        let models = get_models(
            config.piper_server.as_ref().expect("piper server is set"),
        )
        .await?;
        if !models.contains(model) {
            ctx.send(make_ephemeral_reply("That isn't a valid model"))
                .await?;
            return Ok(());
        }
    }

    database::set_model(&db, ctx.author().id.get(), model.clone()).await?;

    if let Some(model) = model {
        ctx.send(make_ephemeral_reply(&format!(
            ":thumbsup: Your model is now {model}."
        )))
        .await?;
    } else {
        ctx.send(make_ephemeral_reply(
            ":thumbsup: Your model is now the default.",
        ))
        .await?;
    }

    Ok(())
}

async fn autocomplete_model(
    ctx: PoiseContext<'_>,
    partial: &str,
) -> CreateAutocompleteResponse {
    let config = {
        let data = ctx.serenity_context().data.read().await;
        data.get::<Config>()
            .expect("Database is initialized")
            .clone()
    };

    let models = get_models(
        config.piper_server.as_ref().expect("piper server is set"),
    )
    .await;

    match models {
        Err(e) => {
            error!("error getting models {e}");
            Default::default()
        }
        Ok(m) => {
            let mut m: Vec<&String> = m
                .iter()
                .filter(|x| x.to_lowercase().starts_with(partial))
                .collect();
            m.sort();

            CreateAutocompleteResponse::new()
                .set_choices(
                    m.iter()
                        .map(|&x| AutocompleteChoice::new(x, x.clone()))
                        .collect::<Vec<AutocompleteChoice>>()
                )
        }
    }
}

