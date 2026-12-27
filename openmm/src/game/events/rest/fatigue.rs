//! Apply crossed 03:00 boundaries after the clock moves, including accelerated waits.
use super::*;
use crate::game::player::party::creation::SplitMix64;
use openmm_data::save::character::SaveCharacter;

#[derive(SystemParam)]
pub(crate) struct Feedback<'w> {
    layers: Res<'w, ScreenLayers>,
    actions: MessageWriter<'w, ScreenActions>,
    ui: ResMut<'w, UiState>,
    time: Res<'w, Time>,
}

pub(crate) fn update(
    mut clock: ResMut<GameTime>,
    mut party: ResMut<Party>,
    mut save: ResMut<ActiveSave>,
    mut world: ResMut<WorldState>,
    assets: Res<GameAssets>,
    Feedback {
        layers,
        mut actions,
        mut ui,
        time,
    }: Feedback,
) {
    if !clock.fatigue_due() {
        return;
    }
    let mut rng = SplitMix64::seeded();
    let before = party.members.each_ref().map(|m| m.conditions);
    let p = &mut save.party;
    p.food = world.game_vars.food;
    for (m, c) in party.members.iter().zip(&mut p.characters) {
        c.hp = m.hp.into();
        c.sp = m.sp.into();
        c.stat_bonuses = m.attr_bonuses;
        c.resistance_bonuses = m.resistance_bonuses;
        c.sync_conditions(m.conditions, clock.total_minutes());
    }
    for at in clock.take_fatigue_checks() {
        p.missed_rest(at, || rng.index(100) as u8);
        if p.characters
            .iter()
            .all(|c| !SaveCharacter::can_receive_healing(c.condition_mask()))
        {
            break;
        }
    }
    world.game_vars.food = p.food;
    let mut changes = Vec::new();
    for ((m, c), old) in party.members.iter_mut().zip(&p.characters).zip(before) {
        m.hp = c.hp as i16;
        m.sp = c.sp as i16;
        m.conditions = c.condition_mask();
        m.attr_bonuses = c.stat_bonuses;
        m.resistance_bonuses = c.resistance_bonuses;
        if p.days_awake() > 3
            && let Some((hp, sp)) = assets.data().growth.as_ref().and_then(|g| g.maxima(c))
        {
            m.max_hp = hp;
            m.max_sp = sp;
        }
        let added = m.conditions & !old;
        if added != 0 {
            changes.push(format!("{} — {}", m.name, assets.data().text.condition(added)));
        }
    }
    if !changes.is_empty() {
        ui.footer.set_status(&changes.join(", "), 4., time.elapsed_secs_f64());
    }
    // Let the normal defeat handler take over even if the player is still waiting.
    if layers.top_modal_id() == Some(PANEL)
        && party
            .members
            .iter()
            .all(|m| !SaveCharacter::can_receive_healing(m.conditions))
    {
        actions.write(ScreenActions {
            actions: vec!["CloseWindow()".into()],
        });
    }
}
