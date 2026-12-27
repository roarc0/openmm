//! One pending outdoor blast per party. The daily charge belongs to its caster.
use super::ActiveSave;
use std::time::Duration;

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub(super) struct Armageddon {
    remaining: Duration,
    damage: i16,
}

impl ActiveSave {
    pub(crate) fn armageddon_remaining(&self) -> Option<Duration> {
        self.session.armageddon.as_ref().map(|blast| blast.remaining)
    }

    pub(crate) fn begin_armageddon(&mut self, caster: usize, limit: u8, damage: i16) -> bool {
        // 429A31 checks daily uses and the shared timer before charging.
        if self.session.armageddon.is_some() || !self.party.characters[caster].use_armageddon(limit) {
            return false;
        }
        self.session.armageddon = Some(Armageddon {
            // 429A58 writes 256 units of the 128 Hz event timer.
            remaining: Duration::from_secs(2),
            damage,
        });
        true
    }

    pub(crate) fn advance_armageddon(&mut self, elapsed: Duration) -> Option<i16> {
        let blast = self.session.armageddon.as_mut()?;
        blast.remaining = blast.remaining.saturating_sub(elapsed);
        if !blast.remaining.is_zero() {
            return None;
        }
        self.session.armageddon.take().map(|b| b.damage)
    }
}

#[test]
#[ignore = "installed MM6 campaign template"]
fn armageddon_is_shared_persistent_and_map_local() {
    let mut save = ActiveSave::from_file(super::slots::new_game_template()).unwrap();
    assert!(save.begin_armageddon(0, 1, 55));
    assert!(!save.begin_armageddon(1, 1, 70));
    assert_eq!(save.advance_armageddon(Duration::from_millis(1500)), None);
    save.session = ron::from_str(&ron::to_string(&save.session).unwrap()).unwrap();
    assert_eq!(save.advance_armageddon(Duration::from_millis(499)), None);
    assert_eq!(save.advance_armageddon(Duration::from_millis(1)), Some(55));
    assert_eq!(save.advance_armageddon(Duration::from_secs(2)), None);
    assert!(!save.begin_armageddon(0, 1, 55));
    assert!(save.begin_armageddon(1, 1, 70));
    save.update_map(&openmm_data::utils::MapName::try_from("d01.blv").unwrap());
    assert_eq!(save.advance_armageddon(Duration::from_secs(3)), None);
}
