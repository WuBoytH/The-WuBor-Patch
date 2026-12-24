use crate::imports::*;
use wubor_utils::offsets;

// Only extra elec hitlag for hit character
#[skyline::hook(offset = offsets::system::engine::CHANGE_ELEC_HITLAG_FOR_ATTACKER, inline)]
unsafe fn change_elec_hitlag_for_attacker(ctx: &mut skyline::hooks::InlineCtx) {
    let is_attacker = ctx.registers[4].w() & 1 == 0;
    if ctx.registers[8].x() == hash40("collision_attr_elec") && is_attacker {
        ctx.registers[8].set_x(hash40("collision_attr_normal"));
    }
}

// Autoturn for Ryu, Ken, Terry, and Kazuya
// #[skyline::hook(offset = 0x69a6e0)]
// unsafe fn autoturn_handler(
//     module_accessor: *mut BattleObjectModuleAccessor,
//     is_landing_special: bool,
//     status: i32,
//     some_uint: u32
// ) -> f32 {
//     let kind = WorkModule::get_int(module_accessor, *FIGHTER_INSTANCE_WORK_ID_INT_KIND);
//     if [*FIGHTER_KIND_DOLLY, *FIGHTER_KIND_DEMON].contains(&kind)
//     && !(0x0..0xA).contains(&status)
//     && !(0x1E4..0x1EB).contains(&status) {
//         return 0.0;
//     }
//     original!()(module_accessor, is_landing_special, status, some_uint)
// }

// Forces parry hitlag to be a constant value
#[skyline::hook(offset = offsets::system::engine::SET_PARRY_HITLAG, inline)]
unsafe fn set_parry_hitlag(ctx: &mut skyline::hooks::InlineCtx) {
    let parry_hitlag = ctx.registers[28].w();
    ctx.registers[26].set_w(parry_hitlag);
}

/// The amount of hitlag both fighters take when their attacks clash.
const CLASH_HITLAG_FRAME : u32 = 18;

// Forces clash hitlag to be a constant value
#[skyline::hook(offset = offsets::system::engine::SET_CLASH_HITLAG, inline)]
unsafe fn set_clash_hitlag(ctx: &mut skyline::hooks::InlineCtx) {
    let fighter = ctx.registers[21].x() as *mut Fighter;
    let module_accessor = (*fighter).battle_object.module_accessor;
    VarModule::on_flag(module_accessor, vars::fighter::status::flag::CLASH);
    ctx.registers[0].set_w(CLASH_HITLAG_FRAME);
}

#[skyline::hook(offset = offsets::system::engine::CLASH_POWER_DIFF_CHECK, inline)]
unsafe fn clash_power_diff_check(ctx: &mut skyline::hooks::InlineCtx) {
    let attack_module = ctx.registers[22].x() as *const u64;
    let opponent_attack_module = ctx.registers[23].x() as *const u64;
    let module_accessor = *attack_module.add(1) as *mut BattleObjectModuleAccessor;
    let opponent_module_accessor = *opponent_attack_module.add(1) as *mut BattleObjectModuleAccessor;
    if utility::get_category(&mut *module_accessor) != *BATTLE_OBJECT_CATEGORY_FIGHTER
    || utility::get_category(&mut *opponent_module_accessor) != *BATTLE_OBJECT_CATEGORY_FIGHTER {
        return;
    }
    let power = ctx.registers_f[9].s();
    let power_diff = ctx.registers_f[10].s();
    let opponent_power = ctx.registers_f[11].s();
    if opponent_power - power_diff >= power {
        // Passes the vanilla check, which then discards this collision without a clash.
        ctx.registers_f[0].set_s(opponent_power);
    }
}

/// Reads the common `rebound_power_diff` param the same way the vanilla rebound check does.
unsafe fn get_rebound_power_diff() -> f32 {
    #[repr(C)]
    struct ParamRef(*const u64, u64);
    let text = skyline::hooks::getRegionAddress(skyline::hooks::Region::Text) as usize;
    let accessor = **((text + offsets::system::engine::COMMON_PARAM_ACCESSOR) as *const *const *const *const u64);
    let get_param : extern "C" fn(*const *const u64, u64) -> ParamRef = std::mem::transmute(*(*accessor).add(0x10 / 8));
    let param = get_param(accessor, 0x124c658c8c);
    let get_float : extern "C" fn(*const ParamRef) -> f32 = std::mem::transmute(*param.0.add(0x38 / 8));
    get_float(&param)
}

/// The power of a hitbox as the vanilla rebound check calculates it.
unsafe fn get_clash_power(module_accessor: *mut BattleObjectModuleAccessor, id: u32) -> f32 {
    let attack_module = *((module_accessor as *const u8).add(0xa0) as *const *const *const u64);
    let vtable = *attack_module;
    let get_power : extern "C" fn(*const *const u64, u32, bool, f32, bool) -> f32 = std::mem::transmute(*vtable.add(0x158 / 8));
    let get_power_up : extern "C" fn(*const *const u64) -> f32 = std::mem::transmute(*vtable.add(0x458 / 8));
    let get_customize_ratio : extern "C" fn(*const *const u64) -> f32 = std::mem::transmute(*vtable.add(0x298 / 8));
    get_power(attack_module, id, false, 1.0, false) * get_power_up(attack_module) * get_customize_ratio(attack_module)
}

