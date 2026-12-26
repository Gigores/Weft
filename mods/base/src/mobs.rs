//! Mobs: zombies and spiders at night or in the dark, pigs and cows on grass by day.

use weft_sdk::ai;
use weft_sdk::*;

use crate::blocks::{DIRT, GRASS, MILK_BUCKET};
use base_api::entities::*;
use base_api::items::{ARROW as ARROW_ITEM, BOW, BUCKET, EGG};

value! {
    struct Breeding { fed_until: u64, ready_at: u64 }
}
value! {
    pub struct Sex { pub male: bool }
}

static BREEDING: Component<Breeding> = Component::named("base:breeding");
static GRAIN: Tag = Tag::named("livestock_feed/grain");
static VEGETABLES: Tag = Tag::named("vegetable");
static SEEDS: Tag = Tag::named("livestock_feed/seeds");
pub(super) static SEX: Component<Sex> = Component::named("male");
/// Server-only marker: 0 until a loaded cow has had its sexed look applied.
static COW_LOOK: Component<u32> = Component::named("base:cow_look");
/// Server-only marker: 0 until a loaded sheep has had its sexed look applied.
static SHEEP_LOOK: Component<u32> = Component::named("base:sheep_look");
/// Server-only marker: 0 until a loaded pig has had its sexed look applied.
static PIG_LOOK: Component<u32> = Component::named("base:pig_look");
/// Server-only marker: 0 until a loaded chicken has had its sexed look applied.
static CHICKEN_LOOK: Component<u32> = Component::named("base:chicken_look");
pub(super) static COW_MILK_COUNT: Component<u32> = Component::named("base:cow_milk_count");

/// Ticks of whatever a mob counts: a skeleton's reload, a chicken's next egg.
static FUSE: Component<u32> = Component::named("fuse");
static SHEARED: Component<u32> = Component::named("base:sheep_sheared");
/// When a sheared sheep stops wandering and starts looking for grass, in `World::game_time` ticks.
static GRAZE_AT: Component<u64> = Component::named("base:sheep_graze_at");
static SHEARS: Tag = Tag::named("tools/shears");
/// How long a sheared sheep wanders bald before it looks for grass (one minute).
const GRAZE_DELAY_TICKS: u32 = 20 * 240;

static PREGNANCY: Event<u64> = Event::named("pregnancy");
static GROWUP: Event<u64> = Event::named("growup");
static COW_MILK_INCREASE: Event<u64> = Event::named("base:cow_milk_increase");
static COW_MALE: EntityKind = EntityKind::named("base:cow_male");
static COW_FEMALE: EntityKind = EntityKind::named("base:cow_female");
static SHEEP_MALE: EntityKind = EntityKind::named("base:sheep_male");
static SHEEP_FEMALE: EntityKind = EntityKind::named("base:sheep_female");
static PIG_MALE: EntityKind = EntityKind::named("base:pig_male");
static PIG_FEMALE: EntityKind = EntityKind::named("base:pig_female");
static CHICKEN_MALE: EntityKind = EntityKind::named("base:chicken_male");
static CHICKEN_FEMALE: EntityKind = EntityKind::named("base:chicken_female");

fn set_cow_look(w: &World, id: u64, male: bool) {
    w.set_appearance(id, Some(if male { COW_MALE.name() } else { COW_FEMALE.name() }));
}

fn set_sheep_look(w: &World, id: u64, male: bool) {
    w.set_appearance(id, Some(if male { SHEEP_MALE.name() } else { SHEEP_FEMALE.name() }));
}

fn set_pig_look(w: &World, id: u64, male: bool) {
    w.set_appearance(id, Some(if male { PIG_MALE.name() } else { PIG_FEMALE.name() }));
}

fn set_chicken_look(w: &World, id: u64, male: bool) {
    w.set_appearance(id, Some(if male { CHICKEN_MALE.name() } else { CHICKEN_FEMALE.name() }));
}

