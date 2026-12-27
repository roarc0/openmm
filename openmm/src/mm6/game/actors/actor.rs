//! Actor entity: NPCs and monsters.

use bevy::prelude::*;

/// Minimum horizontal collision radius used for actor movement against world geometry.
pub const MIN_ACTOR_COLLISION_RADIUS: f32 = 20.0;
/// Scale applied to sprite width when deriving actor collision radius.
///
/// Sprites often include transparent side padding, so full half-width tends to
/// overestimate the physical body footprint.
pub const ACTOR_COLLISION_RADIUS_SCALE: f32 = 0.5;

/// Compute actor collision radius from sprite quad width.
#[inline]
pub fn collision_radius_from_sprite_width(sprite_width: f32) -> f32 {
    (sprite_width * 0.5 * ACTOR_COLLISION_RADIUS_SCALE).max(MIN_ACTOR_COLLISION_RADIUS)
}

pub use openmm_data::assets::monsters::behavior::Temperament as MonsterAiType;

/// Unified NPC/monster actor component.
#[derive(Component)]
pub struct Actor {
    pub(crate) attributes: u32,
    pub(crate) fleeing: bool,
    pub(crate) missile_user: bool,
    pub(crate) sight_blocked: bool,
    pub(super) route: super::ai::Route,
    pub(crate) decision_delay: f32,
    pub(crate) winding: Option<openmm_data::assets::monsters::combat::Choice>,
    pub(crate) pending_loot: Option<(openmm_data::save::inventory::rewards::LootItem, bool)>,
    pub(crate) credited: bool,
    pub name: String,
    pub hp: i16,
    pub max_hp: i16,
    pub effects: openmm_data::assets::ddm::effects::ActorEffects,
    pub move_speed: f32,
    pub initial_position: Vec3,
    pub guarding_position: Vec3,
    pub tether_distance: f32,
    pub wander_timer: f32,
    pub wander_target: Vec3,
    pub facing_yaw: f32,
    pub hostile: bool,
    /// Sound IDs: [attack, die, got_hit, fidget]. Use `ActorSoundSlot` for indexing.
    pub sound_ids: [u16; 4],
    /// Seconds until next fidget sound attempt.
    pub fidget_timer: f32,
    /// Melee attack reach in Bevy world units. 0 = no melee attack.
    pub attack_range: f32,
    /// Seconds until this actor's next attack attempt.
    pub attack_timer: f32,
    pub(crate) hit_remaining: f32,
    pub(crate) knockback: Vec3,
    /// Seconds remaining in the current attack animation. 0 = not attacking.
    pub attack_anim_remaining: f32,
    /// Index in the DDM actors array (0-based). -1 for non-DDM actors (ODM spawn groups).
    /// Used by ToggleActorFlag to target a specific actor.
    pub ddm_id: i32,
    /// Faction group ID from DDM (0 = none). Used by ToggleActorGroupFlag / ChangeGroup.
    pub group_id: i32,
    /// Aggro detection radius in world units. 0 = passive (won't aggro).
    pub aggro_range: f32,
    /// Attack recovery in seconds. Minimum time between attacks.
    pub recovery_secs: f32,
    /// Half the sprite quad height in world units. Used to snap Y to terrain surface.
    pub sprite_half_height: f32,
    /// Horizontal collision radius in world units.
    ///
    /// This forms a cylinder footprint in XZ against world collision so wide
    /// sprites don't clip through BSP models with only their center line.
    pub collision_radius: f32,
    /// Whether this monster can fly. Flying actors are not terrain-snapped during movement.
    pub can_fly: bool,
    /// Vertical velocity in world units/sec. Applied by the gravity system when airborne.
    pub vertical_velocity: f32,
    /// AI behaviour type from monsters.txt.
    pub ai_type: MonsterAiType,
    /// Cached steering detour angle (radians, relative to base heading) from the last
    /// blocked frame. `None` means no cache — try the direct path fresh. When set, the
    /// steering probe tries this offset first so a monster hugging a wall doesn't need
    /// to re-probe every frame while rounding the same obstacle.
    pub cached_steer_offset: Option<f32>,
}

/// Parameters for constructing an [`Actor`] via [`Actor::new`].
/// Caller supplies only the varying fields; shared fields (timer seeds, sentinels) are
/// computed by the constructor.
pub struct ActorParams {
    pub name: String,
    pub hp: i16,
    pub move_speed: f32,
    pub position: Vec3,
    pub hostile: bool,
    pub sound_ids: [u16; 4],
    pub tether_distance: f32,
    pub attack_range: f32,
    pub ddm_id: i32,
    pub group_id: i32,
    pub aggro_range: f32,
    pub recovery_secs: f32,
    pub sprite_half_height: f32,
    pub collision_radius: f32,
    pub can_fly: bool,
    pub ai_type: MonsterAiType,
}

#[test]
fn melee_reach_uses_feet_instead_of_sprite_and_camera_height() {
    let a = Vec3::new(0., 20., 0.);
    let b = Vec3::new(16., 170., 0.);
    assert_eq!(feet_delta(a, 20., b, 170.), Vec3::new(-16., 0., 0.));
    assert_eq!(feet_delta(a, 20., b, 70.).y, -100.);
}

fn feet_delta(actor: Vec3, half_height: f32, player: Vec3, eye_height: f32) -> Vec3 {
    actor - player + Vec3::Y * (eye_height - half_height)
}
impl Actor {
    /// EVT can switch a peaceful actor to combat even if its native
    /// acquisition range was zero. Keep that actor able to reacquire the party.
    pub(crate) fn set_hostile(&mut self, hostile: bool) {
        self.hostile = hostile;
        if hostile && self.aggro_range == 0. {
            self.aggro_range = openmm_data::assets::monsters::behavior::PURSUIT;
        }
    }

