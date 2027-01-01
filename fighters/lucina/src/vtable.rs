use super::*;

unsafe extern "C" fn lucina_on_death(_vtable: u64, fighter: &mut Fighter) {
    let module_accessor = fighter.battle_object.module_accessor;
    VarModule::off_flag(module_accessor, vars::yu::instance::flag::DISABLE_SPECIAL_N_S);
    VarModule::set_float(module_accessor, vars::yu::instance::float::SP_GAUGE_MAX, 100.0);
    VarModule::set_float(module_accessor, vars::yu::instance::float::SP_GAUGE, 0.0);
    if VarModule::is_flag(module_accessor, vars::yu::instance::flag::AWAKENING) {
        DamageModule::set_reaction_mul_4th(module_accessor, 1.0);
    }
    VarModule::off_flag(module_accessor, vars::yu::instance::flag::AWAKENING);
    VarModule::off_flag(module_accessor, vars::yu::instance::flag::SHADOW_FRENZY);
}

unsafe extern "C" fn lucina_on_situation_change2(_vtable: u64, fighter: &mut Fighter, log: u64) {
    if *(log as *const u8).add(0xc) == 2 {
        return;
    }
    let object = &mut fighter.battle_object;
    let module_accessor = (*object).module_accessor;
    VarModule::off_flag(module_accessor, vars::yu::instance::flag::DISABLE_SPECIAL_N_S);
}

unsafe extern "C" fn lucina_reset1(_vtable: u64, fighter: &mut Fighter) {
    let module_accessor = fighter.battle_object.module_accessor;
    WorkModule::on_flag(module_accessor, *FIGHTER_INSTANCE_WORK_ID_FLAG_CAN_SPECIAL_COMMAND);
    VarModule::set_float(module_accessor, vars::yu::instance::float::SP_GAUGE_MAX, 100.0);
    // The HUD puts its SP window back to 100 whenever the fighter is reset, like on a training mode reset.
    VarModule::set_int(module_accessor, vars::yu::instance::int::SP_HUD_SYNC_TIMER, 10);
    FGCModule::set_command_input_button(module_accessor, 0, 2);
    FGCModule::set_command_input_button(module_accessor, 1, 2);
    FGCModule::set_command_input_button(module_accessor, 2, 2);
    FGCModule::set_command_input_button(module_accessor, 3, 2);
    FGCModule::set_command_input_button(module_accessor, 8, 2);
    FGCModule::set_command_input_button(module_accessor, 9, 2);
    FGCModule::set_command_input_button(module_accessor, 10, 2);
    FGCModule::set_command_input_button(module_accessor, 11, 2);
}

unsafe extern "C" fn lucina_on_frame5(_vtable: u64, fighter: &mut Fighter) {
    let module_accessor = fighter.battle_object.module_accessor;
    let battle_object_slow = singletons::BattleObjectSlow() as *mut u8;

    if VarModule::get_float(module_accessor, vars::yu::instance::float::SP_GAUGE) <= 0.0 {
        VarModule::set_float(module_accessor, vars::yu::instance::float::SP_GAUGE, 0.0);
        VarModule::off_flag(module_accessor, vars::yu::instance::flag::SHADOW_FRENZY);
    }

    if !helper::shadow_id(module_accessor) {
        if DamageModule::damage(module_accessor, 0) >= vl::param_private::awakening_activation_damage {
            if !VarModule::is_flag(module_accessor, vars::yu::instance::flag::AWAKENING)
            && StatusModule::situation_kind(module_accessor) == *SITUATION_KIND_GROUND
            && !MiscModule::is_damage_check(module_accessor, false) {
                VarModule::set_float(module_accessor, vars::yu::instance::float::SP_GAUGE_MAX, vl::param_private::awakening_sp_max);
                FGCModule::update_meter(module_accessor, vl::param_private::awakening_sp_gain, vl::param_private::awakening_sp_max, vars::yu::instance::float::SP_GAUGE);
                VarModule::on_flag(module_accessor, vars::yu::instance::flag::AWAKENING);
                DamageModule::set_reaction_mul_4th(module_accessor, vl::param_private::awakening_damage_mul);
                MotionAnimcmdModule::call_script_single(
                    module_accessor,
                    *FIGHTER_ANIMCMD_GAME,
                    Hash40::new("game_awakening"),
                    -1
                );
            }
        }
    }
    else {
        let eff = VarModule::get_int(module_accessor, vars::yu::instance::int::SHADOW_EFF_ID) as u32;
        if !EffectModule::is_exist_effect(module_accessor, eff) {
            EffectModule::req_follow(
                module_accessor,
                Hash40::new("sys_aura_light"),
                Hash40::new("hip"),
                &vars::ZERO_VECTOR,
                &vars::ZERO_VECTOR,
                4.0,
                false,
                0,
                0,
                0,
                0,
                0,
                false,
                false
            );
            let eff = EffectModule::get_last_handle(module_accessor) as u32;
            EffectModule::set_rgb(module_accessor, eff, 0.0, 0.0, 1.0);
            EffectModule::set_rate(module_accessor, eff, 0.3);
            VarModule::set_int(module_accessor, vars::yu::instance::int::SHADOW_EFF_ID, eff as i32);
        }
        DamageModule::set_reaction_mul_4th(module_accessor, vl::param_private::shadow_type_damage_mul);
        if VarModule::is_flag(module_accessor, vars::yu::instance::flag::SHADOW_FRENZY) {
            let amount = vl::param_private::shadow_frenzy_sp_drain;
            VarModule::sub_float(module_accessor, vars::yu::instance::float::SP_GAUGE, amount);
        }
    }

    let mut instant = false;
    if (*battle_object_slow.add(0x8) == 0 || *(battle_object_slow as *const u32) == 0)
    && !StopModule::is_stop(module_accessor) && !SlowModule::is_skip(module_accessor) {
        VarModule::countdown_int(module_accessor, vars::yu::instance::int::SP_GAIN_PENALTY, 0);
        if VarModule::get_int(module_accessor, vars::yu::instance::int::SP_HUD_SYNC_TIMER) > 0 {
            VarModule::dec_int(module_accessor, vars::yu::instance::int::SP_HUD_SYNC_TIMER);
            instant = true;
        }
    }
    helper::sp_hud_update(module_accessor, instant);
}

