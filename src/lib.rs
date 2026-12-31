//! Beyond Mortal: server-side enchantments. See brief.md for the agreed list.
mod anvil;
mod awards;
mod bow;
mod combat;
mod fx;
mod mining;
mod search;
mod util;

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard};

use mod_api::{
    self, Hooks, AnvilUpdateEvent, AttackEntityEvent, BlockDropsEvent, BreakBlockEvent, EquipmentSlot,
    Flow, HostSide, ItemStack, LevelHost, LevelRandomHost, LivingDamagePostEvent,
    LivingDropsEvent, LivingIncomingDamageEvent, PlayerRespawnedEvent, ProjectileImpactEvent,
    ProjectileLaunchEvent, AnvilCraftPostEvent, LivingDeathEvent, Registrar, RegistrationContext, ServerHost, ServerTickEvent, ServerTickPhase, SoundSource,
};

const BLINK_COOLDOWN: u64 = 100;

/// World effects asked by hooks that cannot write, done on the next tick.
enum Later {
    Heal(u32, f32),
    Shockwave(u32, u32),
    /// An effect on an entity, by id.
    Fx(u32, &'static str),
    /// An effect on a player, or at a block they broke.
    PlayerFx(u128, &'static str, Option<[f64; 3]>),
}

#[derive(Default)]
struct State {
    tick: u64,
    attacks: HashMap<i32, combat::Attack>,
    armor: combat::Armor,
    arrows: HashMap<u32, bow::Shot>,
    blink_ready: HashMap<u128, u64>,
    later: Vec<Later>,
    soulbound: HashMap<u128, Vec<ItemStack>>,
    smelting: mining::Smelting,
    seed: u64,
}

impl State {
    /// xorshift: good enough for drop and dodge chances.
    fn roll(&mut self) -> f32 {
        let mut x = self.seed ^ self.tick.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.seed = x;
        (x >> 40) as f32 / (1u64 << 24) as f32
    }
}

#[derive(Default)]
struct Mod {
    /// Our own breaks come through `break_block` too.
    busy: AtomicBool,
    state: Mutex<State>,
}

impl Mod {
    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn each_player(&self, host: &mut dyn ServerHost, tick: u64) {
        let mut armor = combat::Armor::default();
        for player in host.players().server_players() {
            let id = player.entity().id();
            armor.note(host, player, id as i32);
            if tick.is_multiple_of(100) {
                awards::check(host, player);
            }

            let wings = util::worn_level(host, player, EquipmentSlot::Chest, "comet_wings");
            if wings > 0
                && tick.is_multiple_of(10)
                && host.living(player.entity()).and_then(|l| l.is_gliding(host)) == Some(true)
                && let Some(v) = player.entity().velocity(host)
            {
                let speed = bow::distance(v, [0.0; 3]);
                // A push along the flight, up to a top speed per level.
                if speed > 0.1 && speed < 1.2 + 0.3 * f64::from(wings) {
                    player.entity().push(host, v.map(|c| c / speed * 0.15));
                    fx::on(host, id, "comet_wings");
                }
            }
        }
        self.state().armor = armor;
    }

    fn run_later(&self, host: &mut dyn ServerHost) {
        let later = std::mem::take(&mut self.state().later);
        for job in later {
            match job {
                Later::Heal(id, amount) => {
                    if let Some(living) = host.entity(id).and_then(|e| host.living(e))
                        && living.health(host) < living.max_health(host)
                    {
                        living.heal(host, amount);
                        fx::on(host, id, "bloodthirst");
                    }
                }
                Later::Shockwave(id, level) => shockwave(host, id, level),
                Later::Fx(id, name) => fx::on(host, id, name),
                Later::PlayerFx(uuid, name, at) => {
                    let Some(player) = host.player(uuid) else {
                        continue;
                    };
                    match (at, player.level(host)) {
                        (Some(at), Some(level)) => fx::play(host, level, at, name),
                        _ => fx::on(host, player.entity().id(), name),
                    }
                }
            }
        }
    }

    fn arrows(&self, host: &mut dyn ServerHost) {
        let arrows: Vec<(u32, bow::Shot)> =
            self.state().arrows.iter().map(|(k, v)| (*k, *v)).collect();
        for (id, shot) in arrows {
            let Some(arrow) = host.entity(id) else {
                self.state().arrows.remove(&id);
                continue;
            };
            if shot.seeker {
                seek(host, arrow);
            }
        }
    }
}

/// Curves an arrow toward the nearest mob within 8 blocks.
fn seek(host: &mut dyn ServerHost, arrow: mod_api::EntityRef) {
    let (Some(at), Some(velocity), Some(level)) =
        (arrow.position(host), arrow.velocity(host), arrow.level(host))
    else {
        return;
    };
    let nearby = level
        .entities_in(host, at.map(|c| c - 8.0), at.map(|c| c + 8.0))
        .unwrap_or_default();
    let target = nearby
        .into_iter()
        // Mobs only: something alive that is not a player.
        .filter(|e| host.living(*e).is_some_and(|l| l.health(host).is_some_and(|h| h > 0.0) && l.player(host).is_none()))
        .filter_map(|e| e.position(host).map(|p| [p[0], p[1] + 0.8, p[2]]))
        .min_by(|a, b| bow::distance(at, *a).total_cmp(&bow::distance(at, *b)));
    if let Some(target) = target {
        arrow.set_velocity(host, bow::steer(velocity, at, target));
        fx::particles(host, level, at, "seekers_eye");
    }
}

/// Meteor Crash: hurt and throw back everything around the landing.
fn shockwave(host: &mut dyn ServerHost, id: u32, level: u32) {
    let Some(me) = host.entity(id) else { return };
    let (Some(at), Some(world)) = (me.position(host), me.level(host)) else {
        return;
    };
    let radius = 2.0 + f64::from(level);
    let nearby = world
        .entities_in(host, at.map(|c| c - radius), at.map(|c| c + radius))
        .unwrap_or_default();
    for other in nearby {
        if other.id() == id || host.living(other).is_none() {
            continue;
        }
        if let Some(p) = other.position(host) {
            let away = bow::distance(at, p).max(0.5);
            other.hurt(
                host,
                "minecraft:player_attack",
                2.0 + 2.0 * level as f32,
                Some(me),
                Some(me),
            );
            other.push(
                host,
                [(p[0] - at[0]) / away * 0.8, 0.5, (p[2] - at[2]) / away * 0.8],
            );
        }
    }
    fx::play(host, world, at, "meteor_crash");
    // A ring of dust out to the edge of the shockwave.
    for step in 0..16 {
        let angle = f64::from(step) * std::f64::consts::TAU / 16.0;
        let edge = [at[0] + radius * angle.cos(), at[1] + 0.2, at[2] + radius * angle.sin()];
        fx::particles(host, world, edge, "meteor_crash");
    }
}

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        fx::register(r);
    }

