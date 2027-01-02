//! Native book coordinates, saved school tabs and per-character quick spells.
use super::{PropertyRegistry, PropertySource, REF_H, REF_W, runtime::ScreenLayers, ui_assets::UiAssets};
use crate::mm6::game::player::party::turns::Command as Turn;
use crate::mm6::{
    assets::GameAssets,
    game::{save::ActiveSave, ui::UiState},
    system::config::GameConfig,
};
use bevy::prelude::*;
use openmm_data::save::character::{PER_SCHOOL, SaveCharacter};

#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub(crate) enum Command {
    Open,

    School(usize),
    NextSchool,
    Select(usize),
    Inspect(usize),
    Ready,
    Quick,
    Target(usize),
}
#[derive(Default)]
pub(super) struct Book {
    caster: usize,
    selected: Option<usize>,
}
#[derive(Component)]
pub(super) enum Art {
    Tab(usize),
    Icon(usize),
}

// MM6 0x40dec7 gives a selected quick spell its own color.
fn spell_color(selected: bool, quick: bool) -> &'static str {
    match (selected, quick) {
        (true, true) => "#eb0fff",
        (true, false) => "#ff0f0f",
        (false, true) => "#0f0fff",
        (false, false) => "black",
    }
}

#[test]
fn spell_labels_distinguish_selected_and_quick() {
    assert_eq!(spell_color(false, false), "black");
    assert_eq!(spell_color(false, true), "#0f0fff");
    assert_eq!(spell_color(true, false), "#ff0f0f");
    assert_eq!(spell_color(true, true), "#eb0fff");
}

#[derive(Default)]
struct Labels {
    names: [String; 12],
    colors: [String; 12],
}
impl PropertySource for Labels {
    fn source_name(&self) -> &str {
        "spell"
    }
    fn resolve(&self, key: &str) -> Option<String> {
        let (kind, slot) = key.split_once('_')?;
        let i = slot.parse::<usize>().ok()?;
        match kind {
            "name" => self.names.get(i).cloned(),
            "color" => self.colors.get(i).cloned(),
            _ => None,
        }
    }
}
pub(super) fn spell_id(member: &SaveCharacter, slot: usize) -> Option<usize> {
    if !(1..=PER_SCHOOL).contains(&slot) {
        return None;
    }
    let id = member.spell_page()? * PER_SCHOOL + slot;
    member.knows_spell(id).then_some(id)
}

#[test]
fn book_rejects_slots_outside_the_open_school() {
    let mut c = SaveCharacter::parse(&[0; openmm_data::save::character::CHARACTER_SIZE]);
    c.skills[13] = 1;
    c.initialize_spells();
    assert_eq!(spell_id(&c, 1), Some(12));
    for slot in [0, 2, 12, usize::MAX] {
        assert_eq!(spell_id(&c, slot), None);
    }
}
fn cycle_school(member: &mut SaveCharacter) -> bool {
    use openmm_data::save::character::SCHOOLS;
    let Some(page) = member.spell_page() else { return false };
    (1..=SCHOOLS).any(|offset| member.select_school((page + offset) % SCHOOLS))
}

fn affordable_quick_spell(
    table: &openmm_data::assets::spells::casting::CastingTable,
    member: &SaveCharacter,
    sp: i16,
) -> Option<usize> {
    let id = member.ready_spell();
    (id != 0 && table.prepare(member, id).is_some_and(|cast| cast.cost <= sp)).then_some(id)
}