// Fighters whose attack lost a priority check this frame, as (loser id, winner id).
static mut CLASH_LOSERS : Vec<(u32, u32)> = Vec::new();

// The collision pass runs once per frame, checking hitbox against hitbox before hitbox against hurtbox.
#[skyline::hook(offset = offsets::system::engine::COLLISION_LOG_MANAGER_COLLIDE, inline)]
unsafe fn clash_losers_clear(_ctx: &mut skyline::hooks::InlineCtx) {
    (*std::ptr::addr_of_mut!(CLASH_LOSERS)).clear();
}

// Runs for every collision a fighter's hitbox is about to register, returning false discards it.
// When two fighters' hitboxes overlap but one out-prioritizes the other, the clash is never registered,
// so the stronger attack can still hit on that same frame instead of losing it to a discarded clash.
// The weaker attack is then stopped from hitting the winner for the rest of that frame, so it can't trade.
unsafe extern "C" fn clash_collision_check(
    object: *const u8,
    opponent_object: *const u8,
    collision: *const u32,
    opponent_collision: *const u32,
    id: u32,
    opponent_id: u32
) -> bool {
    // The low bits of the collision flags are the collision type, 1 is an attack.
    if *collision.add(2) & 0x7f != 1 {
        return true;
    }
    let object_id = *(object.add(0x28) as *const u32);
    let opponent_object_id = *(opponent_object.add(0x28) as *const u32);
    let losers = &mut *std::ptr::addr_of_mut!(CLASH_LOSERS);
    if *opponent_collision.add(2) & 0x7f != 1 {
        return !losers.contains(&(object_id, opponent_object_id));
    }
    if object_id >> 28 != *BATTLE_OBJECT_CATEGORY_FIGHTER as u32
    || opponent_object_id >> 28 != *BATTLE_OBJECT_CATEGORY_FIGHTER as u32 {
        return true;
    }
    let power = get_clash_power(sv_battle_object::module_accessor(object_id), id);
    let opponent_power = get_clash_power(sv_battle_object::module_accessor(opponent_object_id), opponent_id);
    if (power - opponent_power).abs() < get_rebound_power_diff() {
        return true;
    }
    let pair = if power < opponent_power { (object_id, opponent_object_id) } else { (opponent_object_id, object_id) };
    // If different hitboxes disagree on who wins, the first result stands.
    if !losers.contains(&pair) && !losers.contains(&(pair.1, pair.0)) {
        losers.push(pair);
    }
    false
}

#[skyline::hook(offset = offsets::system::engine::CLASH_SITUATION_MASK, inline)]
unsafe fn clash_situation_mask(ctx: &mut skyline::hooks::InlineCtx) {
    let attack_module = ctx.registers[20].x() as *const u64;
    let module_accessor = *attack_module.add(1) as *mut BattleObjectModuleAccessor;
    if utility::get_category(&mut *module_accessor) == *BATTLE_OBJECT_CATEGORY_FIGHTER {
        ctx.registers[12].set_w(0xe0000000);
        let attack_data = ctx.registers[8].x() as *const u8;
        let collision = *(attack_data.add(0x100) as *const *mut u8);
        if !collision.is_null() {
            *(collision.add(0x30) as *mut usize) = clash_collision_check as *const () as usize;
        }
    }
}

#[skyline::hook(offset = offsets::system::engine::REVERSE_TRUMP_LOGIC, inline)]
unsafe extern "C" fn reverse_trump_logic(ctx: &mut skyline::hooks::InlineCtx) {
    let object = ctx.registers[23].x() as *mut BattleObject;
    WorkModule::on_flag((*object).module_accessor, *FIGHTER_STATUS_CLIFF_FLAG_TO_ROB);
}

#[skyline::hook(offset = offsets::system::engine::FORCE_REFLECT_FULL_LIFETIME, inline)]
unsafe extern "C" fn force_reflect_full_lifetime(ctx: &mut skyline::hooks::InlineCtx) {
    ctx.registers[8].set_x(0);
}

#[skyline::hook(offset = offsets::system::engine::SHIELD_BREAK_LR_SET, inline)]
unsafe extern "C" fn shield_break_lr_set(ctx: &mut skyline::hooks::InlineCtx) {
    let fighter = ctx.registers[19].x() as *mut Fighter;
    let module_accessor = (*fighter).battle_object.module_accessor;
    let lr = *(fighter as *const f32).add(0xf738 / 0x4);
    WorkModule::set_float(module_accessor, lr, *FIGHTER_STATUS_GUARD_DAMAGE_WORK_FLOAT_SHIELD_LR);
}

