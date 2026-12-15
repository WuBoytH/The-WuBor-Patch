use super::*;

unsafe extern "C" fn falco_attacklw4start_end(fighter: &mut L2CFighterCommon) -> L2CValue {
    if fighter.global_table[STATUS_KIND].get_i32() != *FIGHTER_STATUS_KIND_ATTACK_LW4 {
        VarModule::off_flag(fighter.module_accessor, vars::falco::instance::flag::KAA);
    }
    fighter.status_end_AttackLw4Start()
}

unsafe extern "C" fn falco_attacklw4hold_end(fighter: &mut L2CFighterCommon) -> L2CValue {
    VarModule::off_flag(fighter.module_accessor, vars::falco::instance::flag::KAA);
    fighter.status_end_AttackLw4Hold()
}

unsafe extern "C" fn falco_attacklw4_end(fighter: &mut L2CFighterCommon) -> L2CValue {
    VarModule::off_flag(fighter.module_accessor, vars::falco::instance::flag::KAA);
    fighter.status_end_AttackLw4()
}

pub fn install(agent: &mut Agent) {
    agent.status(End, *FIGHTER_STATUS_KIND_ATTACK_LW4_START, falco_attacklw4start_end);

    agent.status(End, *FIGHTER_STATUS_KIND_ATTACK_LW4_HOLD, falco_attacklw4hold_end);

    agent.status(End, *FIGHTER_STATUS_KIND_ATTACK_LW4, falco_attacklw4_end);
}