pub fn register(r: &mut Registry) {
    // The engine's player kind, drawn as the same humanoid as the zombie.
    r.set_model(&PLAYER, humanoid(false));
    r.edit(&PLAYER).hitboxes(Hitboxes::humanoid());
    r.entity(&ZOMBIE)
        .hitboxes(Hitboxes::humanoid().reaching())
        .tag("hostile")
        // Undead, as vanilla's: poison and regeneration take no hold.
        .tag("immune_effect/base:poison")
        .tag("immune_effect/base:regeneration")
        .equipment()
        .sound("ambient")
        .sound("hurt")
        .sound("death")
        .size(0.6, 1.95)
        .max_health(20.0)
        .walk_speed(2.6)
        .hostile()
        .burns_in_sun()
        .attack_damage(3.0)
        .reach(1.3)
        .brain(hostile(ai::Brain::new().aggressive(35.0)));
    r.entity(&SPIDER)
        .hitboxes(spider_parts())
        .tag("hostile")
        .sound("ambient")
        .sound("hurt")
        .sound("death")
        .size(1.3, 0.9)
        .max_health(16.0)
        .walk_speed(3.6)
        .hostile()
        .attack_damage(2.0)
        // Vanilla's reach goes by a mob's width: a body this wide stops further off.
        .reach(2.4)
        // In daylight it only fights back.
        .brain(hostile(
            ai::Brain::new()
                .sight_when(35.0, |w, st| !in_daylight(w, st))
                .neutral(),
        ));
    r.entity_component(&FUSE, 0u32, 0);
    r.entity_component(&BREEDING, Breeding { fed_until: 0, ready_at: 0 }, component_flags::SAVE);
    r.entity(&SKELETON)
        .hitboxes(Hitboxes::humanoid().slim(2.0).reaching())
        .tag("hostile")
        .tag("immune_effect/base:poison")
        .tag("immune_effect/base:regeneration")
        .equipment()
        .size(0.6, 1.99)
        .max_health(20.0)
        .walk_speed(2.5)
        .hostile()
        .burns_in_sun()
        .brain(skeleton());
    r.on_event(&actions::SPAWN, |batch| {
        for spawned in batch.iter() {
            if spawned.kind == SKELETON.id() {
                batch
                    .world()
                    .inventory(spawned.entity)
                    .set(0, ItemStack::new(BOW.id(), 1));
            }
        }
    });
    // Drawn as long as the use button is held, shot when it is let go.
    r.item(&BOW)
        .durability(384)
        .handheld()
        .use_until_released()
        .on_release(shoot_bow)
        .tab(&crate::tabs::COMBAT);
    // An arrow in the head hurts half as much again, a bow's critical hit: `part` is the part
    // of the hitbox it went into.
    r.modify(&chain::PROJECTILE_DAMAGE, &phase::MULTIPLY, |m| {
        let q = *m.query();
        let arrow = m
            .world()
            .entity(q.entity)
            .is_some_and(|e| e.kind == ARROW.id());
        if arrow && q.part == hitbox_part::HEAD {
            m.value *= 2.0;
        }
    });
    // Drawing it narrows the view, more the further it is drawn (vanilla's 15% at full draw).
    r.modify(&attribute::FOV, &phase::MULTIPLY, |m| {
        let Some(s) = m.world().entity(m.query().entity) else { return };
        if s.using == BOW.id() {
            let drawn = (s.using_ticks as f64 / 20.0).min(1.0);
            m.value *= 1.0 - drawn * drawn * 0.15;
        }
    });
    r.shaped(&crate::recipes::CRAFTING, "bow", 1, &[" s#", "s #", " s#"], &[('s', "#stick"), ('#', "#string")]);
    r.entity_component(&SHEARED, 0u32, component_flags::SAVE | component_flags::SYNC_WATCHERS);
    r.entity_component(&GRAZE_AT, 0u64, component_flags::SAVE);
    fn shear(e: &mut EntityEvent) -> bool {
        let (w, sheep, player) = (e.world(), e.entity(), e.other());
        if w.component(sheep, &SHEARED).is_some_and(|s| s != 0) {
            return false;
        }
        let slot = w.selected_slot(player);
        let held = w.inventory(player).get(slot);
        if !SHEARS.on_item(held.item) {
            return false;
        }
        if let Some(sheared) = w.component_mut(sheep, &SHEARED) {
            *sheared = 1;
        }
        w.set_component(sheep, &GRAZE_AT, w.game_time() + GRAZE_DELAY_TICKS as u64);
        let pos = w.entity(sheep).map_or(Vec3::ZERO, |s| s.pos);
        let n = 1 + w.random_below(3);
        w.spawn_item(Vec3::new(pos.x, pos.y + 0.5, pos.z), Item::named("base:white_wool").stack(n));

        if !w.creative(player) {
            w.inventory(player).set(slot, held.add_wear(1));
        }
        true
    }
    // Vanilla's arrow: 0.05 a tick down, stuck a minute where it hits a block.
    r.entity(&ARROW)
        .no_egg()
        .size(0.5, 0.5)
        .unpushable()
        .max_health(1.0)
        .walk_speed(0.0)
        .attribute(&attribute::GRAVITY, 0.625)
        .projectile(Projectile::new().sticks(1200));

    // Timer for entities that have children
    r.on_event(&GROWUP, |events| {
        let w = events.world();

        for &id in events.iter() {
            let s = w.entity(id).unwrap().size;
            w.set_size(id, Some(abi::EntitySize { width: s.width * 2.0, height: s.height * 2.0, eye: s.eye * 2.0 }));
        }
    });

    // Timer for entities that get pregnant
    r.on_event(&PREGNANCY, |events| {
        let w = events.world();

        for &id in events.iter() {
            let s = w.entity(id).unwrap();

            let child = w.spawn(s.kind, s.pos);
            if child == 0 {
                continue;
            }
            let s = w.entity(child).unwrap().size;
            w.set_size(
                child,
                Some(abi::EntitySize { width: s.width / 2.0, height: s.height / 2.0, eye: s.eye / 2.0, ..Default::default() }),
            );
            w.timer(child, 6000, &GROWUP, child);
            w.set_component(child, &BREEDING, Breeding { fed_until: 0, ready_at: w.game_time() + 24000 });
            w.set_component(child, &SEX, Sex { male: w.random_below(2) != 0 });
            w.set_component(id, &BREEDING, Breeding { fed_until: 0, ready_at: w.game_time() + 6000 });
        }
    });

    r.on_event(&COW_MILK_INCREASE, |events| {
        let w = events.world();

        for &id in events.iter() {
            let Some(current_count) = w.component(id, &COW_MILK_COUNT) else {
                continue;
            };
            if current_count <= 4 {
                w.set_component(id, &COW_MILK_COUNT, current_count + 1);
            }
            w.timer(id, 24000 / 2, &COW_MILK_INCREASE, id);
        }
    });
    r.entity_component(&COW_MILK_COUNT, 0, component_flags::SAVE | component_flags::SYNC_WATCHERS);

    // Sexes for animals
    r.entity_component(&SEX, Sex { male: false }, component_flags::SAVE | component_flags::SYNC_WATCHERS);
    r.entity_component(&COW_LOOK, 0u32, 0);
    r.system(&COW_LOOK, |batch| {
        let w = batch.world();
        for (owner, done, _) in batch.iter_mut() {
            if *done != 0 {
                continue;
            }
            if let Some(sex) = w.component(owner.entity, &SEX) {
                set_cow_look(&w, owner.entity, sex.male);
                *done = 1;
            }
        }
    });
    r.entity_component(&SHEEP_LOOK, 0u32, 0);
    r.system(&SHEEP_LOOK, |batch| {
        let w = batch.world();
        for (owner, done, _) in batch.iter_mut() {
            if *done != 0 {
                continue;
            }
            if let Some(sex) = w.component(owner.entity, &SEX) {
                set_sheep_look(&w, owner.entity, sex.male);
                *done = 1;
            }
        }
    });
    r.entity_component(&PIG_LOOK, 0u32, 0);
    r.system(&PIG_LOOK, |batch| {
        let w = batch.world();
        for (owner, done, _) in batch.iter_mut() {
            if *done != 0 {
                continue;
            }
            if let Some(sex) = w.component(owner.entity, &SEX) {
                set_pig_look(&w, owner.entity, sex.male);
                *done = 1;
            }
        }
    });
    r.entity_component(&CHICKEN_LOOK, 0u32, 0);
    r.system(&CHICKEN_LOOK, |batch| {
        let w = batch.world();
        for (owner, done, _) in batch.iter_mut() {
            if *done != 0 {
                continue;
            }
            if let Some(sex) = w.component(owner.entity, &SEX) {
                set_chicken_look(&w, owner.entity, sex.male);
                *done = 1;
            }
        }
    });

    r.on_event(&actions::SPAWN, |batch| {
        let w = batch.world();

        for spawned in batch.iter() {
            if spawned.kind != SHEEP.id() && spawned.kind != COW.id() && spawned.kind != PIG.id() && spawned.kind != CHICKEN.id() {
                continue;
            }

            let is_male = w.random_below(2) != 0;
            w.set_component(spawned.entity, &SEX, Sex { male: is_male });

            if spawned.kind == COW.id() {
                set_cow_look(&w, spawned.entity, is_male);
                w.set_component(spawned.entity, &COW_LOOK, 1u32);

                if is_male == false {
                    w.timer(spawned.entity, 24000 / 2, &COW_MILK_INCREASE, spawned.entity);
                    w.set_component(spawned.entity, &COW_MILK_COUNT, w.random_below(4));
                }
            } else if spawned.kind == SHEEP.id() {
                set_sheep_look(&w, spawned.entity, is_male);
                w.set_component(spawned.entity, &SHEEP_LOOK, 1u32);
            } else if spawned.kind == PIG.id() {
                set_pig_look(&w, spawned.entity, is_male);
                w.set_component(spawned.entity, &PIG_LOOK, 1u32);
            } else if spawned.kind == CHICKEN.id() {
                set_chicken_look(&w, spawned.entity, is_male);
                w.set_component(spawned.entity, &CHICKEN_LOOK, 1u32);
            }
        }
    });

    r.entity(&SHEEP)
        .attach(&SHEARED)
        .attach(&GRAZE_AT)
        .attach(&BREEDING)
        .attach(&SEX)
        .attach(&SHEEP_LOOK)
        .on_interact(|e| {
            let w = e.world();
            let player = e.other();
            let held = w.inventory(player).get(w.selected_slot(player));
            if SHEARS.on_item(held.item) { shear(e) } else { feed(e, &SHEEP, &GRAIN) }
        })
        .hitboxes(sheep_parts())
        .tag("livestock")
        .size(0.9, 1.3)
        .max_health(8.0)
        .walk_speed(2.3)
        .passive()
        .brain(passive(&GRAIN).rule(sheep_graze()));
    r.client_entity_frame(&SHEEP, |c, e| {
        if c.component_of(e.id(), &SHEARED).is_some_and(|s| s != 0) {
            for bone in ["wool", "leg0_wool", "leg1_wool", "leg2_wool", "leg3_wool"] {
                c.bone_scale(e.id(), bone, [0.0; 3]);
            }
        }
    });
    r.entity(&CHICKEN)
        .attach(&BREEDING)
        .attach(&SEX)
        .attach(&CHICKEN_LOOK)
        .texture("chicken")
        .on_interact(|e| feed(e, &CHICKEN, &SEEDS))
        .hitboxes(chicken_parts())
        .tag("livestock")
        .size(0.4, 0.7)
        .max_health(4.0)
        .walk_speed(2.5)
        .passive()
        .attach(&FUSE)
        .brain(passive_chicken());
    r.entity(&PIG)
        .attach(&BREEDING)
        .attach(&SEX)
        .attach(&PIG_LOOK)
        .on_interact(|e| feed(e, &PIG, &VEGETABLES))
        .hitboxes(pig_parts())
        .tag("livestock")
        .sound("ambient")
        .sound("hurt")
        .sound("death")
        .size(0.9, 0.9)
        .max_health(10.0)
        .walk_speed(2.5)
        .passive()
        .brain(passive(&VEGETABLES));
    r.entity(&COW)
        .attach(&BREEDING)
        .attach(&SEX)
        .attach(&COW_LOOK)
        .attach(&COW_MILK_COUNT)
        .on_interact(|e| feed(e, &COW, &GRAIN))
        .on_interact(|e| milk(e))
        .hitboxes(Hitboxes::quadruped())
        .tag("livestock")
        .sound("ambient")
        .sound("hurt")
        .sound("death")
        .size(0.9, 1.3)
        .max_health(10.0)
        .walk_speed(2.2)
        .passive()
        .brain(passive(&GRAIN));
    // Look-only kinds for sexed livestock models; the animals keep their own kinds and behavior.
    r.set_model(&COW, "base:cow_male");
    r.set_model(&SHEEP, "base:sheep_male");
    r.set_model(&PIG, "base:pig_male");
    for (kind, model, texture) in [
        (&COW_MALE, "base:cow_male", "cow"),
        (&COW_FEMALE, "base:cow_female", "cow"),
        (&SHEEP_MALE, "base:sheep_male", "sheep"),
        (&SHEEP_FEMALE, "base:sheep_female", "sheep"),
        (&PIG_MALE, "base:pig_male", "pig"),
        (&PIG_FEMALE, "base:pig_female", "pig"),
        (&CHICKEN_MALE, "base:chicken", "rooster"),
        (&CHICKEN_FEMALE, "base:chicken", "chicken"),
    ] {
        r.entity(kind).no_egg().texture(texture);
        r.set_model(kind, model);
    }
    // Vanilla amounts; meat comes out cooked when the animal burns.
    r.loot(&ZOMBIE)
        .pool(Pool::new().items("rotten_flesh", 0, 2));
    r.loot(&SPIDER)
        .pool(Pool::new().items("string", 0, 2))
        .pool(
            Pool::new()
                .when(Cond::killed_by_player())
                .when(Cond::chance(0.33))
                .item("spider_eye"),
        );
    r.loot(&SKELETON)
        .pool(Pool::new().items("arrow", 0, 2))
        .pool(Pool::new().items("bone", 0, 2));
    r.loot(&SHEEP).pool(Pool::new().item("white_wool")).pool(
        Pool::new().entry(
            Entry::item("mutton")
                .count(1, 2)
                .smelted(&crate::recipes::SMELTING),
        ),
    );
    r.loot(&CHICKEN)
        .pool(Pool::new().items("feather", 0, 2))
        .pool(
            Pool::new().entry(
                Entry::item("chicken")
                    .count(1, 1)
                    .smelted(&crate::recipes::SMELTING),
            ),
        );
    r.loot(&PIG).pool(
        Pool::new().entry(
            Entry::item("porkchop")
                .count(1, 3)
                .smelted(&crate::recipes::SMELTING),
        ),
    );
    r.loot(&COW)
        .pool(
            Pool::new().entry(
                Entry::item("beef")
                    .count(1, 3)
                    .smelted(&crate::recipes::SMELTING),
            ),
        )
        .pool(Pool::new().items("leather", 0, 2));
    // Natural spawning, as rules the engine runs: monsters in the dark (spiders more in deep
    // caves), animals in small herds on grass by day, rarely once the world is loaded.
    fn monster<'a>(r: &'a mut Registry, kind: &EntityKind) -> SpawnBuilder<'a> {
        r.natural_spawn(kind)
            .when(!Cond::block("#leaves"))
            .light(0, 6)
    }
    monster(r, &ZOMBIE).weight(2);
    monster(r, &SKELETON).weight(2);
    monster(r, &SPIDER);
    monster(r, &SPIDER).biome("#cave").weight(4);
    for animal in [&PIG, &COW, &SHEEP, &CHICKEN] {
        r.natural_spawn(animal)
            .biome("#animals")
            .ground("#animal_spawn")
            .light(7, 15)
            .pack_size(2, 3)
            .chance(0.05);
    }
}

