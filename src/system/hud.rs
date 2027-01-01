use wubor_utils::offsets;

const UI_CHARA_LUCINA : u64 = 0xF93549E35;
const UI_CHARA_BRAVE : u64 = 0xE29E05D6A;

/// Picks which fighter-specific part a player's HUD uses (Cloud's limit gauge, Brave's SP window, etc)
/// from the fighter's ui_chara hash.
/// Yu shows his SP in Brave's SP window, so Lucina is passed off as Brave here.
#[skyline::hook(offset = offsets::system::hud::SELECT_FIGHTER_PART)]
unsafe extern "C" fn select_fighter_part(hud: u64, ui_chara: u64, copy_ui_chara: u64) {
    let ui_chara = if ui_chara & 0xFF_FFFF_FFFF == UI_CHARA_LUCINA {
        // The top byte marks the value as a hash, and the index hint in between is left empty so the entry is looked up by hash.
        0xC100_0000_0000_0000 | UI_CHARA_BRAVE
    }
    else {
        ui_chara
    };
    original!()(hud, ui_chara, copy_ui_chara)
}

pub fn install() {
    unsafe {
        // Lets the number in the SP window go past 100 (csel w8, w9, w8, lt -> mov w8, w9), for Yu's Awakening.
        let _ = skyline::patching::Patch::in_text(offsets::system::hud::SP_WINDOW_NUMBER_CAP_PATCH).data(0x2A0903E8u32);
    }

    skyline::install_hooks!(
        select_fighter_part
    );
}
