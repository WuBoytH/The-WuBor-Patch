use super::*;

mod acmd;

pub fn install() {
    let agent = &mut Agent::new("murabito_sprinkling_water");
    acmd::install(agent);
    agent.install();
}