//! Separate aimed, visible and area hits from automatic hostile selection.
use super::*;
use crate::mm6::game::actors::projectile::{self, Arrival, Payload};
use crate::mm6::game::{
    actors::damage::{CombatProfile, wound},
    map::collision::{BuildingColliders, TerrainHeightMap},
    player::{Player, PlayerSettings},
};
use bevy::ecs::system::SystemParam;
use openmm_data::assets::spells::{SpellInfo, attack::Attack};

type SpellActors<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static mut Actor,
        &'static GlobalTransform,
        Option<&'static CombatProfile>,
    ),
>;

#[derive(SystemParam)]
pub(super) struct Victims<'w, 's> {
    cover: crate::mm6::game::actors::target::CombatCover<'w>,
    pub(super) actors: SpellActors<'w, 's>,
}

#[derive(SystemParam)]
pub(crate) struct Impact<'w, 's> {
    pub(super) targets: ParamSet<'w, 's, (CombatTargets<'w, 's>, Victims<'w, 's>)>,
    pub(super) commands: Commands<'w, 's>,
    settings: Option<Res<'w, PlayerSettings>>,
    terrain: Option<Res<'w, TerrainHeightMap>>,
    buildings: Option<Res<'w, BuildingColliders>>,
    pub(super) player: Query<'w, 's, &'static Transform, With<Player>>,
}

#[derive(Clone, Copy)]
pub(crate) struct Shot {
    caster: usize,
    attack: Attack,
    pub(crate) id: u16,
    bonus: i32,
    conditions: u32,
}

impl Shot {
    // 0x431AB1 uses the projectile owner, even if another portrait is ready.
    pub(crate) fn kill_reaction(self, max_hp: i16, roll: u64) -> Option<Reaction> {
        let cue = openmm_data::assets::monsters::combat::kill_cue(max_hp, roll)?;
        Some(Reaction::animation(self.caster, cue))
    }
}

impl Impact<'_, '_> {
    pub(super) fn raise_rocks(&mut self) {
        if let Ok(player) = self.player.single() {
            projectile::raise_rocks(
                &mut self.commands,
                player.translation,
                self.terrain.as_deref(),
                self.buildings.as_deref(),
            );
        }
    }