    fn break_block(&self, host: &mut dyn ServerHost, event: &mut BreakBlockEvent<'_>) -> Flow {
        if self.busy.swap(true, Ordering::Relaxed) {
            return Flow::Continue;
        }
        let empty = self.state().smelting.is_empty();
        if empty {
            let smelting = mining::smelting(host);
            self.state().smelting = smelting;
        }
        let flow = match host.acting_player() {
            Some(player) => mining::break_block(host, player, event),
            None => Flow::Continue,
        };
        self.busy.store(false, Ordering::Relaxed);
        flow
    }

    fn block_drops(&self, _: &dyn LevelHost, event: &mut BlockDropsEvent<'_>) -> Flow {
        let mut state = self.state();
        let smelted = mining::forge(&state.smelting, event);
        if let Some(player) = event.breaker {
            let at = [event.pos.x, event.pos.y, event.pos.z].map(|c| f64::from(c) + 0.5);
            if smelted {
                state.later.push(Later::PlayerFx(player, "dragons_breath_forge", Some(at)));
            }
            if event.experience > 0
                && event.tool.is_some_and(|t| util::level(t, "sages_insight") > 0)
            {
                state.later.push(Later::PlayerFx(player, "sages_insight", Some(at)));
            }
        }
        Flow::Continue
    }

