pub mod api;
mod assets;
mod server;

pub fn run() -> Result<(), Box<dyn std::error::Error>> {
    let state = api::AppState::load()?;
    server::run(state)?;
    Ok(())
}