/// Vanilla's skeleton: keeps to about 10 blocks and shoots once in two seconds.
fn skeleton() -> ai::Brain {
    ai::Brain::new()
        .aggressive(16.0)
        .rule(ai::watch_player(16.0))
        .rule(
            ai::Rule::action(
                "keep_shooting_distance",
                ai::MOVE,
                |ctx| {
                    ai::follow_memory(ctx, &ai::ANGER, 4)?;
                    let w = ctx.world();
                    let st = w.entity(ctx.id())?;
                    let (id, p) = ai::target(w, ctx.id(), &st, 16.0)?;
                    let d2 = (p.pos.x - st.pos.x).powi(2) + (p.pos.z - st.pos.z).powi(2);
                    Some(ai::Offer::new(id, 50.0).toward(p.pos, if d2 > 100.0 { 1.0 } else { 0.0 }))
                },
                ai::navigate,
            )
            .reads(&ai::ANGER),
        )
        .rule(
            ai::Rule::action(
                "shoot",
                ai::USE,
                |ctx| {
                    ai::follow_memory(ctx, &ai::ANGER, 4)?;
                    let w = ctx.world();
                    let st = w.entity(ctx.id())?;
                    let (id, _) = ai::target(w, ctx.id(), &st, 15.0)?;
                    Some(ai::Offer::new(id, 50.0))
                },
                |ctx, phase, offer| {
                    let w = ctx.world();
                    if phase == ai::Phase::Step
                        && let (Some(st), Some(target)) = (w.entity(ctx.id()), w.entity(offer.target()))
                    {
                        shoot(w, ctx.id(), &st, &target);
                    }
                },
            )
            .reads(&ai::ANGER)
            .step_every(40),
        )
        .rule(ai::wander(0.6, 10.0))
}

