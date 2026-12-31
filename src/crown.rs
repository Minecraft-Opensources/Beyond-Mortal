//! Mortal's Crown, the reward for Beyond Mortal: given once, announced to all, and it
//! wears a ring of gold light.
use std::collections::BTreeMap;
use std::sync::Mutex;

use mod_api::{ConfigPath, EquipmentSlot, ItemStack, PlayerRef, ServerHost, Tag, Text};

use crate::{anvil, fx};

const MARK: &str = "bm_crown";

/// One marker per player in the world's data, so the crown is given only once.
fn marker(uuid: u128) -> Option<ConfigPath> {
    ConfigPath::new(&format!("crown/{uuid:032x}")).ok()
}

fn item_text() -> String {
    format!(
        r#"{{id:"minecraft:netherite_helmet",count:1,components:{{"minecraft:item_name":{},"minecraft:lore":[{{text:"Worn by one who went Beyond Mortal",color:"gray",italic:false}}],"minecraft:custom_data":{{{MARK}:1b}},"minecraft:enchantment_glint_override":true}}}}"#,
        anvil::shimmer("Mortal's Crown", 0xfff27a, 0xff8a00)
    )
}

/// Gives the crown to a player who has earned it and not had it. With a full inventory
/// it waits and tries again.
pub fn reward(host: &mut dyn ServerHost, player: PlayerRef) {
    let uuid = player.uuid();
    let Some(file) = marker(uuid) else { return };
    if host.world_data_files().read(&file).is_ok() {
        return;
    }
    let Ok(Tag::Compound(nbt)) = mod_api::parse_snbt(&item_text()) else {
        return;
    };
    let Some(crown) = ItemStack::from_nbt(host, &nbt) else {
        return;
    };
    let used: Vec<u32> = player
        .inventory_slots(host)
        .unwrap_or_default()
        .into_iter()
        .map(|(slot, _)| slot)
        .collect();
    let Some(free) = (0..36).find(|slot| !used.contains(slot)) else {
        return;
    };
    // Marked first: a crown that cannot be recorded is not handed out again and again.
    if host.world_data_files().write(&file, b"given").is_err()
        || player.set_inventory_slot(host, free, Some(crown)).is_err()
    {
        return;
    }
    let name = player.name(host).unwrap_or_else(|| "A player".into());
    let line = format!("\u{2726} {name} has gone Beyond Mortal and wears the crown \u{2726}");
    for other in host.players().server_players() {
        let _ = other.tell(host, Text::literal(line.clone()));
    }
}

fn is_crown(stack: &ItemStack) -> bool {
    stack.components().is_some_and(|c| {
        matches!(c.as_nbt().get(&"minecraft:custom_data".into()),
            Some(Tag::Compound(data)) if data.get(&MARK.into()).is_some())
    })
}

const COLUMNS: usize = 5;
const ROWS: usize = 7;

/// What the wearer is doing, which shapes the cape.
#[derive(Clone, Copy, Default)]
pub struct Motion {
    /// Blocks moved per tick along the ground.
    pub speed: f64,
    /// Blocks moved per tick upward, negative when falling.
    pub rise: f64,
    pub sneaking: bool,
    pub gliding: bool,
}

/// The cape's points: a sheet from the shoulders that hangs when still, streams back when
/// moving, flares up when falling and lies flat behind a glider.
pub fn cape(feet: [f64; 3], yaw: f32, motion: Motion, time: f64) -> Vec<[f64; 3]> {
    let turn = f64::from(yaw).to_radians();
    let (ahead, side) = ([-turn.sin(), turn.cos()], [turn.cos(), turn.sin()]);
    let stream = if motion.gliding {
        1.0
    } else {
        (motion.speed / 0.3).clamp(0.0, 1.0)
    };
    let flare = (-motion.rise * 1.5).clamp(-0.3, 0.8);
    let shoulders = if motion.sneaking { 1.1 } else { 1.4 };
    let mut points = Vec::with_capacity(COLUMNS * ROWS);
    for row in 0..ROWS {
        let down = (row + 1) as f64 / ROWS as f64;
        let wave = (time * 5.0 - down * 3.0).sin() * (0.015 + 0.05 * stream) * down;
        let back = 0.28
            + down * (0.05 + 0.55 * stream + if motion.sneaking { 0.3 } else { 0.0 })
            + wave;
        let height = shoulders - down * 1.1 * (1.0 - 0.75 * stream) + down * flare;
        // A little wider toward the hem.
        let width = 0.42 + 0.18 * down;
        for column in 0..COLUMNS {
            let across = (column as f64 / (COLUMNS - 1) as f64 - 0.5) * width;
            points.push([
                feet[0] - ahead[0] * back + side[0] * across,
                feet[1] + height,
                feet[2] - ahead[1] * back + side[1] * across,
            ]);
        }
    }
    points
}

/// Where each wearer was last time, to tell how they are moving.
static LAST: Mutex<BTreeMap<u128, (u64, [f64; 3])>> = Mutex::new(BTreeMap::new());

/// The gold ring above the wearer's head and the red cape behind them.
pub fn aura(host: &mut dyn ServerHost, player: PlayerRef, tick: u64) {
    let me = player.entity();
    let worn = host
        .living(me)
        .and_then(|l| l.equipment(host, EquipmentSlot::Head))
        .is_some_and(|s| is_crown(&s));
    if !worn {
        return;
    }
    let (Some(feet), Some(eye), Some(level)) =
        (me.position(host), me.eye_position(host), me.level(host))
    else {
        return;
    };
    fx::ring(host, level, [eye[0], eye[1] + 0.55, eye[2]], tick);

    let before = LAST
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .insert(player.uuid(), (tick, feet));
    // A stale sample (just put on, or a teleport) reads as standing still.
    let (speed, rise) = before
        .filter(|(then, _)| tick.saturating_sub(*then) <= 6 && tick > *then)
        .map_or((0.0, 0.0), |(then, was)| {
            let ticks = (tick - then) as f64;
            let along = (feet[0] - was[0]).hypot(feet[2] - was[2]) / ticks;
            (along, (feet[1] - was[1]) / ticks)
        });
    let motion = Motion {
        speed: if speed > 2.0 { 0.0 } else { speed },
        rise: if rise.abs() > 4.0 { 0.0 } else { rise },
        sneaking: player.is_secondary_use_active(host) == Some(true),
        gliding: host.living(me).and_then(|l| l.is_gliding(host)) == Some(true),
    };
    let yaw = me.rotation(host).map_or(0.0, |r| r[0]);
    let points = cape(feet, yaw, motion, tick as f64 / 20.0);
    fx::cape(host, level, &points, COLUMNS, motion.speed > 0.05 || motion.gliding, tick);
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_cape_hangs_behind_and_streams_when_running() {
        use super::{Motion, cape};
        // Facing +z (yaw 0), so behind is -z.
        let still = cape([0.0; 3], 0.0, Motion::default(), 0.0);
        let running = cape([0.0; 3], 0.0, Motion { speed: 0.3, ..Motion::default() }, 0.0);
        assert!(still.iter().all(|p| p[2] < 0.0));
        let hem = still.len() - 1;
        assert!(running[hem][2] < still[hem][2] && running[hem][1] > still[hem][1]);
    }

    #[test]
    fn the_crown_is_a_valid_item() {
        assert!(mod_api::parse_snbt(&super::item_text()).is_ok());
    }
}
