use super::*;
use super::vl;

#[no_mangle]
pub extern "C" fn add_sp(module_accessor: *mut BattleObjectModuleAccessor, amount: f32) {
    unsafe {
        let meter_max = VarModule::get_float(module_accessor, vars::yu::instance::float::SP_GAUGE_MAX);
        let meter_const = vars::yu::instance::float::SP_GAUGE;
        if !VarModule::is_flag(module_accessor, vars::yu::instance::flag::SHADOW_FRENZY) {
            if !VarModule::is_flag(module_accessor, vars::yu::status::flag::IS_EX) {
                let mut amount_add = amount;
                if !shadow_id(module_accessor) {
                    amount_add *= 0.75;
                }
                if VarModule::get_int(module_accessor, vars::yu::instance::int::SP_GAIN_PENALTY) > 0 {
                    amount_add *= 0.1;
                }
                FGCModule::update_meter(module_accessor, amount_add, meter_max, meter_const);
            }
        }
    }
}

pub unsafe extern "C" fn spent_meter(module_accessor: *mut BattleObjectModuleAccessor, onemore: bool) -> bool {
    let mut spent = false;
    let sp = VarModule::get_float(module_accessor, vars::yu::instance::float::SP_GAUGE);
    if sp > 0.0 {
        if VarModule::is_flag(module_accessor, vars::yu::instance::flag::SHADOW_FRENZY) {
            if onemore {
                VarModule::set_float(
                    module_accessor,
                    vars::yu::instance::float::SPENT_SP,
                    vl::param_private::sp_onemore_shadow,
                );
                spent = true;
            }
            else {
                VarModule::set_float(
                    module_accessor,
                    vars::yu::instance::float::SPENT_SP,
                    vl::param_private::sp_ex_shadow
                );
                spent = true;
            }
        }
        else if sp >= vl::param_private::sp_single {
            VarModule::set_float(
                module_accessor,
                vars::yu::instance::float::SPENT_SP,
                vl::param_private::sp_single
            );
            spent = true;
        }
    }
    if spent {
        VarModule::set_int(
            module_accessor,
            vars::yu::instance::int::SP_GAIN_PENALTY,
            vl::param_private::sp_gain_penalty
        );
    }
    spent
}

pub unsafe extern "C" fn spent_meter_super(module_accessor: *mut BattleObjectModuleAccessor) -> bool {
    let mut spent = false;
    let sp = VarModule::get_float(module_accessor, vars::yu::instance::float::SP_GAUGE);
    if sp > 0.0 {
        if VarModule::is_flag(module_accessor, vars::yu::instance::flag::SHADOW_FRENZY) {
            VarModule::set_float(
                module_accessor,
                vars::yu::instance::float::SPENT_SP,
                vl::param_private::sp_super_shadow
            );
            spent = true;
        }
        else if sp >= vl::param_private::sp_super {
            VarModule::set_float(
                module_accessor,
                vars::yu::instance::float::SPENT_SP,
                vl::param_private::sp_super
            );
            spent = true;
        }
    }
    if spent {
        VarModule::set_int(
            module_accessor,
            vars::yu::instance::int::SP_GAIN_PENALTY,
            vl::param_private::sp_gain_penalty
        );
    }
    spent
}

pub unsafe extern "C" fn upper_invuln(module_accessor: *mut BattleObjectModuleAccessor, is_invuln: bool) {
    if is_invuln {
        HitModule::set_status_joint(module_accessor, Hash40::new("waist"), HitStatus(*HIT_STATUS_INVINCIBLE), 0);
        HitModule::set_status_joint(module_accessor, Hash40::new("hip"), HitStatus(*HIT_STATUS_INVINCIBLE), 0);
        HitModule::set_status_joint(module_accessor, Hash40::new("head"), HitStatus(*HIT_STATUS_INVINCIBLE), 0);
        HitModule::set_status_joint(module_accessor, Hash40::new("shoulderr"), HitStatus(*HIT_STATUS_INVINCIBLE), 0);
        HitModule::set_status_joint(module_accessor, Hash40::new("shoulderl"), HitStatus(*HIT_STATUS_INVINCIBLE), 0);
        HitModule::set_status_joint(module_accessor, Hash40::new("armr"), HitStatus(*HIT_STATUS_INVINCIBLE), 0);
        HitModule::set_status_joint(module_accessor, Hash40::new("arml"), HitStatus(*HIT_STATUS_INVINCIBLE), 0);
    }
    else {
        HitModule::set_status_joint(module_accessor, Hash40::new("waist"), HitStatus(*HIT_STATUS_NORMAL), 0);
        HitModule::set_status_joint(module_accessor, Hash40::new("hip"), HitStatus(*HIT_STATUS_NORMAL), 0);
        HitModule::set_status_joint(module_accessor, Hash40::new("head"), HitStatus(*HIT_STATUS_NORMAL), 0);
        HitModule::set_status_joint(module_accessor, Hash40::new("shoulderr"), HitStatus(*HIT_STATUS_NORMAL), 0);
        HitModule::set_status_joint(module_accessor, Hash40::new("shoulderl"), HitStatus(*HIT_STATUS_NORMAL), 0);
        HitModule::set_status_joint(module_accessor, Hash40::new("armr"), HitStatus(*HIT_STATUS_NORMAL), 0);
        HitModule::set_status_joint(module_accessor, Hash40::new("arml"), HitStatus(*HIT_STATUS_NORMAL), 0);
    }
}