unsafe extern "C" fn lucina_on_attack(vtable: u64, fighter: &mut Fighter, log: u64, damage: f32) {
    let module_accessor = fighter.battle_object.module_accessor;
    let collision_log = log as *mut CollisionLogScuffed;
    if fighter.battle_object.kind == *FIGHTER_KIND_LUCINA as u32 {
        let collision_kind = (*collision_log).collision_kind;
        if [1, 2].contains(&collision_kind) {
            let mul = if collision_kind == 2 {
                0.1
            }
            else {
                1.0
            };
            helper::add_sp(module_accessor, damage * mul);
        }
        if StatusModule::status_kind(module_accessor) == *FIGHTER_STATUS_KIND_SPECIAL_LW {
            let opponent_object = MiscModule::get_battle_object_from_id((*collision_log).opponent_object_id);
            let opponent_module_accessor = (*opponent_object).module_accessor;
            helper::handle_slow(module_accessor, opponent_module_accessor);
        }
    }
    let ptr = get_original_fighter_vtable(*FIGHTER_KIND_LUCINA, FighterVtableSlot::OnAttack);
    let marth_lucina_on_attack: unsafe extern "C" fn(u64, &mut Fighter, u64) = std::mem::transmute(ptr);
    marth_lucina_on_attack(vtable, fighter, log);
}

unsafe extern "C" fn lucina_on_status_change2(_vtable: u64, fighter: &mut Fighter) {
    let module_accessor = fighter.battle_object.module_accessor;
    let status = StatusModule::status_kind(module_accessor);
    let force_reset;
    let command_kind;
    if [
        *FIGHTER_STATUS_KIND_SPECIAL_N,
        *FIGHTER_STATUS_KIND_SPECIAL_S,
        *FIGHTER_STATUS_KIND_SPECIAL_HI,
        *FIGHTER_STATUS_KIND_SPECIAL_LW,
        *FIGHTER_STATUS_KIND_FINAL,
        *FIGHTER_RYU_STATUS_KIND_FINAL2
    ].contains(&status) {
        force_reset = true;
        command_kind = -1;
    }
    else if status == vars::yu::status::SPECIAL_N_COMMAND {
        force_reset = false;
        command_kind = 0;
    }
    else if status == vars::yu::status::SPECIAL_S_COMMAND {
        force_reset = false;
        command_kind = 2;
    }
    else if status == vars::yu::status::SPECIAL_HI_COMMAND {
        force_reset = false;
        command_kind = 3;
    }
    else {
        force_reset = true;
        command_kind = -1;
    }

    let lr = PostureModule::lr(module_accessor);

    if command_kind < 0 {
        if !force_reset {
            return;
        }
    }
    else {
        let special_command_lr = ControlModule::get_special_command_lr(module_accessor, command_kind);
        if special_command_lr != 0.0 && special_command_lr != lr {
            PostureModule::set_lr(module_accessor, special_command_lr);
            PostureModule::update_rot_y_lr(module_accessor);
        }
    }

    // CommandModule::reset_special_command(module_accessor, false);
}

pub fn install() {
    replace_fighter_vtable(
        *FIGHTER_KIND_LUCINA,
        FighterVtableSlot::OnDeath,
        lucina_on_death as *const () as _
    );
    replace_fighter_vtable(
        *FIGHTER_KIND_LUCINA,
        FighterVtableSlot::OnSituationChange2,
        lucina_on_situation_change2 as *const () as _
    );
    replace_fighter_vtable(
        *FIGHTER_KIND_LUCINA,
        FighterVtableSlot::Reset1,
        lucina_reset1 as *const () as _
    );
    replace_fighter_vtable(
        *FIGHTER_KIND_LUCINA,
        FighterVtableSlot::OnFrame5,
        lucina_on_frame5 as *const () as _
    );
    replace_fighter_vtable(
        *FIGHTER_KIND_LUCINA,
        FighterVtableSlot::OnAttack,
        lucina_on_attack as *const () as _
    );
    replace_fighter_vtable(
        *FIGHTER_KIND_LUCINA,
        FighterVtableSlot::OnStatusChange2,
        lucina_on_status_change2 as *const () as _
    );
}