#[skyline::hook(offset = offsets::system::engine::SHIELD_SET_FACING_LR, inline)]
unsafe extern "C" fn shield_set_facing_lr(ctx: &mut skyline::hooks::InlineCtx) {
    let fighter = ctx.registers[19].x() as *mut Fighter;
    let module_accessor = (*fighter).battle_object.module_accessor;
    let opponent_object_id = ctx.registers[23].w();
    let dir = if sv_battle_object::category(opponent_object_id) == *BATTLE_OBJECT_CATEGORY_FIGHTER {
        let opponent_module_accessor = sv_battle_object::module_accessor(opponent_object_id);
        let pos_x = PostureModule::pos_x(module_accessor);
        let opponent_pos_x = PostureModule::pos_x(opponent_module_accessor);
        if pos_x > opponent_pos_x {
            -1.0
        }
        else if pos_x < opponent_pos_x {
            1.0
        }
        else {
            0.0
        }
    }
    else {
        0.0
    };
    VarModule::set_float(module_accessor, vars::guard::float::GUARD_DAMAGE_FACING_DIR, dir);
}

#[skyline::hook(offset = offsets::system::engine::SHIELD_HEALTH_RECOVERY_CHECK_MAX, inline)]
unsafe extern "C" fn shield_health_recovery_check_max(ctx: &mut skyline::hooks::InlineCtx) {
    let fighter = ctx.registers[19].x() as *mut Fighter;
    shield_recovery_burnout_check(fighter);
}

#[skyline::hook(offset = offsets::system::engine::SHIELD_HEALTH_RECOVERY_CHECK_LESS_THAN_MAX, inline)]
unsafe extern "C" fn shield_health_recovery_check_less_than_max(ctx: &mut skyline::hooks::InlineCtx) {
    let fighter = ctx.registers[19].x() as *mut Fighter;
    shield_recovery_burnout_check(fighter);
}

unsafe extern "C" fn shield_recovery_burnout_check(fighter: *mut Fighter) {
    let module_accessor = (*fighter).battle_object.module_accessor;
    if VarModule::is_flag(module_accessor, vars::fighter::instance::flag::BURNOUT) {
        let shield_recovery1 = WorkModule::get_param_float(module_accessor, hash40("common"), hash40("shield_recovery1"));
        let shield_recovery = WorkModule::get_param_float(module_accessor, hash40("shield_recovery"), 0);
        let mut shield_health = WorkModule::get_float(module_accessor, *FIGHTER_INSTANCE_WORK_ID_FLOAT_GUARD_SHIELD);
        let shield_health_max = WorkModule::get_float(module_accessor, *FIGHTER_INSTANCE_WORK_ID_FLOAT_GUARD_SHIELD_MAX);
        shield_health = (shield_health + (shield_recovery1 * shield_recovery)).min(shield_health_max);
        if shield_health >= shield_health_max {
            EffectModule::remove_common(module_accessor, Hash40::new("burnout"));
            SoundModule::play_se(
                module_accessor,
                Hash40::new("se_common_burnout_recover"),
                true,
                false,
                false,
                false,
                enSEType(0)
            );
            ColorBlendModule::cancel_main_color(module_accessor, 0);
            VarModule::set_int(module_accessor, vars::fighter::instance::int::BURNOUT_EFF_FRAME, 0);
            VarModule::off_flag(module_accessor, vars::fighter::instance::flag::BURNOUT);
        }
        WorkModule::set_float(module_accessor, shield_health, *FIGHTER_INSTANCE_WORK_ID_FLOAT_GUARD_SHIELD);
    }
}

#[skyline::hook(offset = offsets::system::engine::FIGHTER_GLOBAL_PER_FRAME)]
unsafe extern "C" fn fighter_global_per_frame(fighter: &mut Fighter) {
    original!()(fighter);
    let battle_object_slow = singletons::BattleObjectSlow() as *mut u8;
    let module_accessor = fighter.battle_object.module_accessor;
    if *battle_object_slow.add(0x8) == 0 || *(battle_object_slow as *const u32) == 0 {
        VarModule::countdown_int(module_accessor, vars::fighter::instance::int::GUARD_CANCEL_PASS_FRAME, 0);
    }
    if ControlModule::check_button_on(module_accessor, *CONTROL_PAD_BUTTON_GUARD)
    || ControlModule::check_button_on(module_accessor, *CONTROL_PAD_BUTTON_GUARD_HOLD) {
        let frame = VarModule::get_int(module_accessor, vars::fighter::instance::int::GUARD_BUTTON_ON_FRAME);
        VarModule::set_int(module_accessor, vars::fighter::instance::int::GUARD_BUTTON_ON_FRAME, (frame + 1).min(0xFE));
    }
    else {
        let frame = VarModule::get_int(module_accessor, vars::fighter::instance::int::GUARD_BUTTON_ON_FRAME);
        VarModule::set_int(module_accessor, vars::fighter::instance::int::GUARD_BUTTON_ON_FRAME, 0);
        if frame != 0 {
            VarModule::set_int(module_accessor, vars::fighter::instance::int::GUARD_BUTTON_ON_FRAME_PREV, 0);
        }
        let frame_prev = VarModule::get_int(module_accessor, vars::fighter::instance::int::GUARD_BUTTON_ON_FRAME_PREV);
        VarModule::set_int(module_accessor, vars::fighter::instance::int::GUARD_BUTTON_ON_FRAME_PREV, (frame_prev + 1).min(0xFE));
    }
}

