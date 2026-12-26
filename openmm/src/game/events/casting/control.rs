use super::*;
use openmm_data::{assets::monsters::resist::Damage, save::character::RECOVERY_PER_SECOND};

impl impact::Impact<'_, '_> {
    pub(super) fn control(
        &mut self,
        id: usize,
        level: i16,
        rank: usize,
        clock: &GameTime,
        rng: &mut SplitMix64,
    ) -> bool {
        let targets = if matches!(id, 52 | 62 | 80 | 91) {
            self.targets.p0().visible()
        } else {
            let Some(target) = self.targets.p0().nearest() else {
                return false;
            };
            vec![target]
        };
        let origin = self.player.single().ok().map(|p| p.translation);
        let mut victims = self.targets.p1();
        for entity in targets {
            let Ok((_, mut actor, at, enemy)) = victims.get_mut(entity) else {
                continue;
            };
            let defense = enemy.map_or_else(default, |e| e.0);
            if (id == 52 && !defense.undead) || (id == 62 && defense.undead) {
                continue;
            }
            if id == 34 {
                if defense.accepts_magic(rng.next_u64()) {
                    // 4319be adds recovery ticks, separate from the push impulse.
                    let delay = 10 + level * if rank == 0 { 2 } else { 4 };
                    actor.attack_timer += f32::from(delay) / RECOVERY_PER_SECOND;
                    // 431A12–431A65 scales the capped impulse by 50.
                    if let Some(from) = origin {
                        actor.knockback = (at.translation() - from).with_y(0.).normalize_or_zero() * 500.;
                    }
                }
            } else {
                actor
                    .effects
                    .control(id, level, rank, clock.ticks(), defense, || rng.next_u64());
            }
        }
        true
    }
    pub(super) fn armageddon(&mut self, damage: i16, clock: &GameTime, rng: &mut SplitMix64) {
        for (entity, mut actor, _, enemy) in &mut self.targets.p1() {
            if actor.hp <= 0 || actor.effects.stoned(clock.ticks()) {
                continue;
            }
            let amount = enemy.map_or(damage, |e| e.0.resist(Damage::Magic, damage, || rng.next_u64()));
            if amount > 0 {
                actor.effects.break_charm();
                actor.hp = actor.hp.saturating_sub(amount).max(0);
                if actor.hp == 0 {
                    self.kills.write(KillActorEvent(entity));
                }
            }
        }
    }
}
