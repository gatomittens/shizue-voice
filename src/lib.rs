// Plugin de voz para Canela (agente "shizue") - VERSION 2.
use smash::app::lua_bind::*;
use smash::app::enSEType;
use smash::lib::lua_const::*;
use smash::lua2cpp::L2CFighterCommon;
use smash::phx::Hash40;
use smashline::*;

// Por encima de esta altura, un KO cuenta como star KO (blast zone de arriba).
const Y_ESTRELLA: f32 = 120.0;

// (nombre del movimiento, voz que suena al empezar)
const MOVIMIENTOS: &[(&str, &str)] = &[
    ("attack_11", "vc_shizue_attack01"),
    ("attack_12", "vc_shizue_attack02"),
    ("attack_13", "vc_shizue_attack03"),
    ("attack_dash", "vc_shizue_attack04"),
    ("attack_s3_s", "vc_shizue_attack05"),
    ("attack_hi3", "vc_shizue_attack06"),
    ("attack_lw3", "vc_shizue_attack07"),
    ("attack_air_n", "vc_shizue_attack02"),
    ("attack_air_f", "vc_shizue_attack03"),
    ("attack_air_b", "vc_shizue_attack04"),
    ("attack_air_hi", "vc_shizue_attack05"),
    ("attack_air_lw", "vc_shizue_attack06"),
    ("attack_s4_s", "vc_shizue_attack06"),
    ("attack_hi4", "vc_shizue_attack07"),
    ("attack_lw4", "vc_shizue_attack05"),
    ("special_n", "vc_shizue_001"),
    ("special_air_n", "vc_shizue_001"),
    ("special_s", "vc_shizue_002"),
    ("special_air_s", "vc_shizue_002"),
    ("special_hi", "vc_shizue_003"),
    ("special_air_hi", "vc_shizue_003"),
    ("special_lw", "vc_shizue_005"),
    ("special_air_lw", "vc_shizue_005"),
    ("appeal_hi_r", "vc_shizue_appeal01"),
    ("appeal_hi_l", "vc_shizue_appeal01"),
    ("appeal_s_r", "vc_shizue_appeal02"),
    ("appeal_s_l", "vc_shizue_appeal02"),
    ("appeal_lw_r", "vc_shizue_appeal03"),
    ("appeal_lw_l", "vc_shizue_appeal03"),
    ("jump_aerial_f", "vc_shizue_jump01"),
    ("jump_aerial_b", "vc_shizue_jump01"),
    ("cliff_catch", "vc_shizue_cliffcatch"),
];

unsafe fn reproducir(boma: *mut smash::app::BattleObjectModuleAccessor, voz: &str) {
    SoundModule::play_se(boma, Hash40::new(voz), true, false, false, false, enSEType(0));
}

unsafe extern "C" fn voces_canela(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;

    // 1) Cambios de estado: dano, salir volando, KO y star KO.
    if StatusModule::is_changing(boma) {
        let st = StatusModule::status_kind(boma);
        if st == *FIGHTER_STATUS_KIND_DEAD {
            if PostureModule::pos_y(boma) > Y_ESTRELLA {
                reproducir(boma, "vc_shizue_damage_twinkle");
            } else {
                reproducir(boma, "vc_shizue_knockout");
            }
            return;
        } else if st == *FIGHTER_STATUS_KIND_DAMAGE_FLY || st == *FIGHTER_STATUS_KIND_DAMAGE_FLY_ROLL {
            reproducir(boma, "vc_shizue_damagefly01");
            return;
        } else if st == *FIGHTER_STATUS_KIND_DAMAGE {
            reproducir(boma, "vc_shizue_damage02");
            return;
        }
    }

    // 2) Movimientos: la voz suena en el primer cuadro del movimiento.
    if MotionModule::frame(boma) < 1.0 {
        let mk = MotionModule::motion_kind(boma);
        for (movimiento, voz) in MOVIMIENTOS {
            if Hash40::new(movimiento).hash == mk {
                reproducir(boma, voz);
                break;
            }
        }
    }
}

#[skyline::main(name = "canela_voz")]
pub fn main() {
    Agent::new("shizue")
        .on_line(Main, voces_canela)
        .install();
}
