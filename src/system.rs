mod init_settings;
// mod get_val;
// mod sound;
pub mod func_links;
mod fighterutil;
mod menu;
mod hud;
mod music;
mod fighterspecializer;
mod engine;
// mod effects;
pub mod controller;
mod energy;
mod modules;
mod css;

mod command;

pub fn install() {
    init_settings::install();
    // get_val::install();
    // sound::install();
    fighterutil::install();
    menu::install();
    hud::install();
    music::install();
    fighterspecializer::install();
    engine::install();
    // effects::install();
    controller::install();
    energy::install();
    modules::install();
    css::install();

    command::install();
}