#[skyline::hook(offset = offsets::system::engine::DAMAGE_LEVEL, inline)]
unsafe extern "C" fn damage_level_hook(ctx: &mut skyline::hooks::InlineCtx) {
    let module_accessor = ctx.registers[19].x() as *mut BattleObjectModuleAccessor;
    // if VarModule::is_flag(module_accessor, thrown::flag::FORCE_LAUNCHED) {
    if StatusModule::status_kind(module_accessor) == *FIGHTER_STATUS_KIND_THROWN {
        ctx.registers[0].set_w(3);
    }
}

#[skyline::hook(offset = offsets::system::engine::HITSTUN_GRAVITY_1, inline)]
unsafe fn hitstun_gravity_1(ctx: &mut skyline::hooks::InlineCtx) {
    // println!("grav1");
    hitstun_gravity_inner(ctx);
}

#[skyline::hook(offset = offsets::system::engine::HITSTUN_GRAVITY_2, inline)]
unsafe fn hitstun_gravity_2(ctx: &mut skyline::hooks::InlineCtx) {
    // println!("grav2");
    hitstun_gravity_inner(ctx);
}

#[skyline::hook(offset = offsets::system::engine::HITSTUN_GRAVITY_3, inline)]
unsafe fn hitstun_gravity_3(ctx: &mut skyline::hooks::InlineCtx) {
    // println!("grav3");
    hitstun_gravity_inner(ctx);
}

unsafe extern "C" fn hitstun_gravity_inner(ctx: &mut skyline::hooks::InlineCtx) {
    let gravity = ctx.registers_f[0].s();
    // println!("Gravity: {}", gravity);
    let clamped = gravity.clamp(0.125, 0.15);
    // if clamped != gravity {
    //     println!("it's clampin' time: {}", clamped);
    // }
    ctx.registers_f[0].set_s(clamped);
}

#[skyline::hook(offset = offsets::system::engine::HITSTUN_FALL_SPEED_1, inline)]
unsafe fn hitstun_fall_speed_1(ctx: &mut skyline::hooks::InlineCtx) {
    // println!("fall1");
    hitstun_fall_speed_inner(ctx);
}

#[skyline::hook(offset = offsets::system::engine::HITSTUN_FALL_SPEED_2, inline)]
unsafe fn hitstun_fall_speed_2(ctx: &mut skyline::hooks::InlineCtx) {
    // println!("fall2");
    hitstun_fall_speed_inner(ctx);
}

#[skyline::hook(offset = offsets::system::engine::HITSTUN_FALL_SPEED_3, inline)]
unsafe fn hitstun_fall_speed_3(ctx: &mut skyline::hooks::InlineCtx) {
    // println!("fall3");
    hitstun_fall_speed_inner(ctx);
}

unsafe extern "C" fn hitstun_fall_speed_inner(ctx: &mut skyline::hooks::InlineCtx) {
    let fall_speed = ctx.registers_f[0].s();
    // println!("Fall Speed: {}", fall_speed);
    let clamped = fall_speed.clamp(1.5, 1.8);
    // if clamped != fall_speed {
    //     println!("it's clampin' time: {}", clamped);
    // }
    ctx.registers_f[0].set_s(clamped);
}

#[skyline::hook(offset = offsets::system::engine::FORCE_NORMAL_HITSTUN_FALLSPEEDS_1, inline)]
unsafe fn force_normal_hitstun_fallspeeds1(ctx: &mut skyline::hooks::InlineCtx) {
    ctx.registers[24].set_w(1);
}

#[skyline::hook(offset = offsets::system::engine::FORCE_NORMAL_HITSTUN_FALLSPEEDS_2, inline)]
unsafe fn force_normal_hitstun_fallspeeds2(ctx: &mut skyline::hooks::InlineCtx) {
    ctx.registers[8].set_w(1);
}

#[skyline::hook(offset = offsets::system::engine::RESET_COMBO_COUNTER_CHECK_1, inline)]
unsafe extern "C" fn reset_combo_counter_check_1(ctx: &mut skyline::hooks::InlineCtx) {
    // println!("[wubor::engine] reset combo counter check 1");
    reset_combo_counter_check_inner(ctx, 22, 8);
}

#[skyline::hook(offset = offsets::system::engine::RESET_COMBO_COUNTER_CHECK_2, inline)]
unsafe extern "C" fn reset_combo_counter_check_2(ctx: &mut skyline::hooks::InlineCtx) {
    // println!("[wubor::engine] reset combo counter check 2");
    reset_combo_counter_check_inner(ctx, 22, 19);
}