/// Vanilla's bow: full strength after a second's draw, the curve easing in; an arrow from the
/// inventory, none taken in creative.
fn shoot_bow(u: &mut ItemUse) -> bool {
    let (w, id) = (u.world(), u.entity());
    let t = u.held_ticks() as f32 / 20.0;
    let power = ((t * t + t * 2.0) / 3.0).min(1.0) as f64;
    if power < 0.1 {
        return false;
    }
    let creative = w.creative(id);
    let inv = w.inventory(id);
    let arrow = (0..inv.len()).find(|&s| inv.get(s).item == ARROW_ITEM.id());
    if arrow.is_none() && !creative {
        return false;
    }
    let Some(s) = w.entity(id) else { return false };
    // Three blocks a tick at full draw.
    let v = look_dir(s.yaw, s.pitch) * (power * 3.0 * 20.0);
    w.spawn_with(
        &ARROW,
        s.eye(),
        &Spawn::new()
            .owner(id)
            .velocity(v)
            .inherit_velocity()
            .yaw(s.yaw),
    );
    if !creative {
        if let Some(slot) = arrow {
            inv.set(slot, consume_one(inv.get(slot)));
        }
        u.set_stack(u.stack().add_wear(1));
    }
    true
}

fn shoot(w: &World, id: u64, from: &EntityState, at: &EntityState) {
    let eye = from.eye().y;
    let d = [at.pos.x - from.pos.x, at.pos.y + at.size.eye as f64 * 0.7 - eye, at.pos.z - from.pos.z];
    let flat = (d[0] * d[0] + d[2] * d[2]).sqrt();
    let len = (flat * flat + d[1] * d[1]).sqrt().max(0.1);
    // A little above the target for the drop on the way.
    const SPEED: f64 = 32.0;
    let v = [d[0] / len * SPEED, d[1] / len * SPEED + flat * 0.4, d[2] / len * SPEED];
    w.spawn_with(
        &ARROW,
        [from.pos.x, eye, from.pos.z],
        &Spawn::new()
            .owner(id)
            .velocity(v)
            .inherit_velocity()
            .yaw(yaw_toward([0.0; 3], d)),
    );
}