    fn attack_entity(&self, host: &mut dyn ServerHost, event: &mut AttackEntityEvent<'_>) -> Flow {
        if let Some(player) = host.acting_player()
            && let Some(attack) = combat::prepare(host, player, event.entity)
        {
            self.state()
                .attacks
                .insert(player.entity().id() as i32, attack);
        }
        Flow::Continue
    }

    fn living_incoming_damage(
        &self,
        _: &mut dyn LevelRandomHost,
        event: &mut LivingIncomingDamageEvent<'_>,
    ) -> Flow {
        let mut state = self.state();
        if let Some(&level) = state.armor.phantom.get(&event.entity)
            && state.roll() < 0.05 * level as f32
        {
            if let Ok(id) = u32::try_from(event.entity) {
                state.later.push(Later::Fx(id, "phantom_step"));
            }
            return Flow::Cancel;
        }
        if event.source.damage_type == "minecraft:fall"
            && let Some(&level) = state.armor.meteor.get(&event.entity)
            && let Ok(id) = u32::try_from(event.entity)
        {
            state.later.push(Later::Shockwave(id, level));
        }

        let mut bonus = 0.0;
        if event.source.causing == event.source.direct
            && let Some(attack) = state.attacks.get(&event.source.direct)
            && attack.victim == event.entity
        {
            bonus = attack.bonus;
        }
        if let Ok(arrow) = u32::try_from(event.source.direct)
            && let Some(shot) = state.arrows.get(&arrow)
        {
            let range = bow::distance(shot.from, event.victim.position);
            bonus = bow::deadeye_bonus(shot.deadeye, range);
            if bonus > 0.0
                && let Ok(victim) = u32::try_from(event.entity)
            {
                state.later.push(Later::Fx(victim, "deadeye"));
            }
        }
        if bonus > 0.0 {
            let amount = event.container.new_damage() * (1.0 + bonus);
            event.container.set_new_damage(amount);
        }
        Flow::Continue
    }

    fn living_damage_post(&self, _: &mut dyn LevelRandomHost, event: &mut LivingDamagePostEvent<'_>) {
        let mut state = self.state();
        if event.source.causing != event.source.direct {
            return;
        }
        if let Some(attack) = state.attacks.get(&event.source.direct).copied()
            && attack.victim == event.entity
            && attack.lifesteal > 0
            && let Ok(id) = u32::try_from(event.source.direct)
        {
            // Half a heart per level.
            state.later.push(Later::Heal(id, attack.lifesteal as f32));
        }
    }

    fn living_drops(&self, host: &mut dyn ServerHost, event: &mut LivingDropsEvent<'_>) -> Flow {
        let dead = u32::try_from(event.entity)
            .ok()
            .and_then(|id| host.entity(id))
            .and_then(|e| host.living(e)?.player(host));
        if let Some(player) = dead {
            let mut kept = Vec::new();
            event.drops.retain(|drop| {
                let bound = util::level(&drop.stack, "soulbound") > 0;
                if bound {
                    kept.push(drop.stack.clone());
                }
                !bound
            });
            if !kept.is_empty() {
                self.state()
                    .soulbound
                    .entry(player.uuid())
                    .or_default()
                    .extend(kept);
            }
        } else {
            let roll = self.state().roll();
            combat::headhunter(host, event, roll);
        }
        Flow::Continue
    }

