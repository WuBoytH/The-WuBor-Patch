#[allow(unused_imports)]
use {
    smash::{
        lua2cpp::*,
        hash40,
        phx::*,
        app::{lua_bind::*, sv_animcmd::*, *},
        lib::{lua_const::*, L2CValue}
    },
    smashline::*,
    smash_script::*,
    custom_var::*,
    custom_cancel::*,
    wubor_utils::{app::*, cancels::*, wua_bind::*, vars, table_const::*}
};

mod acmd;
mod status;
mod frame;

mod c4;
mod cypher;
mod missile;
mod trenchmortarbullet;

pub fn install() {
    let agent = &mut Agent::new("snake");
    acmd::install(agent);
    status::install(agent);
    frame::install(agent);
    agent.install();

    c4::install();
    cypher::install();
    missile::install();
    trenchmortarbullet::install();
}