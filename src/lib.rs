//! Beyond Mortal: server-side enchantments. See brief.md for the agreed list.
mod admin;
mod anvil;
mod awards;
mod bow;
mod combat;
mod config;
mod crown;
mod fx;
mod gear;
mod gui;
mod guide;
mod mining;
mod search;
mod soulbound;
mod util;

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard};

use mod_api::{
    self, ActiveEffect, LightLayer, PlayerRef, Hooks, AnvilUpdateEvent, AttackEntityEvent, BlockDropsEvent, BreakBlockEvent, EquipmentSlot,
    Flow, HostSide, LevelHost, LevelRandomHost, LivingExperienceDropEvent, LivingJumpEvent, LoopContext,
    LivingDropsEvent, LivingIncomingDamageEvent, PlayerRespawnedEvent, ProjectileImpactEvent,
    Identifier, ProjectileLaunchEvent, AnvilCraftPostEvent, LivingDeathEvent, Registrar, RegistrationContext, ServerHost, ServerTickEvent, ServerTickPhase, Command, MenuClickedEvent, GetEnchantmentLevelEvent,
    MobCategory, RegisterCommandsEvent, RunModCommandEvent, ItemFishedEvent, LivingShieldBlockEvent, PlayerFishEvent, PlayerInputEvent,
};

/// World effects asked by hooks that cannot write, done on the next tick.
enum Later {
    Heal(u32, f32),
    Shockwave(u32, u32),
    Lightning(u32),
    /// Blocker, attacker, bulwark level, retaliation level.
    ShieldBlock(u32, u32, u32, u32),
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
    loaded: bool,
    /// Maelstrom by player entity: level and the tick it was last in hand. Horizon tells of
    /// no launch for a thrown trident, so the level is remembered from just before.
    maelstrom: HashMap<u32, (u32, u64)>,
    /// Players whose jump key is down, and those who used their mid-air jump.
    jump_held: HashSet<u128>,
    jumped: HashSet<u128>,
    /// The tick each airborne player left the ground.
    airborne: HashMap<u128, u64>,
    /// Open settings menus by player.
    menus: HashMap<u128, admin::Open>,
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
            let gear_now = util::Worn::read(host, player);
            armor.note(host, &gear_now, id as i32);
            worn(host, player, &gear_now, tick);
            gear::tick(host, player, &gear_now, tick);
            let storm = gear_now.in_hands(host, "trident", "maelstrom");
            if storm > 0 {
                self.state()
                    .maelstrom
                    .insert(player.entity().id(), (storm, tick));
            }
            {
                let grounded = player.entity().on_ground(host) == Some(true);
                let mut state = self.state();
                if grounded {
                    state.jumped.remove(&player.uuid());
                    state.airborne.remove(&player.uuid());
                } else {
                    state.airborne.entry(player.uuid()).or_insert(tick);
                }
            }
            if tick.is_multiple_of(100) {
                awards::check(host, player);
            }

            let wings = util::of(gear_now.chest.as_ref(), "comet_wings");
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
        let mut state = self.state();
        state.armor = armor;
        // A thrown trident lands well within ten seconds.
        state.maelstrom.retain(|_, (_, seen)| tick.saturating_sub(*seen) < 200);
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
                Later::ShieldBlock(blocker, attacker, bulwark, retaliation) => {
                    gear::shield_block(host, blocker, attacker, bulwark, retaliation);
                }
                Later::Lightning(id) => {
                    let Some(victim) = host.entity(id) else {
                        continue;
                    };
                    if let (Some(at), Some(level)) = (victim.position(host), victim.level(host)) {
                        level.strike_lightning(host, at, false);
                        fx::play(host, level, at, "skyfall");
                    }
                }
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

