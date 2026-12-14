use std::path::Path;

use open_home_plugin::{Home, Settings, StartError};
use open_lamps::{Lamps, MODEL, view};

#[tokio::main]
async fn main() -> Result<(), StartError> {
    open_home_plugin::start_log();
    let settings = Settings::from_env()?;
    let home = Home::connect(&settings, MODEL.version).await?;
    let documents = home.documents(MODEL).await?;
    let lamps = Lamps::start(home.clone(), documents).await?;
    let view = view(lamps.clone(), Path::new("web"));
    home.serve(&settings, lamps, view).await
}
