use super::{*, helper::*};

extern "C" {
    #[link_name = "common_fighter_frame"]
    pub fn common_fighter_frame(fighter: &mut L2CFighterCommon);
}

unsafe extern "C" fn lucina_training_tools(fighter: &mut L2CFighterCommon) {
    if smashball::is_training_mode()
    && [
        *FIGHTER_STATUS_KIND_GUARD_ON,
        *FIGHTER_STATUS_KIND_GUARD
    ].contains(&StatusModule::status_kind(fighter.module_accessor)) {
        let meter_max = VarModule::get_float(fighter.module_accessor, vars::yu::instance::float::SP_GAUGE_MAX);
        let meter_const = vars::yu::instance::float::SP_GAUGE;
        if ControlModule::check_button_on_trriger(fighter.module_accessor, *CONTROL_PAD_BUTTON_APPEAL_S_L) {
            FGCModule::update_meter(fighter.module_accessor, -25.0, meter_max, meter_const);
        }
        if ControlModule::check_button_on_trriger(fighter.module_accessor, *CONTROL_PAD_BUTTON_APPEAL_S_R) {
            FGCModule::update_meter(fighter.module_accessor, 25.0, meter_max, meter_const);
        }
        // if ControlModule::check_button_on_trriger(fighter.module_accessor, *CONTROL_PAD_BUTTON_APPEAL_LW) {
        //     if TRAINING_TOOLS[entry_id(fighter.module_accessor)] {
        //         TRAINING_TOOLS[entry_id(fighter.module_accessor)] = false;
        //         let pos = Vector3f{x: 0.0, y: 13.0, z: 0.0};
        //         let rot = Vector3f{x: 0.0, y: 90.0, z: 0.0};
        //         let onemoreeff: u32 = EffectModule::req_follow(fighter.module_accessor, Hash40::new("sys_counter_flash"), Hash40::new("top"), &pos, &rot, 1.0, false, 0, 0, 0, 0, 0, false, false) as u32;
        //         EffectModule::set_rgb(fighter.module_accessor, onemoreeff, 0.0, 0.0, 5.0);
        //     }
        //     else {
        //         TRAINING_TOOLS[entry_id(fighter.module_accessor)] = true;
        //         let pos = Vector3f{x: 0.0, y: 13.0, z: 0.0};
        //         let rot = Vector3f{x: 0.0, y: 90.0, z: 0.0};
        //         let onemoreeff: u32 = EffectModule::req_follow(fighter.module_accessor, Hash40::new("sys_counter_flash"), Hash40::new("top"), &pos, &rot, 1.0, false, 0, 0, 0, 0, 0, false, false) as u32;
        //         EffectModule::set_rgb(fighter.module_accessor, onemoreeff, 5.0, 0.0, 0.0);
        //     }
        // }
    }
}

unsafe extern "C" fn lucina_normal_shadow_effects(fighter: &mut L2CFighterCommon) {
    if shadow_id(fighter.module_accessor) {
        if SoundModule::is_playing(fighter.module_accessor, Hash40::new("vc_lucina_missfoot01")) {
            SoundModule::stop_se(fighter.module_accessor, Hash40::new("vc_lucina_missfoot01"), 0);
            macros::PLAY_SE(fighter, Hash40::new("vc_shadow_missfoot01"));
        }
        if SoundModule::is_playing(fighter.module_accessor, Hash40::new("vc_lucina_missfoot02")) {
            SoundModule::stop_se(fighter.module_accessor, Hash40::new("vc_lucina_missfoot02"), 0);
            macros::PLAY_SE(fighter, Hash40::new("vc_shadow_missfoot02"));
        }
        if SoundModule::is_playing(fighter.module_accessor, Hash40::new("vc_lucina_damage_twinkle")) {
            SoundModule::stop_se(fighter.module_accessor, Hash40::new("vc_lucina_damage_twinkle"), 0);
            macros::PLAY_SE(fighter, Hash40::new("vc_shadow_damage_twinkle"));
        }
        if SoundModule::is_playing(fighter.module_accessor, Hash40::new("vc_lucina_knockout")) {
            SoundModule::stop_se(fighter.module_accessor, Hash40::new("vc_lucina_knockout"), 0);
            macros::PLAY_SE(fighter, Hash40::new("vc_shadow_knockout"));
        }
    }
}

