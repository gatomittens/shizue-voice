// Plugin de voz para Canela (agente "shizue") - VERSION 3.
//
// Cada cuadro mira el estado y el movimiento de Canela y reproduce la voz vc_shizue_* que
// corresponde. No reemplaza ningun script, asi que los efectos de sonido originales se conservan.
// Va junto con vc_shizue_c00.nus3bank y vc_shizue_c00.nus3audio (las voces de Ness renombradas).
use smash::app::enSEType;
use smash::app::lua_bind::*;
use smash::app::BattleObjectModuleAccessor;
use smash::lib::lua_const::*;
use smash::lua2cpp::L2CFighterCommon;
use smash::phx::Hash40;
use smashline::*;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};

// ----------------------------------------------------------------------------------------
// AJUSTES (lo unico que normalmente hay que tocar)
// ----------------------------------------------------------------------------------------

// Pon false si al probar ya oyes el dano y el KO SIN el plugin (entonces el juego los reproduce
// solo y el plugin los duplicaria). Con true, el plugin solo los reproduce si no suena ya una voz.
const VOCES_DE_ESTADO: bool = true;

// Por encima de esta altura, un KO cuenta como star KO (blast zone de arriba). Es una aproximacion.
const Y_ESTRELLA: f32 = 120.0;

// (movimiento, voz, cuadro del movimiento en que suena)
// Cada voz suena una sola vez por movimiento. Cambia la voz o el cuadro a tu gusto.
const MOVIMIENTOS: &[(&str, &str, f32)] = &[
    // Ataques normales
    ("attack_11", "vc_shizue_attack01", 2.0),
    ("attack_12", "vc_shizue_attack02", 2.0),
    ("attack_13", "vc_shizue_attack03", 2.0),
    ("attack_dash", "vc_shizue_attack04", 3.0),
    ("attack_s3_s", "vc_shizue_attack05", 3.0),
    ("attack_s3_hi", "vc_shizue_attack05", 3.0),
    ("attack_s3_lw", "vc_shizue_attack05", 3.0),
    ("attack_hi3", "vc_shizue_attack06", 3.0),
    ("attack_lw3", "vc_shizue_attack07", 3.0),
    // Aereos
    ("attack_air_n", "vc_shizue_attack02", 3.0),
    ("attack_air_f", "vc_shizue_attack03", 3.0),
    ("attack_air_b", "vc_shizue_attack04", 3.0),
    ("attack_air_hi", "vc_shizue_attack05", 3.0),
    ("attack_air_lw", "vc_shizue_attack06", 3.0),
    // Smashes (suenan al soltar la carga)
    ("attack_s4_s", "vc_shizue_attack06", 3.0),
    ("attack_s4_hi", "vc_shizue_attack06", 3.0),
    ("attack_s4_lw", "vc_shizue_attack06", 3.0),
    ("attack_hi4", "vc_shizue_attack07", 3.0),
    ("attack_lw4", "vc_shizue_attack05", 3.0),
    // Especiales
    ("special_n", "vc_shizue_001", 1.0),
    ("special_air_n", "vc_shizue_001", 1.0),
    ("special_s", "vc_shizue_002", 1.0),
    ("special_air_s", "vc_shizue_002", 1.0),
    ("special_hi", "vc_shizue_003", 1.0),
    ("special_air_hi", "vc_shizue_003", 1.0),
    ("special_lw", "vc_shizue_005", 1.0),
    ("special_air_lw", "vc_shizue_005", 1.0),
    // Burlas
    ("appeal_hi_r", "vc_shizue_appeal01", 1.0),
    ("appeal_hi_l", "vc_shizue_appeal01", 1.0),
    ("appeal_s_r", "vc_shizue_appeal02", 1.0),
    ("appeal_s_l", "vc_shizue_appeal02", 1.0),
    ("appeal_lw_r", "vc_shizue_appeal03", 1.0),
    ("appeal_lw_l", "vc_shizue_appeal03", 1.0),
    // Salto en el aire
    ("jump_aerial_f", "vc_shizue_jump01", 1.0),
    ("jump_aerial_b", "vc_shizue_jump01", 1.0),
];

// ----------------------------------------------------------------------------------------
// Estado por jugador (0 a 7): ultimo movimiento visto, su ultimo cuadro y si ya sono la voz.
// ----------------------------------------------------------------------------------------
const JUGADORES: usize = 8;
const CERO_U64: AtomicU64 = AtomicU64::new(0);
const CERO_U32: AtomicU32 = AtomicU32::new(0);
const FALSO: AtomicBool = AtomicBool::new(false);
static ULTIMO_MOV: [AtomicU64; JUGADORES] = [CERO_U64; JUGADORES];
static ULTIMO_CUADRO: [AtomicU32; JUGADORES] = [CERO_U32; JUGADORES];
static YA_SONO: [AtomicBool; JUGADORES] = [FALSO; JUGADORES];
static ALTERNAR: AtomicU32 = AtomicU32::new(0);