    fn player_respawned(&self, host: &mut dyn ServerHost, event: &mut PlayerRespawnedEvent<'_>) {
        let Some(kept) = self.state().soulbound.remove(&event.player) else {
            return;
        };
        let Some(player) = host.player(event.player) else {
            return;
        };
        let used: HashSet<u32> = player
            .inventory_slots(host)
            .unwrap_or_default()
            .into_iter()
            .map(|(slot, _)| slot)
            .collect();
        let free = (0..36).filter(|slot| !used.contains(slot));
        for (slot, stack) in free.zip(kept) {
            let _ = player.set_inventory_slot(host, slot, Some(stack));
        }
        self.state()
            .later
            .push(Later::PlayerFx(event.player, "soulbound", None));
    }

    fn projectile_launch(&self, host: &mut dyn ServerHost, event: &mut ProjectileLaunchEvent<'_>) {
        let Some(shooter) = event.player.and_then(|uuid| host.player(uuid)) else {
            return;
        };
        if let Some(shot) = bow::shot(host, shooter) {
            if shot.storm {
                fx::on(host, shooter.entity().id(), "arrow_storm");
            }
            self.state().arrows.insert(event.entity, shot);
        }
    }

    fn hears_projectile_impacts(&self, _: &dyn mod_api::Host, event: &mut mod_api::HearsProjectileImpactsEvent) {
        if !self.state().arrows.is_empty() {
            event.hears = true;
        }
    }

    fn projectile_impact(
        &self,
        host: &mut dyn ServerHost,
        event: &mut ProjectileImpactEvent<'_>,
    ) -> Flow {
        let Some(shot) = self.state().arrows.get(&event.projectile).copied() else {
            return Flow::Continue;
        };
        // A hit on an entity is still dealt after this, so the arrow is kept for Deadeye.
        if event.entity.is_none() {
            self.state().arrows.remove(&event.projectile);
        }
        let Some(arrow) = host.entity(event.projectile) else {
            return Flow::Continue;
        };
        let Some(level) = arrow.level(host) else {
            return Flow::Continue;
        };
        if shot.starburst {
            let _ = level.explode(
                host,
                None,
                event.at,
                2.0,
                false,
                mod_api::ExplosionInteraction::None,
                Default::default(),
            );
            fx::play(host, level, event.at, "starburst");
        }
        if shot.blink
            && let Some(player) = host.player(shot.shooter)
        {
            let now = self.state().tick;
            let ready = self.state().blink_ready.get(&shot.shooter).copied();
            if ready.is_none_or(|at| now >= at) && player.entity().teleport_to(host, event.at, None)
            {
                self.state()
                    .blink_ready
                    .insert(shot.shooter, now + BLINK_COOLDOWN);
                fx::play(host, level, event.at, "blink_shot");
            }
        }
        Flow::Continue
    }

    fn server_tick(&self, host: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        if !matches!(event.phase, ServerTickPhase::ServerTickStart { .. }) {
            return;
        }
        let tick = {
            let mut state = self.state();
            state.tick += 1;
            // Attacks are dealt the moment they are made; drop the old notes.
            state.attacks.clear();
            state.tick
        };
        self.run_later(host);
        self.each_player(host, tick);
        self.arrows(host);
    }

    fn living_death(&self, host: &mut dyn ServerHost, event: &mut LivingDeathEvent<'_>) -> Flow {
        if event
            .weapon
            .is_some_and(|w| util::level(w, "sages_insight") > 0)
        {
            fx::on(host, event.entity, "sages_insight");
        }
        Flow::Continue
    }

    fn anvil_craft_post(&self, host: &mut dyn ServerHost, event: &mut AnvilCraftPostEvent<'_>) {
        let used = event.craft.right.as_ref().and_then(anvil::core);
        if used.is_some()
            && let Some(player) = host.player(event.player)
            && let Some(level) = player.level(host)
        {
            let at = event.pos.map(|c| f64::from(c) + 0.5);
            fx::play(host, level, [at[0], at[1] + 0.8, at[2]], "core");
            fx::play(host, level, [at[0], at[1] + 0.8, at[2]], "core_glow");
        }
    }

    fn anvil_update(&self, _: HostSide, event: &mut AnvilUpdateEvent<'_>) -> Flow {
        anvil::update(event);
        Flow::Continue
    }
}