unsafe extern "C" fn lucina_one_more_check(fighter: &mut L2CFighterCommon) {
    let status = fighter.global_table[STATUS_KIND].get_i32();
    // if status == *FIGHTER_STATUS_KIND_THROW {
    //     if !CatchModule::is_catch(fighter.module_accessor)
    //     && !VarModule::is_flag(fighter.module_accessor, vars::yu::status::flag::CAN_ONE_MORE) {
    //         VarModule::on_flag(fighter.module_accessor, vars::yu::status::flag::CAN_ONE_MORE);
    //     }
    // }
    // else if AttackModule::is_infliction_status(fighter.module_accessor, *COLLISION_KIND_MASK_HIT | *COLLISION_KIND_MASK_SHIELD)
    // && !CatchModule::is_catch(fighter.module_accessor)
    // && status != *FIGHTER_STATUS_KIND_SPECIAL_HI {
    //     VarModule::on_flag(fighter.module_accessor, vars::yu::status::flag::CAN_ONE_MORE);
    // }
    if fighter.global_table[STATUS_KIND_INTERRUPT].get_i32() != *FIGHTER_STATUS_KIND_SPECIAL_LW {
        if !WorkModule::is_enable_transition_term(fighter.module_accessor, *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_SPECIAL_LW)
        && AttackModule::is_infliction_status(fighter.module_accessor, *COLLISION_KIND_MASK_HIT | *COLLISION_KIND_MASK_SHIELD) {
            VarModule::on_flag(fighter.module_accessor, vars::yu::instance::flag::ROMAN_ON_HIT);
        }
        else {
            VarModule::off_flag(fighter.module_accessor, vars::yu::instance::flag::ROMAN_ON_HIT);
        }
    }
    let cat1 = fighter.global_table[CMD_CAT1].get_i32();
    if status == *FIGHTER_STATUS_KIND_THROW
    && !CatchModule::is_catch(fighter.module_accessor) {
        if cat1 & *FIGHTER_PAD_CMD_CAT1_FLAG_SPECIAL_LW != 0
        && spent_meter(fighter.module_accessor, true) {
            VarModule::on_flag(fighter.module_accessor, vars::yu::instance::flag::ROMAN_ON_HIT);
            fighter.change_status(FIGHTER_STATUS_KIND_SPECIAL_LW.into(), true.into());
        }
        else if shadow_id(fighter.module_accessor)
        && fighter.global_table[CMD_CAT2].get_i32() & *FIGHTER_PAD_CMD_CAT2_FLAG_APPEAL_HI != 0
        && VarModule::get_float(fighter.module_accessor, vars::yu::instance::float::SP_GAUGE) >= 25.0
        && !VarModule::is_flag(fighter.module_accessor, vars::yu::instance::flag::SHADOW_FRENZY) {
            fighter.change_status(FIGHTER_MARTH_STATUS_KIND_SPECIAL_LW_HIT.into(), true.into());
        }
    }
    if shadow_id(fighter.module_accessor)
    && [hash40("appeal_hi_l"), hash40("appeal_hi_r")].contains(&MotionModule::motion_kind(fighter.module_accessor))
    && !VarModule::is_flag(fighter.module_accessor, vars::yu::instance::flag::SHADOW_FRENZY)
    && VarModule::get_float(fighter.module_accessor, vars::yu::instance::float::SP_GAUGE) >= 25.0
    && fighter.global_table[CMD_CAT2].get_i32() & *FIGHTER_PAD_CMD_CAT2_FLAG_APPEAL_HI != 0 {
        fighter.change_status(FIGHTER_MARTH_STATUS_KIND_SPECIAL_LW_HIT.into(), true.into());
    }
}

unsafe extern "C" fn lucina_sb_flash(fighter: &mut L2CFighterCommon) {
    if VarModule::get_int(fighter.module_accessor, vars::yu::instance::int::SP_FLASH_TIMER) > 0 {
        if VarModule::get_int(fighter.module_accessor, vars::yu::instance::int::SP_FLASH_TIMER) % 10 == 0 {
            if VarModule::is_flag(fighter.module_accessor, vars::yu::instance::flag::SHADOW_FRENZY) {
                macros::FLASH(fighter, 0.4, 0.0, 1.0, 1.0);
            }
            else {
                macros::FLASH(fighter, 1.0, 1.0, 0.0, 0.75);
            }
        }
        else if VarModule::get_int(fighter.module_accessor, vars::yu::instance::int::SP_FLASH_TIMER) % 5 == 0 {
            macros::COL_NORMAL(fighter);
        }
        VarModule::dec_int(fighter.module_accessor, vars::yu::instance::int::SP_FLASH_TIMER);
    }
}

unsafe extern "C" fn on_main(fighter: &mut L2CFighterCommon) {
    common_fighter_frame(fighter);
    lucina_training_tools(fighter);
    lucina_normal_shadow_effects(fighter);
    lucina_one_more_check(fighter);
    lucina_sb_flash(fighter);
}

pub fn install(agent: &mut Agent) {
    agent.on_line(Main, on_main);
}