//! Native book coordinates, saved school tabs and per-character quick spells.
use super::{PropertyRegistry, PropertySource, REF_H, REF_W, runtime::ScreenLayers, ui_assets::UiAssets};
use crate::{
    assets::GameAssets,
    game::{save::ActiveSave, ui::UiState},
    system::config::GameConfig,
};
use bevy::prelude::*;
use openmm_data::save::character::{PER_SCHOOL, SaveCharacter};

#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub(crate) enum Command {
    Open,
    Caster(usize),
    School(usize),
    Select(usize),
    Inspect(usize),
    Ready,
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
fn spell_id(member: &SaveCharacter, slot: usize) -> Option<usize> {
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
pub(super) fn update(
    mut commands: MessageReader<Command>,
    mut book: Local<Book>,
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
    if layers.input_screen("spellbook").is_none() {
        commands.clear();
        return;
    }
    let data = assets.data();
    let mut redraw = layers.is_changed() || save.is_changed();
    for &command in commands.read() {
        let index = book.caster;
        let member = &save.party.characters[index];
        match command {
            Command::Open => {
                book.caster = save
                    .party
                    .characters
                    .iter()
                    .position(|c| c.spell_page().is_some())
                    .unwrap_or_default();
                book.selected = None;
            }
            Command::Caster(i) if i < 4 => {
                book.caster = i;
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
                    let skill = member.school_skill((id - 1) / PER_SCHOOL);
                    let cost = if skill & 128 != 0 {
                        spell.sp_cost_master
                    } else if skill & 64 != 0 {
                        spell.sp_cost_expert
                    } else {
                        spell.sp_cost_normal
                    };
                    ui.footer
                        .set_status(&format!("{}   {} SP", spell.name, cost), 2., time.elapsed_secs_f64());
                }
                if matches!(command, Command::Inspect(_)) {
                    continue;
                }
                book.selected = Some(id);
            }
            Command::Ready => {
                let id = book.selected.take().unwrap_or_default();
                if save.party.characters[index].set_ready_spell(id) {
                    ui.footer.dismiss_status();
                }
            }
            _ => continue,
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
    labels.names[0] = member.name.clone();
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
                        labels.colors[slot] = if book.selected == Some(id) {
                            "red"
                        } else if member.ready_spell() == id {
                            "blue"
                        } else {
                            "black"
                        }
                        .into();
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