    fn arrows(&self, host: &mut dyn ServerHost, tick: u64) {
        // Only homing arrows need work every tick; the rest are checked once a second
        // to forget the ones that are gone.
        let sweep = tick.is_multiple_of(20);
        let arrows: Vec<(u32, bow::Shot)> = self
            .state()
            .arrows
            .iter()
            .filter(|(_, shot)| sweep || shot.seeker)
            .map(|(k, v)| (*k, *v))
            .collect();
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

fn hostile(host: &dyn ServerHost, entity: mod_api::EntityRef) -> bool {
    entity
        .kind(host)
        .and_then(|kind| kind.category(host))
        == Some(MobCategory::Monster)
}

/// A potion effect held while an item is worn; 15s keeps night vision from flashing.
fn hold_effect(host: &mut dyn ServerHost, player: PlayerRef, effect: &str) {
    let Some(key) = host.effect_key(effect) else {
        return;
    };
    if let Some(living) = host.living(player.entity()) {
        living.add_effect(host, &ActiveEffect::new(key, 300, 0, false, false, true));
    }
}

/// What worn enchantments do as time passes.
fn worn(host: &mut dyn ServerHost, player: PlayerRef, gear: &util::Worn, tick: u64) {
    let me = player.entity();
    let id = me.id();
    if tick.is_multiple_of(3) {
        crown::aura(host, player, gear.head.as_ref(), tick);
    }
    if tick.is_multiple_of(10) {
        awards::battle_axe(host, player, gear.main.as_ref());
        let haste = util::of(gear.main.as_ref(), "haste");
        if haste > 0
            && let Some(key) = host.effect_key("minecraft:haste")
            && let Some(living) = host.living(me)
        {
            // Short, so it ends soon after the tool is put away.
            let amplifier = haste.min(3) as i32 - 1;
            living.add_effect(host, &ActiveEffect::new(key, 25, amplifier, false, false, true));
        }
        if util::of(gear.head.as_ref(), "owl_sight") > 0 {
            hold_effect(host, player, "minecraft:night_vision");
            let dark = me.position(host).zip(me.level(host)).is_some_and(|(p, level)| {
                let block = p.map(|c| c.floor() as i32);
                level.brightness(host, LightLayer::Block, block).is_some_and(|l| l < 5)
            });
            if dark && tick.is_multiple_of(40) {
                fx::on(host, id, "owl_sight");
            }
        }
        if util::of(gear.head.as_ref(), "tidecaller") > 0 {
            hold_effect(host, player, "minecraft:water_breathing");
            if me.is_under_water(host) == Some(true) {
                fx::on(host, id, "tidecaller");
            }
        }
    }
    // Owl Sight: eyes that glow at night and in the dark.
    if tick.is_multiple_of(4)
        && util::of(gear.head.as_ref(), "owl_sight") > 0
        && let (Some(eye), Some(view), Some(level)) =
            (me.eye_position(host), me.view_vector(host), me.level(host))
    {
        let night = level
            .day_time(host)
            .is_some_and(|t| (13000..23000).contains(&t.rem_euclid(24000)));
        let block = eye.map(|c| c.floor() as i32);
        let dark = level.brightness(host, LightLayer::Sky, block).is_some_and(|l| l < 5)
            && level.brightness(host, LightLayer::Block, block).is_some_and(|l| l < 5);
        if night || dark {
            fx::eyes(host, level, eye, view);
        }
    }
    if tick.is_multiple_of(4)
        && me.is_sprinting(host) == Some(true)
        && util::of(gear.legs.as_ref(), "windrunner") > 0
    {
        fx::on(host, id, "windrunner");
    }
}

fn title(word: &str) -> String {
    let mut chars = word.chars();
    chars
        .next()
        .map(|first| first.to_ascii_uppercase().to_string() + chars.as_str())
        .unwrap_or_default()
}

/// Curves an arrow toward the nearest mob in range.
fn seek(host: &mut dyn ServerHost, arrow: mod_api::EntityRef) {
    let (Some(at), Some(velocity), Some(level)) =
        (arrow.position(host), arrow.velocity(host), arrow.level(host))
    else {
        return;
    };
    let range = f64::from(config::get("seekers_eye", "range"));
    let only_hostile = config::get("general", "hostile_only") != 0;
    let nearby = level
        .entities_in(host, at.map(|c| c - range), at.map(|c| c + range))
        .unwrap_or_default();
    let target = nearby
        .into_iter()
        // Mobs only: something alive that is not a player.
        .filter(|e| host.living(*e).is_some_and(|l| l.health(host).is_some_and(|h| h > 0.0) && l.player(host).is_none()))
        .filter(|e| !only_hostile || hostile(host, *e))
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
    let radius = f64::from(config::get("meteor_crash", "radius")) + f64::from(level);
    let damage = config::get("meteor_crash", "damage") as f32 * level as f32;
    let only_hostile = config::get("general", "hostile_only") != 0;
    let players = config::get("meteor_crash", "players") != 0;
    let nearby = world
        .entities_in(host, at.map(|c| c - radius), at.map(|c| c + radius))
        .unwrap_or_default();
    for other in nearby {
        let Some(living) = host.living(other) else {
            continue;
        };
        let spared = if living.player(host).is_some() {
            !players
        } else {
            only_hostile && !hostile(host, other)
        };
        if other.id() == id || spared {
            continue;
        }
        if let Some(p) = other.position(host) {
            let away = bow::distance(at, p).max(0.5);
            other.hurt(
                host,
                "minecraft:player_attack",
                damage,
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
        if let Some(player) = host.acting_player()
            && util::held_level(host, player, "haste") > 0
            && let Some(level) = player.level(host)
        {
            fx::particles(host, level, event.pos.map(|c| f64::from(c) + 0.5), "haste");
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
            let sage = event.tool.map_or(0, |t| util::level(t, "sages_insight"));
            if event.experience > 0 && sage > 0 {
                event.experience = (event.experience * (4 + sage)).div_ceil(4);
                state.later.push(Later::PlayerFx(player, "sages_insight", Some(at)));
            }
        }
        Flow::Continue
    }

    fn attack_entity(&self, host: &mut dyn ServerHost, event: &mut AttackEntityEvent<'_>) -> Flow {
        if let Some(player) = host.acting_player()
            && let Some(attack) = combat::prepare(host, player, event.entity)
        {
            let mut state = self.state();
            state
                .attacks
                .insert(player.entity().id() as i32, attack);
            if attack.skyfall > 0
                && state.roll() < config::get("skyfall", "chance") as f32 / 100.0 * attack.skyfall as f32
                && let Ok(victim) = u32::try_from(event.entity)
            {
                state.later.push(Later::Lightning(victim));
            }
        }
        if let Some(player) = host.acting_player() {
            let quake = gear::in_hands(host, player, "mace", "quake");
            if quake > 0
                && player.entity().fall_distance(host).is_some_and(|d| d > 1.5)
                && let Ok(victim) = u32::try_from(event.entity)
            {
                gear::quake(host, player, victim, quake);
            }
        }
        Flow::Continue
    }

    fn living_shield_block(&self, _: &mut dyn LevelRandomHost, event: &mut LivingShieldBlockEvent<'_>) {
        if !event.original_blocked {
            return;
        }
        let mut state = self.state();
        if let Some(&(bulwark, retaliation)) = state.armor.shields.get(&event.entity)
            && let (Ok(blocker), Ok(attacker)) =
                (u32::try_from(event.entity), u32::try_from(event.source.direct))
        {
            state.later.push(Later::ShieldBlock(blocker, attacker, bulwark, retaliation));
        }
    }

    fn player_fish(&self, host: &mut dyn ServerHost, event: &mut PlayerFishEvent<'_>) -> Flow {
        // 3 is reeling an empty line, 4 reeling a hooked creature or item.
        if (event.state == 3 || event.state == 4)
            && let Some(player) = host.player(event.player)
        {
            gear::grapple(host, player);
        }
        Flow::Continue
    }

    fn item_fished(&self, host: &mut dyn ServerHost, event: &mut ItemFishedEvent<'_>) -> Flow {
        let Some(player) = host.player(event.player) else {
            return Flow::Continue;
        };
        let level = gear::in_hands(host, player, "fishing_rod", "anglers_fortune");
        let chance = config::get("anglers_fortune", "chance") as f32 / 100.0 * level as f32;
        if level > 0
            && self.state().roll() < chance
            && let Some(extra) = event.drops.first().cloned()
        {
            event.drops.push(extra);
            fx::on(host, player.entity().id(), "anglers_fortune");
        }
        Flow::Continue
    }

    fn player_input(&self, host: &mut dyn ServerHost, event: &mut PlayerInputEvent<'_>) {
        // Bit 16 is the jump key; only a fresh press in mid-air counts.
        const JUMP: i32 = 16;
        let pressed = event.flags & JUMP != 0;
        let fresh = {
            let mut state = self.state();
            if pressed {
                state.jump_held.insert(event.player)
            } else {
                state.jump_held.remove(&event.player);
                false
            }
        };
        if !fresh {
            return;
        }
        let Some(player) = host.player(event.player) else {
            return;
        };
        let me = player.entity();
        // Airborne for a moment: the press that starts a jump can arrive after the player
        // has already left the ground.
        let in_air = {
            let state = self.state();
            state
                .airborne
                .get(&event.player)
                .is_some_and(|since| state.tick.saturating_sub(*since) >= 3)
        };
        if !in_air
            || me.on_ground(host) != Some(false)
            || me.is_in_water(host) == Some(true)
            || util::worn_level(host, player, EquipmentSlot::Feet, "sky_step") == 0
            || !self.state().jumped.insert(event.player)
        {
            return;
        }
        let v = me.velocity(host).unwrap_or_default();
        // A push, not a set velocity: the player's client owns their movement.
        me.push(host, [0.0, 0.55 - v[1], 0.0]);
        fx::on(host, me.id(), "sky_step");
    }

    fn living_incoming_damage(
        &self,
        _: &mut dyn LevelRandomHost,
        event: &mut LivingIncomingDamageEvent<'_>,
    ) -> Flow {
        let mut state = self.state();
        if let Some(&level) = state.armor.phantom.get(&event.entity)
            && state.roll() < config::get("phantom_step", "chance") as f32 / 100.0 * level as f32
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
            if attack.lifesteal > 0
                && let Ok(id) = u32::try_from(event.source.direct)
            {
                let heal = attack.lifesteal as f32 * config::get("bloodthirst", "heal") as f32;
                state.later.push(Later::Heal(id, heal));
            }
        }
        if state.armor.titan.contains(&event.entity)
            && let Ok(id) = u32::try_from(event.entity)
        {
            state.later.push(Later::Fx(id, "titans_heart"));
        }
        if let Ok(arrow) = u32::try_from(event.source.direct)
            && let Some(shot) = state.arrows.get(&arrow)
        {
            let range = bow::distance(shot.from, event.victim.position);
            bonus = bow::deadeye_bonus(shot.deadeye, config::get("deadeye", "bonus"), range);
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

    fn living_jump(&self, _: &dyn LoopContext, event: &mut LivingJumpEvent<'_>) {
        let mut state = self.state();
        if state.armor.moon.contains(&(event.entity as i32)) {
            state.later.push(Later::Fx(event.entity, "moon_leap"));
        }
    }

    /// Sage's Insight on mobs: 1.25x, 1.5x, 1.75x.
    fn living_experience_drop(
        &self,
        host: &mut dyn ServerHost,
        event: &mut LivingExperienceDropEvent<'_>,
    ) -> Flow {
        if let Some(player) = event.attacking_player.and_then(|uuid| host.player(uuid)) {
            let level = util::held_level(host, player, "sages_insight") as i32;
            event.amount = (event.amount * (4 + level) + 3) / 4;
        }
        Flow::Continue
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
            if !kept.is_empty() && !soulbound::store(host, player.uuid(), &kept) {
                // Could not be saved: let them drop rather than vanish.
                let at = player.entity().position(host).unwrap_or_default();
                event
                    .drops
                    .extend(kept.into_iter().map(|s| mod_api::ItemDrop::new(s, at, [0.0; 3], 10)));
            }
        } else {
            let roll = self.state().roll();
            combat::headhunter(host, event, roll);
        }
        Flow::Continue
    }

    fn player_respawned(&self, host: &mut dyn ServerHost, event: &mut PlayerRespawnedEvent<'_>) {
        let Some(player) = host.player(event.player) else {
            return;
        };
        if !soulbound::give_back(host, player, event.player) {
            return;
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
        let state = self.state();
        if !state.arrows.is_empty() || !state.maelstrom.is_empty() {
            event.hears = true;
        }
    }

    fn projectile_impact(
        &self,
        host: &mut dyn ServerHost,
        event: &mut ProjectileImpactEvent<'_>,
    ) -> Flow {
        if event.kind == "minecraft:trident" && event.entity.is_some() {
            let level = self.state().maelstrom.get(&event.owner).map(|m| m.0);
            if let Some(level) = level
                && let Some(player) = host.entity(event.owner).and_then(|e| host.living(e)?.player(host))
            {
                gear::maelstrom(host, player, event.at, level);
            }
        }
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
        if shot.skyhook && event.entity.is_some() {
            fx::play(host, level, event.at, "skyhook");
        }
        if shot.starburst {
            let _ = level.explode(
                host,
                None,
                event.at,
                config::get("starburst", "power") as f32,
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
                    .insert(shot.shooter, now + 20 * config::get("blink_shot", "cooldown") as u64);
                fx::play(host, level, event.at, "blink_shot");
            }
        }
        Flow::Continue
    }

    fn server_tick(&self, host: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        if !matches!(event.phase, ServerTickPhase::ServerTickStart { .. }) {
            return;
        }
        let loaded = std::mem::replace(&mut self.state().loaded, true);
        if !loaded {
            admin::load(host);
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
        self.arrows(host, tick);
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
        if let Some(used) = used
            && let Some(player) = host.player(event.player)
            && let Some(level) = player.level(host)
        {
            let at = event.pos.map(|c| f64::from(c) + 0.5);
            fx::play(host, level, [at[0], at[1] + 0.8, at[2]], &format!("core_{used}"));
            fx::play(host, level, [at[0], at[1] + 0.8, at[2]], "core_glow");
            let line = format!("\u{2726} {} Core applied", title(&used));
            let _ = player.action_bar(host, mod_api::Text::literal(line));
        }
    }

    /// Switched-off enchantments and level limits, for everything that reads levels.
    fn get_enchantment_level(&self, event: &mut GetEnchantmentLevelEvent<'_>) {
        let changed: Vec<(Identifier, u32)> = event
            .enchantments
            .iter()
            .filter_map(|(id, level)| {
                // Runs for every level read: no string is built for other namespaces.
                if id.namespace() != util::NS.trim_end_matches(':') {
                    return None;
                }
                let allowed = config::effective(id.path(), level);
                (allowed != level).then(|| (id.clone(), allowed))
            })
            .collect();
        for (id, level) in changed {
            event.enchantments.set(id, level);
        }
    }

    fn register_commands(&self, _: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        event
            .commands
            .push(Command::new("beyondmortal").alias("bm"));
    }

    fn run_mod_command(&self, host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
        if event.command.literals.first().is_none_or(|l| l != "beyondmortal" && l != "bm") {
            return Flow::Continue;
        }
        if let Some(player) = host.acting_player() {
            if let Some(open) = admin::show(host, player, guide::MAIN) {
                self.state().menus.insert(player.uuid(), open);
            }
        }
        Flow::Cancel
    }

    fn menu_clicked(&self, host: &mut dyn ServerHost, event: &mut MenuClickedEvent) {
        let open = self.state().menus.get(&event.uuid).copied();
        // Only our own window; other mods' menus report here too.
        let Some(open) = open.filter(|o| o.window == event.window) else {
            return;
        };
        let Some(player) = host.player(event.uuid) else {
            return;
        };
        let next = admin::click(host, player, open, event.slot, event.button);
        let mut state = self.state();
        match next {
            Some(next) => state.menus.insert(event.uuid, next),
            None => state.menus.remove(&event.uuid),
        };
    }

    fn anvil_update(&self, _: HostSide, event: &mut AnvilUpdateEvent<'_>) -> Flow {
        anvil::update(event);
        Flow::Continue
    }
}