#[skyline::hook(offset = offsets::system::engine::RESET_COMBO_COUNTER_CHECK_3, inline)]
unsafe extern "C" fn reset_combo_counter_check_3(ctx: &mut skyline::hooks::InlineCtx) {
    // println!("[wubor::engine] reset combo counter check 3");
    reset_combo_counter_check_inner(ctx, 20, 8);
}

#[skyline::hook(offset = offsets::system::engine::RESET_COMBO_COUNTER_CHECK_4, inline)]
unsafe extern "C" fn reset_combo_counter_check_4(ctx: &mut skyline::hooks::InlineCtx) {
    // println!("[wubor::engine] reset combo counter check 4");
    reset_combo_counter_check_inner(ctx, 20, 24);
}

unsafe extern "C" fn reset_combo_counter_check_inner(
    ctx: &mut skyline::hooks::InlineCtx,
    fighter_register: usize,
    store_register: usize
) {
    let fighter = ctx.registers[fighter_register].x() as *mut Fighter;
    let module_accessor = (*fighter).battle_object.module_accessor;
    let can_transition = check_combo_transitions(module_accessor);

    ctx.registers[store_register].set_w(can_transition as u32);
}

#[skyline::hook(offset = offsets::system::engine::RESET_COMBO_COUNTER_HITSTUN_CHECK, inline)]
unsafe extern "C" fn reset_combo_counter_hitstun_check(ctx: &mut skyline::hooks::InlineCtx) {
    // println!("[wubor::engine] reset combo counter hitstun check");
    let fighter = ctx.registers[19].x() as *mut Fighter;
    let module_accessor = (*fighter).battle_object.module_accessor;
    let can_transition = check_combo_transitions(module_accessor);

    // if !can_transition {
    //     ctx.registers[24].set_w(1);
    // }
    ctx.registers[0].set_w(!can_transition as u32);
}

#[skyline::hook(offset = offsets::system::engine::RESET_COMBO_COUNTER_HITSTUN_CHECK_2, inline)]
unsafe extern "C" fn reset_combo_counter_hitstun_check_2(ctx: &mut skyline::hooks::InlineCtx) {
    // println!("[wubor::engine] reset combo counter hitstun check 2");
    let old = ctx.registers[8].w();
    if old == 1 {
        let fighter = ctx.registers[19].x() as *mut Fighter;
        let module_accessor = (*fighter).battle_object.module_accessor;
        let can_transition = check_combo_transitions(module_accessor);

        if !can_transition {
            ctx.registers[8].set_w(2);
        }
    }
}

#[skyline::hook(offset = offsets::system::engine::SET_COMBO_COUNTER_RED1, inline)]
unsafe extern "C" fn set_combo_counter_red1(ctx: &mut skyline::hooks::InlineCtx) {
    set_combo_counter_red_inner(ctx, 22);
}

#[skyline::hook(offset = offsets::system::engine::SET_COMBO_COUNTER_RED2, inline)]
unsafe extern "C" fn set_combo_counter_red2(ctx: &mut skyline::hooks::InlineCtx) {
    set_combo_counter_red_inner(ctx, 20);
}

#[allow(unused_variables)]
unsafe extern "C" fn set_combo_counter_red_inner(ctx: &mut skyline::hooks::InlineCtx, fighter_register: usize) {
    // let fighter = ctx.registers[fighter_register].x() as *mut Fighter;
    // let module_accessor = (*fighter).battle_object.module_accessor;
    // let hit_count = WorkModule::get_int(module_accessor, *FIGHTER_INSTANCE_WORK_ID_INT_SUCCEED_HIT_COUNT);
    // let brother_why_are_you_red = if hit_count == 0 {
    //     false
    // }
    // else {
    //     check_combo_transitions(module_accessor)
    // };
    // ctx.registers[0].set_w(!brother_why_are_you_red as u32);
    ctx.registers[0].set_w(1 as u32);
}

unsafe extern "C" fn check_combo_transitions(module_accessor: *mut BattleObjectModuleAccessor) -> bool {
    let transitions = [
        *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_GUARD_ON,
        *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_JUMP_SQUAT,
        *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_JUMP_SQUAT_BUTTON,
        *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_JUMP_AERIAL,
        *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_JUMP_AERIAL_BUTTON,
        *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_FLY,
        *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_FLY_BUTTON,
        *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_ATTACK,
        *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_ATTACK_AIR,
        *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_ESCAPE,
        *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_ESCAPE_AIR,
    ];
    for transition in transitions.iter() {
        if WorkModule::is_enable_transition_term(module_accessor, *transition) {
            // println!("[wubor::engine] Transition Term {:#x} is enabled.", *transition);
            return true;
        }
    }

    false
}

#[skyline::hook(offset = 0x6a7100)]
unsafe extern "C" fn request_cutin_hook(
    fighter_cut_in_manager: *mut u8,
    module_accessor: *mut BattleObjectModuleAccessor,
    object_kind_hash: u64,
    request_kind: u32,
    cut_in_data: *mut u8
) -> u64 {
    if request_kind == 4 {
        *(cut_in_data).add(0x84) = 0;
    }
    original!()(fighter_cut_in_manager, module_accessor, object_kind_hash, request_kind, cut_in_data)
}