/// A chicken: flutters down instead of falling, and lays an egg now and then.
fn passive_chicken() -> ai::Brain {
    passive(&SEEDS)
        .rule(
            ai::Rule::sensor("flutter", |ctx| {
                let w = ctx.world();
                if let Some(st) = w
                    .entity(ctx.id())
                    .filter(|s| s.on_ground == 0 && s.vel.y < 0.0)
                {
                    w.entity_modify(ctx.id())
                        .velocity(Vec3 { y: st.vel.y * 0.6, ..st.vel });
                }
            })
            .every(1),
        )
        .rule(ai::Rule::sensor("lay_egg", |ctx| {
            let w = ctx.world();
            let id = ctx.id();
            if w.component(id, &FUSE).unwrap_or_default() != 0
                && let Some(st) = w.entity(id)
            {
                w.spawn_item(st.pos, ItemStack::new(EGG.id(), 1));
            }
            w.set_component(id, &FUSE, 1);
            let delay = 6000 + w.random_below(6000) as u32;
            ctx.next_in(delay);
        }))
}

/// Monsters chase the player they are after (what `goals` sets them off by) and hit it when in
/// reach (`ai::melee`, once a second). Otherwise they wander.
fn hostile(brain: ai::Brain) -> ai::Brain {
    brain
        .rule(ai::watch_player(8.0))
        .rule(ai::melee())
        .rule(ai::chase(35.0, 1.0))
        .rule(ai::wander(0.6, 10.0))
}