    pub fn apply(
        &mut self,
        attack: Attack,
        spell: &SpellInfo,
        clicked: Option<Entity>,
        party: &mut Party,
        save: &mut ActiveSave,
        data: &openmm_data::GameData,
        clock: &GameTime,
        rng: &mut SplitMix64,
        reactions: &mut MessageWriter<Reaction>,
    ) -> Option<String> {
        let caster = party.active;
        let c = save.party.characters[caster].empowered(clock.total_minutes());
        let skills = save.party.combat_skills(&save.npcs);
        let bonus = c.attack_bonus(data.items_table.as_ref()?, data.growth.as_ref()?, skills, true);
        let player = self.player.single().ok()?;
        let origin = player.translation;
        let shot = Shot {
            caster,
            attack,
            id: spell.index,
            bonus,
            conditions: party.members[caster].conditions,
        };
        let eye = self
            .settings
            .as_ref()
            .map_or_else(|| PlayerSettings::default().eye_height, |s| s.eye_height);
        let feet = origin - Vec3::Y * eye;
        if matches!(spell.index, 9 | 22 | 43) {
            let object = data.projectiles.get(data.projectiles.spell(spell.index)?)?;
            let forward = player.forward().with_y(0.).normalize_or_zero();
            if spell.index == 43 {
                projectile::outdoor::blossom(&mut self.commands, object, feet, forward, shot);
            } else {
                let target = self.targets.p0().nearest();
                let center = if let Some(target) = target {
                    let victims = self.targets.p1();
                    let (_, actor, at, _) = victims.actors.get(target).ok()?;
                    at.translation() - Vec3::Y * actor.sprite_half_height
                } else {
                    feet + forward * 2048.
                };
                projectile::outdoor::shower(&mut self.commands, object, center, attack.shots(), shot, rng);
            }
            return Some(spell.name.clone());
        }
        let visible = if attack.all_visible() {
            self.targets.p0().area_targets()
        } else {
            vec![]
        };
        let (target, center) = if attack.centered_on_party() {
            (None, origin)
        } else {
            let missile = data.projectiles.spell(spell.index);
            // Destroy Undead checks the victim at impact (4318F3), after spending mana.
            let (target, forward) = if missile.is_some() {
                self.targets.p0().aim(clicked, player)
            } else {
                (Some(self.targets.p0().nearest()?), Vec3::ZERO)
            };
            let point = if let Some(target) = target {
                let victims = self.targets.p1();
                let (_, _, at, _) = victims.actors.get(target).ok()?;
                Some(at.translation())
            } else {
                None
            };
            if let Some(id) = missile {
                let obj = data.projectiles.get(id)?;
                let range = f32::from(obj.speed) * obj.seconds();
                // Launch from the feet, including fan spells (423C18, 424532, 425136 and 4294E0).
                let divisor = if matches!(spell.index, 30 | 39 | 76 | 90 | 92) {
                    2.
                } else {
                    3.
                };
                let from = feet + Vec3::Y * (crate::mm6::game::player::STANDING_HEIGHT / divisor);
                if matches!(spell.index, 8 | 15 | 26 | 92) {
                    let aim = projectile::fan::aim(spell.index, forward, point.map(|at| at - from));
                    for direction in projectile::fan::directions(aim, attack.shots()) {
                        projectile::launch_party(
                            &mut self.commands,
                            data,
                            id,
                            from,
                            from + direction * range,
                            Payload::Spell(shot),
                            caster,
                        );
                    }
                } else {
                    let to = point.unwrap_or(from + forward * range);
                    projectile::launch_party(&mut self.commands, data, id, from, to, Payload::Spell(shot), caster);
                }
                return Some(spell.name.clone());
            }
            (target, point?)
        };
        self.resolve(
            shot, spell, target, center, &visible, party, save, data, clock, rng, reactions,
        )
    }
    fn resolve(
        &mut self,
        shot: Shot,
        spell: &SpellInfo,
        target: Option<Entity>,
        center: Vec3,
        visible: &[Entity],
        party: &mut Party,
        save: &mut ActiveSave,
        data: &openmm_data::GameData,
        clock: &GameTime,
        rng: &mut SplitMix64,
        reactions: &mut MessageWriter<Reaction>,
    ) -> Option<String> {
        let origin = self.player.single().ok()?.translation;
        let Shot {
            attack,
            bonus,
            conditions,
            ..
        } = shot;
        let now = clock.total_minutes();
        let Victims { mut actors, mut cover } = self.targets.p1();
        let mut report = spell.name.clone();
        let radius = attack.radius().map(f32::from).unwrap_or_default();
        let burst = data.projectiles.area_burst(shot.id);
        let missile = data.projectiles.spell(shot.id).is_some();
        // MM6 0x42988f rolls once. 0x429938 subtracts the same amount
        // directly from each victim and 0x4299a8 passes it to party healing.
        let moon_ray = attack.moon_ray_amount(|| rng.next_u64());
        for (entity, mut actor, tf, enemy) in &mut actors {
            if actor.hp <= 0 {
                continue;
            }
            if actor.effects.stoned(clock.ticks()) || (attack.undead_only() && !enemy.is_some_and(|e| e.0.undead)) {
                continue;
            }
            if attack.all_visible() {
                if !visible.contains(&entity) {
                    continue;
                }
            } else if radius > 0. {
                // 430CD3 checks actor eligibility before range, then 430DC2
                // tests sight 50 units above the feet, including bystanders.
                let at = tf.translation();
                let sight = at.with_y(at.y - actor.sprite_half_height + 50.);
                if actor.effects.incapacitated(clock.ticks())
                    || center.distance_squared(at) >= (radius + actor.collision_radius).powi(2)
                    || cover.blocked(sight, center)
                {
                    continue;
                }
            } else if Some(entity) != target {
                continue;
            }
            if let Some(id) = burst {
                projectile::flash(&mut self.commands, id, tf.translation(), 0.);
            }
            let damage = moon_ray.unwrap_or_else(|| {
                attack.damage(
                    spell,
                    enemy.map_or_else(default, |e| e.0),
                    actor.hp,
                    bonus,
                    conditions,
                    || rng.next_u64(),
                )
            });
            let hit = if moon_ray.is_none() && (missile || burst.is_some()) {
                PartyHit::SpellProjectile(damage)
            } else {
                PartyHit::Direct(damage)
            };
            actor.take_party_hit(entity, hit, enemy, &mut self.commands);
            if actor.hp == 0
                && missile
                && let Some(cue) = shot.kill_reaction(actor.max_hp, rng.next_u64())
            {
                reactions.write(cue);
            }
            if Some(entity) == target {
                report = data
                    .text
                    .get(Label::SpellHit)
                    .unwrap_or_default()
                    .replacen("%s", &spell.name, 1)
                    .replacen("%s", &actor.name, 1)
                    .replacen("%lu", &damage.to_string(), 1);
            }
        }
        if let Some(amount) = moon_ray {
            for (m, c) in party.members.iter_mut().zip(&mut save.party.characters) {
                heal(m, c, amount);
            }
        }
        if !attack.centered_on_party() && cover.blast_reaches_party(origin, center, radius) {
            for i in 0..party.members.len() {
                if SaveCharacter::can_receive_healing(party.members[i].conditions) {
                    let amount = attack.splash(|| rng.next_u64());
                    let amount = save.party.resist_spell(
                        &save.npcs,
                        i,
                        now,
                        data.growth.as_ref(),
                        spell.resistance.as_str(),
                        amount,
                        || rng.next_u64(),
                    );
                    if amount > 0 {
                        reactions.write(wound(party, save, i, amount, clock.ticks()));
                    }
                }
            }
        }
        Some(report)
    }
}

pub(crate) fn landed(
    mut arrivals: MessageReader<Arrival>,
    mut impact: Impact,
    mut party: ResMut<Party>,
    mut save: ResMut<ActiveSave>,
    assets: Res<GameAssets>,
    clock: Res<GameTime>,
    time: Res<Time>,
    mut reactions: MessageWriter<Reaction>,
    mut ui: ResMut<UiState>,
    mut random: Local<Option<SplitMix64>>,
) {
    let data = assets.data();
    for a in arrivals.read() {
        let Payload::Spell(shot) = a.payload else { continue };
        let Some(spell) = data.spells_table.as_ref().and_then(|db| db.get(shot.id)) else {
            continue;
        };
        if let Some(text) = impact.resolve(
            shot,
            spell,
            a.target,
            a.point,
            &[],
            &mut party,
            &mut save,
            data,
            &clock,
            random.get_or_insert_with(SplitMix64::seeded),
            &mut reactions,
        ) {
            ui.footer.set_status(&text, 2., time.elapsed_secs_f64());
        }
    }
}