#[skyline::hook(offset = 0x6a6db0)]
unsafe extern "C" fn finish_zoom_hitlag_handler(
    module_accessor: *mut BattleObjectModuleAccessor,
    request_kind: u32,
    param_3: u64
) {
    if request_kind != 4 {
        return;
    }

    let fpa2 = singletons::FighterParamAccessor2();
    let fpa2_struct = *((fpa2 as *mut u8).add(0x50) as *mut *mut u8);
    WorkModule::on_flag(module_accessor, *FIGHTER_INSTANCE_WORK_ID_FLAG_FINISH_CAMERA_TARGET);
    let is_no_comp = MotionModule::is_no_comp(module_accessor);
    let motion_kind_partial = MotionModule::motion_kind_partial(module_accessor, 1);
    let frame_partial = MotionModule::frame_partial(module_accessor, 1);
    let rate_partial = MotionModule::rate_partial(module_accessor, 1);
    MotionModule::set_no_comp(module_accessor, true);
    let motion_kind = MotionModule::motion_kind(module_accessor);
    let frame = MotionModule::frame(module_accessor);
    let rate = MotionModule::rate(module_accessor);
    let is_loop_flag = MotionModule::is_loop_flag(module_accessor);
    MotionModule::change_motion(
        module_accessor,
        Hash40::new_raw(motion_kind),
        frame,
        rate,
        is_loop_flag,
        0.0,
        true,
        true
    );
    if motion_kind_partial != hash40("invalid") && param_3 & 1 != 0 {
        MotionModule::add_motion_partial(
            module_accessor,
            1,
            Hash40::new_raw(motion_kind_partial),
            frame_partial,
            rate_partial,
            false,
            false,
            0.0,
            false,
            true,
            true
        );
    }
    MotionModule::set_no_comp(module_accessor, is_no_comp);
    let some_int = *(fpa2_struct as *mut i32).add(0x1144 / 0x4);
    let status = StatusModule::status_kind(module_accessor);
    let mut hit_stop = if [
        0x47,
        0x48,
        0x49,
        0x4A,
        0x4B,
    ].contains(&status) {
        if WorkModule::is_flag(module_accessor, *FIGHTER_STATUS_DAMAGE_FLAG_ELEC) {
            WorkModule::get_int(module_accessor, *FIGHTER_STATUS_DAMAGE_WORK_INT_HIT_STOP_FRAME)
        }
        else {
            StopModule::get_hit_stop_real_frame(module_accessor) as i32
        }
    }
    else if [
        0xc8,
        0x149,
        0x14c
    ].contains(&status) {
        WorkModule::get_int(module_accessor, *FIGHTER_STATUS_DAMAGE_WORK_INT_HIT_STOP_FRAME)
    }
    else {
        StopModule::get_hit_stop_real_frame(module_accessor) as i32
    };
    // println!("[wubor::finish_zoom] hit stop: {}", hit_stop);
    let store = if [
        0x47,
        0x48,
        0x49,
        0x4A,
        0x4B,
        0x4C,
        0x4D,
        0x4E,
        0x4F,
    ].contains(&status) {
        *FIGHTER_STATUS_DAMAGE_WORK_INT_HIT_STOP_FRAME
    }
    else {
        *FIGHTER_INSTANCE_WORK_ID_INT_FINISH_CAMERA_HIT_STOP_FRAME
    };
    WorkModule::set_int(module_accessor, some_int, store);

    // if param_3 & 1 != 0 {
    //     return;
    // }

    if hit_stop > 0 {
        let slow_mul = WorkModule::get_param_float(module_accessor, hash40("common"), hash40("finish_camera_slow_mul"));
        let mul = slow_mul as i32;
        if mul + 2 <= hit_stop {
            let new_mul = if mul != 0 {
                hit_stop / mul
            }
            else {
                0
            };
            hit_stop = (new_mul * mul) + 2;
        }
        let obj = *(module_accessor as *mut *mut u8).add(0xf1b8 / 0x8);
        *(obj.add(0x7e0) as *mut i32) = hit_stop;
    }

    let final_hitstop = if [
        0x47,
        0x48,
        0x49,
        0x4A,
        0x4B,
    ].contains(&status)
    && WorkModule::is_flag(module_accessor, *FIGHTER_STATUS_DAMAGE_FLAG_ELEC) {
        // println!("elec");
        (hit_stop as f32 * 1.5) as i32
    }
    else {
        some_int
    };

    StopModule::set_hit_stop_frame(module_accessor, final_hitstop, true);
}

#[skyline::hook(offset = 0x64446c, inline)]
unsafe extern "C" fn allow_finish_zoom_in_training(ctx: &mut skyline::hooks::InlineCtx) {
    if smashball::is_training_mode() {
        ctx.registers[8].set_x(1);
    }
}