pub(super) fn update(
    mut commands: MessageReader<Command>,
    mut reactions: MessageWriter<crate::mm6::game::events::reactions::Reaction>,
    (mut casting, mut attacks): (
        MessageWriter<crate::mm6::game::events::casting::Command>,
        MessageWriter<Turn>,
    ),
    mut book: Local<Book>,
    party: Res<crate::mm6::game::player::party::Party>,
    layers: Res<ScreenLayers>,
    mut save: ResMut<ActiveSave>,
    assets: Res<GameAssets>,
    mut registry: ResMut<PropertyRegistry>,
    mut ui: ResMut<UiState>,
    time: Res<Time>,
    mut textures: ResMut<UiAssets>,
    mut images: ResMut<Assets<Image>>,
    cfg: Res<GameConfig>,
    mut nodes: Query<(&Art, &mut ImageNode, &mut Node, &mut Visibility)>,
) {
    use crate::mm6::game::events::casting::Command as Cast;
    if layers.input_screen("spellbook").is_none() {
        for &command in commands.read() {
            match (command, layers.top_modal_id()) {
                (Command::Quick, None | Some("turnbattle")) => {
                    let caster = party.active;
                    let member = &save.party.characters[caster];
                    if member.recovery_delay > 0 || !party.capable(caster) {
                        continue;
                    }
                    // MM6 0x42B167 branches to the common attack at 0x42B252.
                    if let Some(id) = affordable_quick_spell(&assets.data().casting, member, party.members[caster].sp) {
                        casting.write(Cast::Begin { caster, id });
                    } else {
                        attacks.write(Turn::Attack(None));
                    }
                }
                (Command::Target(i), Some("spell_target")) => {
                    casting.write(Cast::Target(i));
                }
                _ => {}
            }
        }
        return;
    }
    let data = assets.data();
    let mut redraw = layers.is_changed() || save.is_changed();
    if book.caster != party.active {
        book.caster = party.active;
        book.selected = None;
        redraw = true;
    }
    for &command in commands.read() {
        let index = book.caster;
        let member = &save.party.characters[index];
        match command {
            Command::Open => {
                book.selected = None;
            }
            Command::NextSchool => {
                if !cycle_school(&mut save.party.characters[index]) {
                    continue;
                }
                book.selected = None;
            }
            Command::School(i) => {
                if !save.party.characters[index].select_school(i) {
                    continue;
                }
                book.selected = None;
            }
            Command::Select(slot) | Command::Inspect(slot) => {
                let Some(id) = spell_id(member, slot) else {
                    continue;
                };
                if let Some(spell) = data.spells_table.as_ref().and_then(|t| t.get(id as u16)) {
                    let Some(cast) = data.casting.prepare(member, id) else {
                        continue;
                    };
                    let cost = cast.cost;
                    ui.footer
                        .set_status(&format!("{}   {} SP", spell.name, cost), 2., time.elapsed_secs_f64());
                }
                if matches!(command, Command::Inspect(_)) {
                    continue;
                }
                if book.selected == Some(id) {
                    casting.write(Cast::Begin { caster: index, id });
                } else {
                    book.selected = Some(id);
                }
            }
            Command::Quick | Command::Target(_) => continue,
            Command::Ready => {
                let id = book.selected.take().unwrap_or_default();
                if save.party.characters[index].set_ready_spell(id) {
                    if id != 0 {
                        use crate::mm6::game::events::reactions::{Kind, Reaction};
                        reactions.write(Reaction {
                            member: index,
                            kind: Kind::Animation(openmm_data::assets::spells::casting::READY_REACTION),
                        });
                    }
                    ui.footer.dismiss_status();
                }
            }
        }
        redraw = true;
    }
    if !redraw {
        return;
    }
    let member = &save.party.characters[book.caster];
    let school = member.spell_page();
    let layout = school.and_then(|i| data.interface.schools.get(i));
    let mut labels = Labels::default();
    for (art, mut image, mut node, mut vis) in &mut nodes {
        *vis = Visibility::Hidden;
        let (name, x, y) = match *art {
            Art::Tab(i) if member.school_skill(i) > 0 => {
                let active = Some(i) == school;
                (
                    format!("TAB{}{}", i + 1, if active { "B" } else { "A" }),
                    if active { 414 } else { 421 },
                    13 + i * 35,
                )
            }
            Art::Icon(slot) => {
                let Some(layout) = layout else {
                    continue;
                };
                if slot != 0 {
                    let Some(id) = spell_id(member, slot) else {
                        continue;
                    };
                    if let Some(spell) = data.spells_table.as_ref().and_then(|t| t.get(id as u16)) {
                        labels.names[slot] = spell.short_name.clone();
                        labels.colors[slot] = spell_color(book.selected == Some(id), member.ready_spell() == id).into();
                    }
                }
                let (x, y) = layout.icons[slot];
                (format!("{}{:03}", layout.prefix, slot), x as usize, y as usize)
            }
            _ => continue,
        };
        let Some(handle) = super::load_texture_with_transparency(
            &format!("icons/{name}"),
            "cyan",
            &mut textures,
            &assets,
            &mut images,
            &cfg,
        ) else {
            continue;
        };
        let Some(texture) = images.get(&handle) else {
            continue;
        };
        let size = texture.size_f32();
        node.left = Val::Percent(x as f32 / REF_W * 100.);
        node.top = Val::Percent(y as f32 / REF_H * 100.);
        node.width = Val::Percent(size.x / REF_W * 100.);
        node.height = Val::Percent(size.y / REF_H * 100.);
        image.image = handle;
        *vis = Visibility::Inherited;
    }
    registry.register(Box::new(labels));
}

#[test]
#[ignore = "uses installed Flame Arrow costs"]
fn quick_spell_requires_a_readied_spell_and_enough_mana() {
    let mut app = crate::mm6::game::events::casting::learned_spell(12, 301, 2, 20);
    let mut save = app.world_mut().resource_mut::<ActiveSave>();
    let member = &mut save.party.characters[0];
    assert!(member.set_ready_spell(2));
    let member = &app.world().resource::<ActiveSave>().party.characters[0];
    let table = &app.world().resource::<GameAssets>().data().casting;
    let cost = table.prepare(member, 2).unwrap().cost;
    assert_eq!(affordable_quick_spell(table, member, cost), Some(2));
    assert_eq!(affordable_quick_spell(table, member, cost - 1), None);
    let blank = SaveCharacter::parse(&[0; openmm_data::save::character::CHARACTER_SIZE]);
    assert_eq!(affordable_quick_spell(table, &blank, 100), None);
}

#[test]
fn tab_visits_only_studied_schools_and_wraps() {
    let mut member = SaveCharacter::parse(&[0; openmm_data::save::character::CHARACTER_SIZE]);
    assert!(!cycle_school(&mut member));
    member.skills[13] = 1;
    member.skills[20] = 2;
    assert!(member.select_school(1));
    for page in [8, 1] {
        assert!(cycle_school(&mut member));
        assert_eq!(member.spell_page(), Some(page));
    }
}
