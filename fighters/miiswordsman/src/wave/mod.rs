use super::*;

mod acmd;

pub fn install() {
    let agent = &mut Agent::new("miiswordsman_wave");
    acmd::install(agent);
    agent.install();
}