// Lets throw release damage pass the "victim has no hitstop" bail in the death prediction,
// so throws trigger the finish zoom on release like any other hit.
// Vanilla only lets attacker category 3 (gimmick) through here. Throws can't be told apart by
// attack region (command grabs use BODY etc.), so any damage dealt directly by a fighter passes.
// w8 = attacker category (hit info + 0x48), already loaded.
#[skyline::hook(offset = 0x6429dc, inline)]
unsafe extern "C" fn finish_zoom_on_throw_release(ctx: &mut skyline::hooks::InlineCtx) {
    if ctx.registers[8].w() & 0xff == *BATTLE_OBJECT_CATEGORY_FIGHTER as u32 {
        ctx.registers[8].set_x(3);
    }
}

#[skyline::from_offset(0x6420c0)]
fn fighter_death_prediction(fighter: *mut Fighter, param_2: bool, is_thrown: bool, thrower_id: u32, hit_info: *const u8);

// The damage handler only runs the death prediction for hits that deal damage. Throws that deal
// their damage with a hitbox and then launch with a 0 damage ATTACK_ABS (Kazuya back throw,
// Incineroar side special) never get one for the hit that actually launches, so run it here.
// x22 = victim Fighter, x4 = hit info (+0x4 damage, +0x10 reaction, +0x48 attacker category).
#[skyline::hook(offset = 0x633dc4, inline)]
unsafe extern "C" fn finish_zoom_on_zero_damage_launch(ctx: &mut skyline::hooks::InlineCtx) {
    let hit_info = ctx.registers[4].x() as *const u8;
    if *(hit_info.add(0x4) as *const f32) <= 0.0
    && *(hit_info.add(0x10) as *const f32) > 0.0
    && *hit_info.add(0x48) as i32 == *BATTLE_OBJECT_CATEGORY_FIGHTER {
        fighter_death_prediction(ctx.registers[22].x() as *mut Fighter, false, false, 0x50000000, hit_info);
    }
}