pub unsafe extern "C" fn full_invuln(module_accessor: *mut BattleObjectModuleAccessor, is_invuln: bool) {
    if is_invuln {
        HitModule::set_whole(module_accessor, HitStatus(*HIT_STATUS_XLU), 0);
    }
    else {
        HitModule::set_whole(module_accessor, HitStatus(*HIT_STATUS_NORMAL), 0);
    }
}

#[no_mangle]
pub unsafe extern "C" fn shadow_id(_module_accessor: *mut BattleObjectModuleAccessor) -> bool {
    // let color = WorkModule::get_int(module_accessor, *FIGHTER_INSTANCE_WORK_ID_INT_COLOR);
    // color == 6 || color == 7
    false
}

pub unsafe extern "C" fn get_damage_mul(module_accessor: *mut BattleObjectModuleAccessor) -> f32 {
    if shadow_id(module_accessor) {
        vl::param_private::shadow_type_attack_mul
    }
    else {
        1.0
    }
}

pub unsafe extern "C" fn sp_glow_handler(module_accessor: *mut BattleObjectModuleAccessor) {
    let onemoreeff: u32 = EffectModule::req_follow(module_accessor, Hash40::new("sys_damage_elec"), smash::phx::Hash40::new("handr"), &Vector3f {x: 1.0, y: 0.0, z: 0.0}, &vars::ZERO_VECTOR, 0.3, true, 0, 0, 0, 0, 0, true, true) as u32;
    let onemoreeff2: u32 = EffectModule::req_follow(module_accessor, Hash40::new("sys_damage_elec"), smash::phx::Hash40::new("handl"), &Vector3f {x: 1.0, y: 0.0, z: 0.0}, &vars::ZERO_VECTOR, 0.3, true, 0, 0, 0, 0, 0, true, true) as u32;
    EffectModule::set_rate(module_accessor, onemoreeff, 2.0);
    EffectModule::set_rate(module_accessor, onemoreeff2, 2.0);
    if VarModule::is_flag(module_accessor, vars::yu::instance::flag::SHADOW_FRENZY) {
        EffectModule::set_rgb(module_accessor, onemoreeff, 0.6, 0.0, 1.0);
        EffectModule::set_rgb(module_accessor, onemoreeff2, 0.6, 0.0, 1.0);
    }
    else {
        EffectModule::set_rgb(module_accessor, onemoreeff, 1.0, 0.8, 0.0);
        EffectModule::set_rgb(module_accessor, onemoreeff2, 1.0, 0.8, 0.0);
    }
}

/// Keeps the HUD SP window in step with the SP gauge.
/// `instant` snaps the window to the current value, otherwise it only sends changes and lets the bar animate.
pub unsafe extern "C" fn sp_hud_update(module_accessor: *mut BattleObjectModuleAccessor, instant: bool) {
    let sp = VarModule::get_float(module_accessor, vars::yu::instance::float::SP_GAUGE);
    if instant
    || sp != VarModule::get_float(module_accessor, vars::yu::instance::float::SP_GAUGE_HUD) {
        FGCModule::update_hud_sp(module_accessor, sp, instant);
        VarModule::set_float(module_accessor, vars::yu::instance::float::SP_GAUGE_HUD, sp);
    }
}

#[no_mangle]
pub extern "C" fn handle_slow(
    module_accessor: *mut BattleObjectModuleAccessor,
    defender_boma: *mut BattleObjectModuleAccessor
) {
    unsafe {
        let slow_mul;
        let frames;
        if VarModule::is_flag(module_accessor, vars::yu::status::flag::SPECIAL_LW_ROMAN_MOVE) {
            slow_mul = vl::param_special_lw::onemore_slowdown_mul;
            frames = vl::param_special_lw::onemore_slowdown_frame;
        }
        else {
            slow_mul = vl::param_special_lw::onemore_slowdown_mul_on_hit;
            frames = vl::param_special_lw::onemore_slowdown_frame_on_hit;
        }
        let slow_frame = SlowModule::frame(defender_boma, 0) as i32;
        if slow_frame <= frames {
            SlowModule::set(defender_boma, 0, slow_mul, frames, false, *BATTLE_OBJECT_ID_INVALID as u32);
        }
    }
}

pub unsafe extern "C" fn check_sp_skill(module_accessor: *mut BattleObjectModuleAccessor) -> bool {
    if !VarModule::is_flag(module_accessor, vars::yu::status::flag::IS_EX)
    && ControlModule::get_button(module_accessor) & 3 == 3
    && spent_meter(module_accessor, false) {
        let spent = VarModule::get_float(module_accessor, vars::yu::instance::float::SPENT_SP);
        let meter_max = VarModule::get_float(module_accessor, vars::yu::instance::float::SP_GAUGE_MAX);
        FGCModule::update_meter(module_accessor, -spent, meter_max, vars::yu::instance::float::SP_GAUGE);
        VarModule::set_int(module_accessor, vars::yu::instance::int::SP_FLASH_TIMER, 40);
        VarModule::on_flag(module_accessor, vars::yu::status::flag::IS_EX);
        return true;
    }

    false
}