/// A spider's peace: out in daylight.
fn in_daylight(w: &World, st: &EntityState) -> bool {
    let feet = [st.pos.x.floor() as i32, (st.pos.y + 0.5).floor() as i32, st.pos.z.floor() as i32];
    w.daylight() >= 0.5 && w.sky_light(feet) >= 10
}

/// Animals run about for three seconds after being hurt, otherwise wander.
fn feed(e: &mut EntityEvent, kind: &'static EntityKind, food: &Tag) -> bool {
    let (w, id, player) = (e.world(), e.entity(), e.other());
    let slot = w.selected_slot(player);
    let inv = w.inventory(player);
    let held = inv.get(slot);
    if held.is_empty() || !food.on_item(held.item) {
        return false;
    }
    let Some(state) = w.entity(id) else { return false };
    let now = w.game_time();
    let Some(b) = w.component(id, &BREEDING) else { return false };
    if b.fed_until > now || b.ready_at > now {
        return false;
    }
    let partner = ai::Nearby::new(state.pos, 4.0)
        .kind(kind)
        .excluding(id)
        .nearest(&w, |n| {
            w.component(n.id, &BREEDING)
                .is_some_and(|b| b.fed_until > now)
                && w.block_path_clear(id, n.pos.offset(0.0, 0.25, 0.0))
                && (w.component(id, &SEX).unwrap().male != w.component(n.id, &SEX).unwrap().male)
        });
    if let Some(other) = partner {
        if !w.component(id, &SEX).unwrap().male {
            w.timer(id, 24000 * 3, &PREGNANCY, id);
        } else {
            w.timer(other.id, 24000 * 3, &PREGNANCY, other.id);
        }
        w.set_component(id, &BREEDING, Breeding { fed_until: 0, ready_at: now + 6000 });
        w.set_component(other.id, &BREEDING, Breeding { fed_until: 0, ready_at: now + 6000 });
    } else {
        w.set_component(id, &BREEDING, Breeding { fed_until: now + 600, ready_at: 0 });
    }
    if !w.creative(player) {
        inv.set(slot, consume_one(held));
    }
    true
}