pub fn install() {
    unsafe {
        // Stubs the CHECK_FINISH_CAMERA driven death prediction (is_thrown = 1),
        // throws now request the finish zoom from their release damage instead.
        let _ = skyline::patching::Patch::in_text(0x6373a4).nop();

        // Stubs parry hitlag calculation
        let _ = skyline::patching::Patch::in_text(offsets::system::engine::SET_PARRY_HITLAG).nop();
        // Always use the shieldstun multiplier, even if it's less than 1.0
        let _ = skyline::patching::Patch::in_text(0x641c14).nop();
        let _ = skyline::patching::Patch::in_text(0x406f2c).nop();

        // Removes Phantom Hits
        let _ = skyline::patching::Patch::in_text(offsets::system::engine::PHANTOM_HIT_PATCH).data(0x14000012u32);

        // Removes the vanilla ledge trump check
        let _ = skyline::patching::Patch::in_text(offsets::system::engine::LEDGE_TRUMP_CHECK_PATCH).nop();
        let _ = skyline::patching::Patch::in_text(offsets::system::engine::REVERSE_TRUMP_LOGIC).nop();

        // Removes the forced change to HIT_STATUS_OFF during Final Smash
        let _ = skyline::patching::Patch::in_text(offsets::system::engine::FINAL_SMASH_HIT_STATUS_OFF_PATCH).nop();

        // The following disables the reversed stick values when autoturn runs
        let _ = skyline::patching::Patch::in_text(offsets::system::engine::AUTOTURN_REVERSE_STICK_PATCH_1).nop();
        let _ = skyline::patching::Patch::in_text(offsets::system::engine::AUTOTURN_REVERSE_STICK_PATCH_2).nop();
        let _ = skyline::patching::Patch::in_text(offsets::system::engine::AUTOTURN_REVERSE_STICK_PATCH_3).nop();
        let _ = skyline::patching::Patch::in_text(offsets::system::engine::AUTOTURN_REVERSE_STICK_PATCH_4).nop();

        // Disables Reverse Special Command calls
        let _ = skyline::patching::Patch::in_text(offsets::system::engine::REVERSE_SPECIAL_COMMAND_PATCH_1).nop();
        let _ = skyline::patching::Patch::in_text(offsets::system::engine::REVERSE_SPECIAL_COMMAND_PATCH_2).nop();
        let _ = skyline::patching::Patch::in_text(offsets::system::engine::REVERSE_SPECIAL_COMMAND_PATCH_3).nop();
        let _ = skyline::patching::Patch::in_text(offsets::system::engine::REVERSE_SPECIAL_COMMAND_PATCH_4).nop();

        // Removes the 3f delay on backdashing for Ryu/Ken/Terry/Kazuya
        let _ = skyline::patching::Patch::in_text(offsets::system::engine::BACKDASH_DELAY_PATCH).data(0x14000008u32);

        // Removes the ledge grab limit
        let _ = skyline::patching::Patch::in_text(offsets::system::engine::LEDGE_GRAB_LIMIT_PATCH_1).data(0x14000054u32);
        let _ = skyline::patching::Patch::in_text(offsets::system::engine::LEDGE_GRAB_LIMIT_PATCH_2).nop();
        let _ = skyline::patching::Patch::in_text(offsets::system::engine::LEDGE_GRAB_LIMIT_PATCH_3).nop();

        // Use fall speed for vertical launchers
        let accel = [
            offsets::system::engine::VERTICAL_LAUNCH_ACCEL_1,
            offsets::system::engine::VERTICAL_LAUNCH_ACCEL_2,
            offsets::system::engine::VERTICAL_LAUNCH_ACCEL_3
        ];
        for idx in 0..accel.len() {
            let _ = skyline::patching::Patch::in_text(accel[idx]).data(0xD28AFB21u32);
            let _ = skyline::patching::Patch::in_text(accel[idx] + 0x4).data(0xF2B43001u32);
            let offset = if idx == 1 {
                0xC
            }
            else {
                0x8
            };
            let _ = skyline::patching::Patch::in_text(accel[idx] + offset).data(0xF2C00161u32);
        }
        let speed = [
            offsets::system::engine::VERTICAL_LAUNCH_SPEED_1,
            offsets::system::engine::VERTICAL_LAUNCH_SPEED_2,
            offsets::system::engine::VERTICAL_LAUNCH_SPEED_3
        ];
        for idx in 0..speed.len() {
            let _ = skyline::patching::Patch::in_text(speed[idx]).data(0xD284DFC1u32);
            let _ = skyline::patching::Patch::in_text(speed[idx] + 0x4).data(0xF2BD8AC1u32);
            let _ = skyline::patching::Patch::in_text(speed[idx] + 0x8).data(0xF2C00241u32);
        }

        // Patches shield health recovery
        let _ = skyline::patching::Patch::in_text(offsets::system::engine::SHIELD_HEALTH_RECOVERY_CHECK_LESS_THAN_MAX).nop();
        let _ = skyline::patching::Patch::in_text(offsets::system::engine::SHIELD_HEALTH_RECOVERY_PATCH).data(0x1400001Au32);

        // Changes the >= check to > when reducing shield health to exactly 0.0
        let _ = skyline::patching::Patch::in_text(offsets::system::engine::SHIELD_HEALTH_ZERO_CHECK_PATCH).data(0x54000A4C_u32);

        // Replaces the clash rebound with a fixed amount of hitlag
        // Forces the rebound check to run no matter the situation kind
        let _ = skyline::patching::Patch::in_text(0x6279b8).data(0x14000041_u32);
        // Stubs the vanilla clash hitlag calculation
        let _ = skyline::patching::Patch::in_text(offsets::system::engine::CLASH_HITLAG_CALC_PATCH).nop();
        // Skips setting the rebound work values and changing to REBOUND_STOP
        let _ = skyline::patching::Patch::in_text(offsets::system::engine::CLASH_REBOUND_STATUS_PATCH).data(0x1400001C_u32);

        // Disables getting airdodge back on hit
        let _ = skyline::patching::Patch::in_text(offsets::system::engine::AIRDODGE_ON_HIT_PATCH).nop();

        // Allow 0 CPUs in Training Mode menu
        // Allow UI to decrement to 0
        let _ = skyline::patching::Patch::in_text(offsets::system::engine::TRAINING_CPU_COUNT_UI_DECREMENT_PATCH).data(0xb907fa7f_u32);
        // Change set-value handler clamp to 0
        let _ = skyline::patching::Patch::in_text(offsets::system::engine::TRAINING_CPU_COUNT_SET_VALUE_CLAMP_PATCH).data(0x7100011f_u32);
        // Fix clamp logic to clamp underflow to 0 instead of 1
        let _ = skyline::patching::Patch::in_text(offsets::system::engine::TRAINING_CPU_COUNT_CLAMP_UNDERFLOW_PATCH).data(0x1a9fa114_u32);

        skyline::install_hooks!(
            change_elec_hitlag_for_attacker,
            // autoturn_handler,
            set_parry_hitlag,
            set_clash_hitlag,
            clash_power_diff_check,
            clash_situation_mask,
            clash_losers_clear,
            reverse_trump_logic,
            force_reflect_full_lifetime,
            shield_break_lr_set,
            shield_set_facing_lr,
            shield_health_recovery_check_max,
            shield_health_recovery_check_less_than_max,
            fighter_global_per_frame,
            damage_level_hook,
            hitstun_gravity_1,
            hitstun_gravity_2,
            hitstun_gravity_3,
            hitstun_fall_speed_1,
            hitstun_fall_speed_2,
            hitstun_fall_speed_3,
            force_normal_hitstun_fallspeeds1,
            force_normal_hitstun_fallspeeds2,
            reset_combo_counter_check_1,
            reset_combo_counter_check_2,
            reset_combo_counter_check_3,
            reset_combo_counter_check_4,
            reset_combo_counter_hitstun_check,
            reset_combo_counter_hitstun_check_2,
            set_combo_counter_red1,
            set_combo_counter_red2,

            request_cutin_hook,
            finish_zoom_hitlag_handler,
            allow_finish_zoom_in_training,
            finish_zoom_on_throw_release,
            finish_zoom_on_zero_damage_launch
        );
    }
}
