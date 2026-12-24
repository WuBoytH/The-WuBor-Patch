use super::*;

mod acmd;

pub fn install() {
    let agent = &mut Agent::new("zelda_phantom");
    acmd::install(agent);
    agent.install();
}