fn milk(e: &mut EntityEvent) -> bool {
    let (w, id, player) = (e.world(), e.entity(), e.other());
    let slot = w.selected_slot(player);
    let inv = w.inventory(player);
    let mut held = inv.get(slot);
    if held.is_empty() || held.item != BUCKET.id() {
        return false;
    }
    if let Some(milk) = w.component(id, &COW_MILK_COUNT) {
        if milk > 0 {
            w.set_component(id, &COW_MILK_COUNT, milk - 1);
            if held.count == 1 {
                inv.set(slot, ItemStack { item: MILK_BUCKET.id(), count: 1, data: 0});
            } else {
                held.count -= 1;
                inv.set(slot, held);
                let remainder = inv.insert(ItemStack { item: MILK_BUCKET.id(), count: 1, data: 0 });
                if remainder.count != 0 {
                    w.spawn_item(w.entity(player).unwrap().pos, remainder);
                }
            }
        } else {
            return false;
        }
    }

    true
}

fn passive(food: &'static Tag) -> ai::Brain {
    ai::Brain::new()
        .timid(3.0)
        .rule(ai::watch_player(6.0))
        .rule(ai::panic(1.6))
        .rule(
            ai::Rule::action(
                "follow_food",
                ai::MOVE,
                move |ctx| {
                    let w = ctx.world();
                    let st = w.entity(ctx.id())?;
                    let player = ai::Nearby::new(st.pos, 10.0)
                        .kind(&PLAYER)
                        .nearest(w, |n| {
                            let held = w.inventory(n.id).get(w.selected_slot(n.id));
                            !held.is_empty() && food.on_item(held.item)
                        })?;
                    let goal = if (player.pos - st.pos).length_squared() < 4.0 { st.pos } else { player.pos };
                    Some(ai::Offer::new(player.id, 40.0).toward(goal, 1.1))
                },
                ai::navigate,
            )
            .every(5)
            .player_notice_range(10.0),
        )
        .rule(ai::wander(0.5, 10.0))
}

