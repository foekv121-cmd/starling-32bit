//! Draws your own player as an OBJ model.
use std::sync::Mutex;

pub const MANIFEST_TOML: &str = include_str!("../sunrise-mod.toml");
const MODEL: &str = "avatar:player";

#[derive(Default)]
struct Avatar {
    model: Mutex<Option<mod_api::ModelRef>>,
}

pub fn mod_hooks() -> Box<dyn mod_api::Hooks> {
    Box::new(Avatar::default())
}

#[mod_api::sunrise_mod]
impl mod_api::Hooks for Avatar {
    fn standalone_models(
        &self,
        _: &mod_api::RegistrationContext,
        event: &mut mod_api::StandaloneModelsEvent<'_>,
    ) {
        event.register_model(MODEL);
    }

    fn model_baking_completed(
        &self,
        host: &mut dyn mod_api::ClientHost,
        _: &mut mod_api::ModelBakingCompletedEvent,
    ) {
        let Ok(id) = mod_api::Identifier::parse(MODEL) else {
            return;
        };
        if let Ok(mut model) = self.model.lock() {
            *model = host.render_assets().model(&id).ok();
        }
    }

    fn render_player_pre(
        &self,
        _: &dyn mod_api::ClientHost,
        event: &mut mod_api::RenderPlayerPreEvent<'_>,
    ) -> mod_api::Flow {
        let model = self.model.lock().ok().and_then(|model| *model);
        match model {
            // Hide the normal player only once ours has drawn.
            Some(model) if event.who.local && event.draw.model(model, 0xFFFFFF).is_ok() => {
                mod_api::Flow::Cancel
            }
            _ => mod_api::Flow::Continue,
        }
    }
}
