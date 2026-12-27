//! The control strip keeps the original shortcuts, hints and actions.
use super::super::ImageElement;

pub(super) fn place(img: &mut ImageElement) {
    let (position, size, texture) = match img.id.as_str() {
        "follower_0" | "follower_1" => {
            img.position = (597., if img.id == "follower_0" { 139. } else { 190. });
            img.size = (35., 46.);
            return;
        }
        "icons/BUTTREF" => ((9., 444.), (22., 27.), "modern/reference"),
        "icons/BUTTBK2" => ((36., 444.), (22., 27.), "modern/notes"),
        "icons/BUTTBK1" => ((63., 444.), (22., 27.), "modern/quests"),
        "icons/BUTTCAST" => ((90., 444.), (22., 27.), "modern/magic"),
        "icons/BUTTMENU" => ((118., 445.), (20., 25.), "modern/options"),
        "icons/BUTTCAMP" => ((518., 431.), (31., 38.), "modern/camp"),
        _ => return,
    };
    img.position = position;
    img.size = size;
    img.hit_area = None;
    img.states.remove("clicked");
    if let Some(state) = img.states.get_mut("default") {
        state.texture = texture.into();
    }
}