unsafe fn reproducir(boma: *mut BattleObjectModuleAccessor, voz: &str) {
    SoundModule::play_se(boma, Hash40::new(voz), true, false, false, false, enSEType(0));
}

fn alternar() -> bool {
    ALTERNAR.fetch_add(1, Ordering::Relaxed) % 2 == 0
}

// Voces ligadas a un cambio de estado. Solo actua en el primer cuadro del estado nuevo.
unsafe fn voz_de_estado(boma: *mut BattleObjectModuleAccessor) {
    if !StatusModule::is_changing(boma) {
        return;
    }
    let st = StatusModule::status_kind(boma);

    // Dano, salir volando y KO: si el juego ya esta reproduciendo una voz, no la duplica.
    if st == *FIGHTER_STATUS_KIND_DEAD
        || st == *FIGHTER_STATUS_KIND_DAMAGE
        || st == *FIGHTER_STATUS_KIND_DAMAGE_FLY
        || st == *FIGHTER_STATUS_KIND_DAMAGE_FLY_ROLL
    {
        if SoundModule::is_playing_voice(boma) {
            return;
        }
        if st == *FIGHTER_STATUS_KIND_DEAD {
            if PostureModule::pos_y(boma) > Y_ESTRELLA {
                reproducir(boma, "vc_shizue_damage_twinkle");
            } else {
                reproducir(boma, "vc_shizue_knockout");
            }
        } else if st == *FIGHTER_STATUS_KIND_DAMAGE {
            // damage01 de Ness esta vacio, asi que se usa damage02
            reproducir(boma, "vc_shizue_damage02");
        } else if alternar() {
            reproducir(boma, "vc_shizue_damagefly01");
        } else {
            reproducir(boma, "vc_shizue_damagefly02");
        }
        return;
    }

    if st == *FIGHTER_STATUS_KIND_CLIFF_CATCH {
        reproducir(boma, "vc_shizue_cliffcatch");
    } else if st == *FIGHTER_STATUS_KIND_OTTOTTO {
        reproducir(boma, "vc_shizue_ottotto");
    } else if st == *FIGHTER_STATUS_KIND_PASSIVE || st == *FIGHTER_STATUS_KIND_PASSIVE_FB {
        reproducir(boma, "vc_shizue_passive");
    } else if st == *FIGHTER_STATUS_KIND_SWIM_UP {
        reproducir(boma, "vc_shizue_swimup");
    } else if st == *FIGHTER_STATUS_KIND_FURAFURA {
        reproducir(boma, "vc_shizue_furafura");
    } else if st == *FIGHTER_STATUS_KIND_DAMAGE_SLEEP_START {
        reproducir(boma, "vc_shizue_furasleep");
    } else if st == *FIGHTER_STATUS_KIND_MISS_FOOT {
        if alternar() {
            reproducir(boma, "vc_shizue_missfoot01");
        } else {
            reproducir(boma, "vc_shizue_missfoot02");
        }
    } else if st == *FIGHTER_STATUS_KIND_FINAL {
        reproducir(boma, "vc_shizue_final01");
    }
}

// Voces ligadas a un movimiento (ataques, especiales, burlas, saltos).
unsafe fn voz_de_movimiento(boma: *mut BattleObjectModuleAccessor, id: usize) {
    let mk = MotionModule::motion_kind(boma);
    let cuadro = MotionModule::frame(boma);

    let mk_antes = ULTIMO_MOV[id].swap(mk, Ordering::Relaxed);
    let cuadro_antes = f32::from_bits(ULTIMO_CUADRO[id].swap(cuadro.to_bits(), Ordering::Relaxed));

    // Movimiento nuevo, o el mismo movimiento que volvio a empezar: puede sonar otra vez.
    if mk != mk_antes || cuadro < cuadro_antes {
        YA_SONO[id].store(false, Ordering::Relaxed);
    }
    if YA_SONO[id].load(Ordering::Relaxed) {
        return;
    }

    for (movimiento, voz, retraso) in MOVIMIENTOS {
        if Hash40::new(movimiento).hash == mk {
            if cuadro >= *retraso {
                reproducir(boma, voz);
                YA_SONO[id].store(true, Ordering::Relaxed);
            }
            break;
        }
    }
}

unsafe extern "C" fn voces_canela(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;
    let id = WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID) as usize % JUGADORES;

    if VOCES_DE_ESTADO {
        voz_de_estado(boma);
    }
    voz_de_movimiento(boma, id);
}

#[skyline::main(name = "canela_voz")]
pub fn main() {
    Agent::new("shizue").on_line(Main, voces_canela).install();
}
