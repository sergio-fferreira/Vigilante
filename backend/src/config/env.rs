use serde::Deserialize;

#[derive(Deserialize)]
pub struct Env {
    pub database_url: String,
    pub vigilante_config_folder: String,
}