    /// Compare positions at ground level. Sprite origins are at their centres,
    /// while the party transform is at eye level.
    pub(crate) fn party_delta(&self, pos: Vec3, player: Vec3, eye_height: f32) -> Vec3 {
        feet_delta(pos, self.sprite_half_height, player, eye_height)
    }

    pub(super) fn reach_radius(&self) -> f32 {
        (self.attack_range - openmm_data::assets::monsters::behavior::MELEE).max(0.)
    }

    pub(crate) fn party_distance(&self, pos: Vec3, player: Vec3, eye: f32) -> f32 {
        openmm_data::assets::monsters::combat::combat_distance(
            self.integer_delta(pos, player, eye),
            self.reach_radius().round() as u16,
        ) as f32
    }

    pub(super) fn integer_delta(&self, pos: Vec3, player: Vec3, eye: f32) -> [u32; 3] {
        let actor_feet = (pos - Vec3::Y * self.sprite_half_height).as_ivec3();
        let party_feet = (player - Vec3::Y * eye).as_ivec3();
        (actor_feet - party_feet).abs().as_uvec3().to_array()
    }

    pub(super) fn in_party_melee_reach(&self, pos: Vec3, player: Vec3, eye: f32) -> bool {
        openmm_data::assets::monsters::combat::party_melee_reaches(
            self.integer_delta(pos, player, eye),
            self.reach_radius().round() as u16,
        )
    }

    /// 0x401117 and 0x401399 build the real-time proximity list using
    /// 0x445420. Turn movement uses the same approximation at 0x4074BE.
    pub(super) fn proximity_distance(&self, pos: Vec3, player: Vec3, eye: f32) -> f32 {
        let delta = self.integer_delta(pos, player, eye);
        (openmm_data::utils::approximate_distance(delta) as f32 - self.reach_radius()).max(0.)
    }

    /// Construct an [`Actor`] from [`ActorParams`].
    /// Timer fields (wander_timer, fidget_timer) are deterministically
    /// seeded from the spawn position so nearby actors don't synchronise their behaviour.
    pub fn new(p: ActorParams) -> Self {
        let pos = p.position;
        Self {
            name: p.name,
            attributes: 0,
            fleeing: false,
            missile_user: false,
            sight_blocked: false,
            route: default(),
            decision_delay: 0.,
            winding: None,
            pending_loot: None,
            credited: false,
            hp: p.hp,
            max_hp: p.hp,
            effects: Default::default(),
            move_speed: p.move_speed,
            initial_position: pos,
            guarding_position: pos,
            tether_distance: p.tether_distance,
            wander_timer: (pos.x * 0.011 + pos.z * 0.017).abs().fract() * 4.0,
            wander_target: pos,
            facing_yaw: 0.0,
            hostile: p.hostile,
            sound_ids: p.sound_ids,
            fidget_timer: (pos.x * 0.013 + pos.z * 0.019).abs().fract() * 15.0 + 5.0,
            attack_range: p.attack_range,
            attack_timer: 0.,
            hit_remaining: 0.,
            knockback: Vec3::ZERO,
            attack_anim_remaining: 0.0,
            ddm_id: p.ddm_id,
            group_id: p.group_id,
            aggro_range: p.aggro_range,
            recovery_secs: p.recovery_secs,
            sprite_half_height: p.sprite_half_height,
            collision_radius: p.collision_radius.max(MIN_ACTOR_COLLISION_RADIUS),
            can_fly: p.can_fly,
            vertical_velocity: 0.0,
            ai_type: p.ai_type,
            cached_steer_offset: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collision_radius_scales_sprite_width() {
        // 200px quad width -> 100 half-width -> 50 after scale.
        assert_eq!(collision_radius_from_sprite_width(200.0), 50.0);
    }

    #[test]
    fn collision_radius_has_minimum_floor() {
        assert_eq!(collision_radius_from_sprite_width(20.0), MIN_ACTOR_COLLISION_RADIUS);
    }
}

impl Actor {
    /// Resume the outstanding part of an imported attack, without a second
    /// start cue or resetting recovery. OpenMM snapshots take precedence.
    pub(crate) fn resume_native_action(
        &mut self,
        action: openmm_data::assets::provider::actors::SavedAction,
        combat: openmm_data::assets::monsters::combat::Combat,
        mode: &mut super::MonsterAiMode,
    ) {
        use openmm_data::{
            assets::{
                AIState,
                monsters::combat::{Attack, Choice},
            },
            save::character::RECOVERY_PER_SECOND,
        };
        if self.hp <= 0 || !self.hostile {
            return;
        }
        let remaining = f32::from(action.remaining) / RECOVERY_PER_SECOND;
        self.attack_timer = action.recovery as f32 / RECOVERY_PER_SECOND;
        let missile = |choice| matches!(combat.weapon(choice), Some(Attack::Projectile(_)));
        self.winding = match action.state {
            AIState::AttackingMelee => [Choice::Primary, Choice::Secondary]
                .into_iter()
                .find(|&choice| matches!(combat.weapon(choice), Some(Attack::Melee(_)))),
            AIState::AttackingRanged1 if missile(Choice::Primary) => Some(Choice::Primary),
            AIState::AttackingRanged2 if missile(Choice::Secondary) => Some(Choice::Secondary),
            AIState::AttackingRanged3 if combat.spell.is_some() => Some(Choice::Spell),
            AIState::Stunned => {
                self.hit_remaining = remaining;
                None
            }
            AIState::Pursuing => {
                *mode = super::MonsterAiMode::Aggro;
                None
            }
            _ => None,
        };
        if self.winding.is_some() {
            self.attack_anim_remaining = remaining;
            *mode = super::MonsterAiMode::Aggro;
        }
    }
}