/// A sheared sheep finds nearby grass, walks onto it and eats it, which regrows its wool.
fn sheep_graze() -> ai::Rule {
    ai::Rule::action(
        "base:sheep_graze",
        ai::MOVE,
        |ctx| {
            let w = ctx.world();
            if w.component(ctx.id(), &SHEARED).is_none_or(|s| s == 0) {
                return None;
            }
            // Wander bald for a while before starting to look for grass.
            if w.game_time() < w.component(ctx.id(), &GRAZE_AT).unwrap_or(0) {
                return None;
            }
            let st = w.entity(ctx.id())?;
            let here = block_pos_of(st.pos);
            let mut best: Option<(BlockPos, i32)> = None;
            for dy in -1..=0 {
                for dz in -6..=6 {
                    for dx in -6..=6 {
                        let p = here.offset(dx, dy, dz);
                        if !GRASS.is(w.block(p)) {
                            continue;
                        }
                        let d2 = dx * dx + dy * dy + dz * dz;
                        if best.is_none_or(|(_, b2)| d2 < b2) {
                            best = Some((p, d2));
                        }
                    }
                }
            }
            let (p, _) = best?;
            let point = Vec3::new(p.x as f64 + 0.5, p.y as f64 + 1.0, p.z as f64 + 0.5);
            Some(ai::Offer::new(0, 30.0).toward(point, 0.6))
        },
        |ctx, phase, offer| {
            let w = ctx.world();
            let Some(st) = w.entity(ctx.id()) else { return };
            let target = offer.point();
            let (dx, dz) = (st.pos.x - target.x, st.pos.z - target.z);
            if dx * dx + dz * dz <= 2.0 {
                let grass = block_pos_of(target).below();
                if GRASS.is(w.block(grass)) {
                    w.set_block(grass, DIRT.id());
                    w.set_component(ctx.id(), &SHEARED, 0);
                }
            } else if matches!(phase, ai::Phase::Start | ai::Phase::Update) {
                w.navigate(ctx.id(), target, offer.speed());
            }
        },
    )
    .reads(&SHEARED)
    .reads(&GRAZE_AT)
    .every(20)
    .step_every(4)
}

// Where each of base's mobs is hit, part by part, in the pixels of its model: what its body
// looks like, not the model itself (`Hitboxes`).
fn four_legs(h: Hitboxes, x: [f32; 2], tall: f32, front: [f32; 2], back: [f32; 2]) -> Hitboxes {
    h.bone("front_right_leg", "leg3", [-x[1], 0.0, front[0]], [-x[0], tall, front[1]])
        .bone("front_left_leg", "leg2", [x[0], 0.0, front[0]], [x[1], tall, front[1]])
        .bone("back_right_leg", "leg0", [-x[1], 0.0, back[0]], [-x[0], tall, back[1]])
        .bone("back_left_leg", "leg1", [x[0], 0.0, back[0]], [x[1], tall, back[1]])
}

fn sheep_parts() -> Hitboxes {
    let h = Hitboxes::new()
        .bone("head", "head", [-4.0, 14.0, -14.0], [4.0, 22.0, -6.0])
        .bone("body", "body", [-4.5, 10.0, -8.0], [4.5, 18.0, 10.0]);
    four_legs(h, [1.0, 5.0], 12.0, [-7.0, -3.0], [5.0, 9.0])
}

fn pig_parts() -> Hitboxes {
    let h = Hitboxes::new()
        .bone("head", "head", [-4.0, 8.0, -15.0], [4.0, 16.0, -6.0])
        .bone("body", "body", [-5.0, 6.0, -8.0], [5.0, 14.0, 9.0]);
    four_legs(h, [1.0, 5.0], 6.0, [-7.0, -3.0], [5.0, 9.0])
}

fn chicken_parts() -> Hitboxes {
    Hitboxes::new()
        .bone("head", "head", [-2.0, 9.0, -8.0], [2.0, 15.0, -3.0])
        .bone("body", "body", [-3.0, 5.0, -4.0], [3.0, 11.0, 4.0])
        .bone("right_wing", "wing0", [-4.0, 7.0, -3.0], [-3.0, 11.0, 3.0])
        .bone("left_wing", "wing1", [3.0, 7.0, -3.0], [4.0, 11.0, 3.0])
        .bone("right_leg", "rightLeg", [-2.5, 0.0, -1.0], [-1.5, 5.0, 1.0])
        .bone("left_leg", "leftLeg", [0.5, 0.0, -1.0], [1.5, 5.0, 1.0])
}

fn spider_parts() -> Hitboxes {
    Hitboxes::new()
        .head("head", [-4.0, 5.0, -11.0], [4.0, 13.0, -3.0], [0.0, 9.0, -3.0])
        .part("body", [-3.0, 6.0, -3.0], [3.0, 12.0, 3.0])
        .part("abdomen", [-5.0, 5.0, 3.0], [5.0, 13.0, 15.0])
        .part("right_legs", [-15.0, 0.0, -4.0], [-3.0, 9.0, 4.0])
        .part("left_legs", [3.0, 0.0, -4.0], [15.0, 9.0, 4.0])
}
