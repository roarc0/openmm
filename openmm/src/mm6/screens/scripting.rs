//! Screen scripting: flat action executor with Compare/Else/End control flow.
//! Screen-native actions are handled locally; `evt:` prefixed actions proxy
//! to the EVT EventQueue.

use std::collections::HashSet;

use crate::mm6::game::state::state::GameVariables;

/// Context for condition evaluation — game variables + config flags.
pub struct ScriptContext<'a> {
    pub vars: &'a GameVariables,
    /// Config flag names that are true (e.g. "skip_intro", "debug").
    pub config_flags: &'a HashSet<String>,
}

/// Parsed screen action.
#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    // Screen-native
    LoadScreen(String),
    ShowScreen(String),
    HideScreen(String),
    ShowSprite(String),
    HideSprite(String),
    NewGame(Option<String>),
    LoadGame(String),
    LoadSelectedGame,
    SaveGame,
    CancelLoad,
    ConfirmNewGame,
    ConfirmQuit,
    ConfirmTransition,
    SelectSave(usize),
    SaveScrollUp,
    SaveScrollDown,
    MoveSaveSelection(isize),
    MapBook(super::map_book::Command),
    Advanced,
    Quit,
    Journal(crate::mm6::game::ui::journal::Section),
    TurnPage(isize),
    ScrollAwards(isize),
    Resident(usize),
    House(crate::mm6::game::events::houses::HouseAction),
    NpcTopic(usize),
    Rest(crate::mm6::game::events::rest::Command),
    Skill(crate::mm6::game::events::skills::Command),
    Party(crate::mm6::game::player::party::turns::Command),
    Spell(super::spellbook::Command),
    NewsTopic,
    DayTopic,
    Hire(crate::mm6::game::ui::npc_dialogue::hire::Command),
    /// Close the active UI overlay and return to World mode.
    CloseWindow,
    /// Play a UI sound by dsounds name (e.g. "click", "spell_01").
    PlaySoundNamed(String),
    /// Play a random NPC greeting sound (peasant charge voice lines).
    GreetingSound,
    /// Enter turn-based combat mode.
    EnterTurnBattle,
    // EVT proxy — raw action string after stripping "evt:" prefix
    EvtProxy(String),
    // Control flow
    Compare(String),
    Else,
    End,
    // Database / Config
    SaveConfig(String, String),
    // Fallback
    Creation(crate::mm6::game::ui::party_creation::CreationAction),
    Unknown(String),
}

/// Parse an action string from RON into an Action enum.
pub fn parse_action(input: &str) -> Action {
    let s = input.trim();
    if s.is_empty() {
        return Action::Unknown(s.into());
    }

    use crate::mm6::game::ui::npc_dialogue::hire::Command as Hire;
    match s {
        "MapCloser()" => return Action::MapBook(super::map_book::Command::Closer),
        "MapFarther()" => return Action::MapBook(super::map_book::Command::Farther),
        "MapNorth()" => return Action::MapBook(super::map_book::Command::North),
        "MapSouth()" => return Action::MapBook(super::map_book::Command::South),
        "MapWest()" => return Action::MapBook(super::map_book::Command::West),
        "MapEast()" => return Action::MapBook(super::map_book::Command::East),
        "HireNpc()" => return Action::Hire(Hire::Join),
        "HireInfo()" => return Action::Hire(Hire::Info),
        _ => {}
    }
    if let Some(slot) = parse_string_arg(s, "Follower").and_then(|s| s.parse().ok()) {
        return Action::Hire(Hire::Follower(slot));
    }
    use crate::mm6::game::events::rest::Command as Rest;
    match s {
        "OpenRest()" => return Action::Rest(Rest::Open),
        "RestAndHeal()" => return Action::Rest(Rest::Heal),
        "WaitUntilDawn()" => return Action::Rest(Rest::Dawn),
        "WaitOneHour()" => return Action::Rest(Rest::Hour),
        "WaitFiveMinutes()" => return Action::Rest(Rest::Five),
        "ExitRest()" => return Action::Rest(Rest::Exit),
        _ => {}
    }
    use crate::mm6::game::events::skills::Command as Skill;
    for (name, ctor) in [
        ("InspectSkill", Skill::Inspect as fn(usize) -> Skill),
        ("RaiseSkill", Skill::Raise),
    ] {
        if let Some(i) = parse_string_arg(s, name).and_then(|v| v.parse().ok()) {
            return Action::Skill(ctor(i));
        }
    }
    use crate::mm6::game::player::party::turns::Command as Turn;
    if s == "Yell()" {
        return Action::Party(Turn::Yell);
    }
    if s == "Attack()" {
        return Action::Party(Turn::Attack(None));
    }
    if s == "PassTurn()" {
        return Action::Party(Turn::Pass);
    }
    if s == "NextMember()" {
        return Action::Party(Turn::Next);
    }
    for (name, ctor) in [
        ("SelectMember", Turn::Select as fn(usize) -> Turn),
        ("Portrait", Turn::Portrait),
    ] {
        if let Some(i) = parse_string_arg(s, name).and_then(|v| v.parse().ok()) {
            return Action::Party(ctor(i));
        }
    }
    use super::spellbook::Command as Spell;
    if s == "OpenSpellbook()" {
        return Action::Spell(Spell::Open);
    }
    if s == "CastReadySpell()" {
        return Action::Spell(Spell::Quick);
    }
    if s == "NextSchool()" {
        return Action::Spell(Spell::NextSchool);
    }
    if s == "ReadySpell()" {
        return Action::Spell(Spell::Ready);
    }
    for (name, ctor) in [
        ("School", Spell::School as fn(usize) -> Spell),
        ("SpellTarget", Spell::Target),
        ("SelectSpell", Spell::Select),
        ("InspectSpell", Spell::Inspect),
    ] {
        if let Some(index) = parse_string_arg(s, name).and_then(|s| s.parse().ok()) {
            return Action::Spell(ctor(index));
        }
    }
    // evt: prefix -> proxy to EVT system
    if let Some(rest) = s.strip_prefix("evt:") {
        return Action::EvtProxy(rest.to_string());
    }

    // Control flow
    if s == "Else()" {
        return Action::Else;
    }
    if s == "End()" {
        return Action::End;
    }
    if let Some(expr) = parse_string_arg(s, "Compare") {
        return Action::Compare(expr.to_string());
    }

    use crate::mm6::game::events::houses::HouseAction as H;
    for (name, ctor) in [
        ("HouseService", H::Choose as fn(usize) -> H),
        ("InspectStock", H::Inspect),
        ("BuyStock", H::Buy),
        ("ServiceItem", H::ServiceItem),
        ("InspectItem", H::InspectItem),
    ] {
        if let Some(i) = parse_string_arg(s, name).and_then(|i| i.parse().ok()) {
            return Action::House(ctor(i));
        }
    }
    if let Some(n) = parse_string_arg(s, "AmountDigit")
        .and_then(|s| s.parse::<u8>().ok())
        .filter(|n| *n < 10)
    {
        return Action::House(H::Digit(n));
    }
    if s == "ConfirmAmount()" {
        return Action::House(H::Confirm);
    }
    if s == "EraseDigit()" {
        return Action::House(H::Erase);
    }
    use crate::mm6::game::ui::journal::Section;
    if let Some(tab @ 0..=4) = parse_string_arg(s, "NoteTab").and_then(|v| v.parse::<usize>().ok()) {
        return Action::Journal(Section::NoteTab(tab));
    }
    match s {
        "NewsTopic()" => return Action::NewsTopic,
        "DayTopic()" => return Action::DayTopic,
        "QuestLog()" => return Action::Journal(Section::Quests),
        "Autonotes()" => return Action::Journal(Section::Notes),
        "NextAward()" => return Action::ScrollAwards(1),
        "PreviousAward()" => return Action::ScrollAwards(-1),
        "NextPage()" => return Action::TurnPage(1),
        "PreviousPage()" => return Action::TurnPage(-1),
        _ => {}
    }

    // Screen-native actions
    if s == "Quit()" {
        return Action::Quit;
    }
    if s == "CloseWindow()" || s == "CloseModal()" {
        return Action::CloseWindow;
    }
    if let Some(name) = parse_string_arg(s, "PlaySoundNamed") {
        return Action::PlaySoundNamed(name.to_string());
    }
    if s == "GreetingSound()" {
        return Action::GreetingSound;
    }
    if s == "EnterTurnBattle()" {
        return Action::EnterTurnBattle;
    }
    if s == "NewGame()" {
        return Action::NewGame(None);
    }
    if let Some(cfg) = parse_string_arg(s, "NewGame") {
        return Action::NewGame(Some(cfg.to_string()));
    }
    if let Some(name) = parse_string_arg(s, "LoadGame") {
        return Action::LoadGame(name.to_string());
    }
    match s {
        "SaveGame()" => return Action::SaveGame,
        "PreviousSave()" => return Action::MoveSaveSelection(-1),
        "NextSave()" => return Action::MoveSaveSelection(1),
        "CancelLoad()" => return Action::CancelLoad,
        "ConfirmNewGame()" => return Action::ConfirmNewGame,
        "Advanced()" => return Action::Advanced,
        "ConfirmTransition()" => return Action::ConfirmTransition,
        "ConfirmQuit()" => return Action::ConfirmQuit,
        _ => {}
    }
    if s == "LoadSelectedGame()" {
        return Action::LoadSelectedGame;
    }
    if let Some(i) = parse_string_arg(s, "NpcTopic").and_then(|s| s.parse().ok()) {
        return Action::NpcTopic(i);
    }
    if let Some(i) = parse_string_arg(s, "Resident").and_then(|i| i.parse().ok()) {
        return Action::Resident(i);
    }
    if let Some(idx) = parse_string_arg(s, "SelectSave")
        && let Ok(i) = idx.parse()
    {
        return Action::SelectSave(i);
    }
    if s == "SaveScrollUp()" {
        return Action::SaveScrollUp;
    }
    if s == "SaveScrollDown()" {
        return Action::SaveScrollDown;
    }
    if let Some(id) = parse_string_arg(s, "LoadScreen") {
        return Action::LoadScreen(id.to_string());
    }
    if let Some(id) = parse_string_arg(s, "ShowScreen") {
        return Action::ShowScreen(id.to_string());
    }
    if let Some(id) = parse_string_arg(s, "HideScreen") {
        return Action::HideScreen(id.to_string());
    }
    if let Some(id) = parse_string_arg(s, "ShowSprite") {
        return Action::ShowSprite(id.to_string());
    }
    if let Some(id) = parse_string_arg(s, "HideSprite") {
        return Action::HideSprite(id.to_string());
    }
    if let Some((key, val)) = parse_two_string_args(s, "SaveConfig") {
        return Action::SaveConfig(key.to_string(), val.to_string());
    }
    crate::mm6::game::ui::party_creation::CreationAction::parse(s)
        .map(Action::Creation)
        .unwrap_or_else(|| Action::Unknown(s.to_string()))
}

/// Extract string arg from `FuncName("value")`.
pub(crate) fn parse_string_arg<'a>(input: &'a str, func_name: &str) -> Option<&'a str> {
    let rest = input.strip_prefix(func_name)?.trim();
    let rest = rest.strip_prefix('(')?.strip_suffix(')')?;
    let rest = rest.trim();
    rest.strip_prefix('"')?.strip_suffix('"')
}

/// Extract two string args from `FuncName("key", "value")`.
pub(crate) fn parse_two_string_args<'a>(input: &'a str, func_name: &str) -> Option<(&'a str, &'a str)> {
    let rest = input.strip_prefix(func_name)?.trim();
    let rest = rest.strip_prefix('(')?.strip_suffix(')')?;
    let (left, right) = rest.split_once(',')?;
    let left = left.trim().strip_prefix('"')?.strip_suffix('"')?;
    let right = right.trim().strip_prefix('"')?.strip_suffix('"')?;
    Some((left, right))
}

/// Extract string + int args from `FuncName("object", 1)`.
pub(crate) fn parse_string_int_args<'a>(input: &'a str, func_name: &str) -> Option<(&'a str, i32)> {
    let rest = input.strip_prefix(func_name)?.trim();
    let rest = rest.strip_prefix('(')?.strip_suffix(')')?;
    let (left, right) = rest.split_once(',')?;
    let left = left.trim().strip_prefix('"')?.strip_suffix('"')?;
    let right = right.trim().parse::<i32>().ok()?;
    Some((left, right))
}

/// Evaluate a condition expression against script context.
/// Returns false for invalid expressions (fail-safe: skip the block).
pub fn eval_condition(expr: &str, ctx: &ScriptContext) -> bool {
    let s = expr.trim();
    if s.is_empty() {
        return false;
    }

    // Negation
    if let Some(inner) = s.strip_prefix("not ") {
        return !eval_condition(inner, ctx);
    }

    // config(key) — check config flags
    if let Some(inner) = s.strip_prefix("config(").and_then(|r| r.strip_suffix(')')) {
        return ctx.config_flags.contains(inner.trim());
    }

    // quest_bit(N)
    if let Some(inner) = s.strip_prefix("quest_bit(").and_then(|r| r.strip_suffix(')')) {
        if let Ok(n) = inner.trim().parse::<i32>() {
            return ctx.vars.has_qbit(n);
        }
        return false;
    }

    // map_var(N) op X
    if let Some(rest) = s.strip_prefix("map_var(") {
        if let Some((idx_str, after_paren)) = rest.split_once(')')
            && let Ok(idx) = idx_str.trim().parse::<usize>()
        {
            let val = ctx.vars.map_vars.get(idx).copied().unwrap_or(0);
            return eval_comparison(after_paren.trim(), val);
        }
        return false;
    }

    // gold op X
    if let Some(rest) = s.strip_prefix("gold") {
        return eval_comparison(rest.trim(), ctx.vars.gold);
    }

    // food op X
    if let Some(rest) = s.strip_prefix("food") {
        return eval_comparison(rest.trim(), ctx.vars.food);
    }

    bevy::log::warn!("unknown condition expression: '{}'", s);
    false
}

/// Evaluate "op value" against a current value. e.g. "> 50", "== 3", "!= 0".
fn eval_comparison(op_and_value: &str, current: i32) -> bool {
    let s = op_and_value.trim();
    if let Some(v) = s.strip_prefix(">=") {
        return v.trim().parse::<i32>().is_ok_and(|n| current >= n);
    }
    if let Some(v) = s.strip_prefix("<=") {
        return v.trim().parse::<i32>().is_ok_and(|n| current <= n);
    }
    if let Some(v) = s.strip_prefix("!=") {
        return v.trim().parse::<i32>().is_ok_and(|n| current != n);
    }
    if let Some(v) = s.strip_prefix("==") {
        return v.trim().parse::<i32>().is_ok_and(|n| current == n);
    }
    if let Some(v) = s.strip_prefix('>') {
        return v.trim().parse::<i32>().is_ok_and(|n| current > n);
    }
    if let Some(v) = s.strip_prefix('<') {
        return v.trim().parse::<i32>().is_ok_and(|n| current < n);
    }
    false
}

/// Walk an action string list with Compare/Else/End control flow.
/// Returns the list of actions that should be dispatched (control flow
/// keywords consumed, skipped actions excluded).
pub fn execute_actions(action_strings: &[String], ctx: &ScriptContext) -> Vec<Action> {
    let mut result = Vec::new();
    let mut condition_met = true;
    let mut in_block = false;

    for s in action_strings {
        let action = parse_action(s);
        match action {
            Action::Compare(ref expr) => {
                in_block = true;
                condition_met = eval_condition(expr, ctx);
            }
            Action::Else => {
                condition_met = !condition_met;
            }
            Action::End => {
                in_block = false;
                condition_met = true;
            }
            _ => {
                if !in_block || condition_met {
                    use crate::mm6::game::ui::journal::Section;
                    let open_journal = matches!(action, Action::Journal(Section::Quests | Section::Notes));
                    result.push(action);
                    if open_journal {
                        result.push(Action::ShowScreen("journal".into()));
                    }
                }
            }
        }
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    // -- Task 1: parse_action tests --

    #[test]
    fn parse_screen_actions() {
        assert_eq!(parse_action("Quit()"), Action::Quit);
        assert_eq!(parse_action("NewGame()"), Action::NewGame(None));
        assert_eq!(parse_action("CloseModal()"), Action::CloseWindow);
        assert_eq!(parse_action("LoadScreen(\"menu\")"), Action::LoadScreen("menu".into()));
        assert_eq!(parse_action("ShowScreen(\"hud\")"), Action::ShowScreen("hud".into()));
        assert_eq!(parse_action("HideScreen(\"hud\")"), Action::HideScreen("hud".into()));
        assert_eq!(parse_action("ShowSprite(\"icon\")"), Action::ShowSprite("icon".into()));
        assert_eq!(parse_action("HideSprite(\"icon\")"), Action::HideSprite("icon".into()));
        // Bare Hint is unknown — use evt:Hint instead
        assert!(matches!(parse_action("Hint(\"Cast Spell\")"), Action::Unknown(_)));
    }

    #[test]
    fn parse_save_config() {
        assert_eq!(
            parse_action("SaveConfig(\"skipIntro\", \"true\")"),
            Action::SaveConfig("skipIntro".into(), "true".into())
        );
        assert_eq!(
            parse_action("SaveConfig(\"debug\", \"false\")"),
            Action::SaveConfig("debug".into(), "false".into())
        );
    }

    #[test]
    fn parse_evt_proxy() {
        assert_eq!(
            parse_action("evt:PlaySound(75)"),
            Action::EvtProxy("PlaySound(75)".into())
        );
        assert_eq!(
            parse_action("evt:Hint(\"hello\")"),
            Action::EvtProxy("Hint(\"hello\")".into())
        );
    }

    #[test]
    fn parse_control_flow() {
        assert_eq!(
            parse_action("Compare(\"quest_bit(12)\")"),
            Action::Compare("quest_bit(12)".into())
        );
        assert_eq!(parse_action("Else()"), Action::Else);
        assert_eq!(parse_action("End()"), Action::End);
    }

    #[test]
    fn parse_unknown() {
        assert!(matches!(parse_action("Bogus()"), Action::Unknown(_)));
        assert!(matches!(parse_action(""), Action::Unknown(_)));
    }

    // -- helpers --

    macro_rules! ctx {
        ($vars:expr) => {{
            // Leak a static empty set — fine for tests.
            static FLAGS: std::sync::LazyLock<HashSet<String>> = std::sync::LazyLock::new(HashSet::new);
            ScriptContext {
                vars: $vars,
                config_flags: &FLAGS,
            }
        }};
    }

    // -- eval_condition tests --

    #[test]
    fn eval_quest_bit() {
        let mut vars = GameVariables::default();
        assert!(!eval_condition("quest_bit(12)", &ctx!(&vars)));
        vars.set_qbit(12);
        assert!(eval_condition("quest_bit(12)", &ctx!(&vars)));
    }

    #[test]
    fn eval_not_quest_bit() {
        let mut vars = GameVariables::default();
        assert!(eval_condition("not quest_bit(12)", &ctx!(&vars)));
        vars.set_qbit(12);
        assert!(!eval_condition("not quest_bit(12)", &ctx!(&vars)));
    }

    #[test]
    fn eval_map_var_eq() {
        let mut vars = GameVariables::default();
        vars.map_vars[3] = 5;
        let c = ctx!(&vars);
        assert!(eval_condition("map_var(3) == 5", &c));
        assert!(!eval_condition("map_var(3) == 4", &c));
        assert!(eval_condition("map_var(3) != 4", &c));
        assert!(!eval_condition("map_var(3) != 5", &c));
    }

    #[test]
    fn eval_gold_comparisons() {
        let mut vars = GameVariables::default();
        vars.gold = 100;
        let c = ctx!(&vars);
        assert!(eval_condition("gold > 50", &c));
        assert!(!eval_condition("gold > 100", &c));
        assert!(eval_condition("gold >= 100", &c));
        assert!(eval_condition("gold < 200", &c));
        assert!(!eval_condition("gold < 100", &c));
        assert!(eval_condition("gold <= 100", &c));
    }

    #[test]
    fn eval_food_comparisons() {
        let mut vars = GameVariables::default();
        vars.food = 7;
        let c = ctx!(&vars);
        assert!(eval_condition("food > 5", &c));
        assert!(eval_condition("food < 10", &c));
    }

    #[test]
    fn eval_invalid_condition() {
        let vars = GameVariables::default();
        let c = ctx!(&vars);
        assert!(!eval_condition("", &c));
        assert!(!eval_condition("nonsense", &c));
    }

    #[test]
    fn eval_config_flag() {
        let vars = GameVariables::default();
        let flags: HashSet<String> = ["skip_intro".into()].into();
        let c = ScriptContext {
            vars: &vars,
            config_flags: &flags,
        };
        assert!(eval_condition("config(skip_intro)", &c));
        assert!(!eval_condition("config(debug)", &c));
        assert!(!eval_condition("not config(skip_intro)", &c));
        assert!(eval_condition("not config(debug)", &c));
    }

    // -- execute_actions tests --

    #[test]
    fn execute_unconditional() {
        let actions = vec!["evt:Hint(\"hello\")".into(), "evt:Hint(\"world\")".into()];
        let vars = GameVariables::default();
        let result = execute_actions(&actions, &ctx!(&vars));
        assert_eq!(result.len(), 2);
        assert_eq!(result[0], Action::EvtProxy("Hint(\"hello\")".into()));
        assert_eq!(result[1], Action::EvtProxy("Hint(\"world\")".into()));
    }

    #[test]
    fn execute_compare_true() {
        let mut vars = GameVariables::default();
        vars.set_qbit(12);
        let actions = vec![
            "Compare(\"quest_bit(12)\")".into(),
            "evt:Hint(\"yes\")".into(),
            "End()".into(),
            "evt:Hint(\"always\")".into(),
        ];
        let result = execute_actions(&actions, &ctx!(&vars));
        assert_eq!(result.len(), 2);
        assert_eq!(result[0], Action::EvtProxy("Hint(\"yes\")".into()));
        assert_eq!(result[1], Action::EvtProxy("Hint(\"always\")".into()));
    }

    #[test]
    fn execute_compare_false() {
        let vars = GameVariables::default();
        let actions = vec![
            "Compare(\"quest_bit(12)\")".into(),
            "evt:Hint(\"yes\")".into(),
            "End()".into(),
            "evt:Hint(\"always\")".into(),
        ];
        let result = execute_actions(&actions, &ctx!(&vars));
        assert_eq!(result.len(), 1);
        assert_eq!(result[0], Action::EvtProxy("Hint(\"always\")".into()));
    }

    #[test]
    fn execute_compare_else() {
        let mut vars = GameVariables::default();
        vars.set_qbit(5);
        let actions = vec![
            "Compare(\"quest_bit(5)\")".into(),
            "evt:Hint(\"yes\")".into(),
            "Else()".into(),
            "evt:Hint(\"no\")".into(),
            "End()".into(),
        ];
        let result = execute_actions(&actions, &ctx!(&vars));
        assert_eq!(result.len(), 1);
        assert_eq!(result[0], Action::EvtProxy("Hint(\"yes\")".into()));

        let vars2 = GameVariables::default();
        let result2 = execute_actions(&actions, &ctx!(&vars2));
        assert_eq!(result2.len(), 1);
        assert_eq!(result2[0], Action::EvtProxy("Hint(\"no\")".into()));
    }

    #[test]
    fn execute_evt_proxy_passes_through() {
        let vars = GameVariables::default();
        let actions = vec!["evt:PlaySound(75)".into()];
        let result = execute_actions(&actions, &ctx!(&vars));
        assert_eq!(result.len(), 1);
        assert_eq!(result[0], Action::EvtProxy("PlaySound(75)".into()));
    }

    #[test]
    fn execute_config_skip() {
        let vars = GameVariables::default();
        let flags: HashSet<String> = ["skip_intro".into()].into();
        let c = ScriptContext {
            vars: &vars,
            config_flags: &flags,
        };
        let actions = vec![
            "Compare(\"config(skip_intro)\")".into(),
            "LoadScreen(\"menu\")".into(),
            "End()".into(),
        ];
        let result = execute_actions(&actions, &c);
        assert_eq!(result.len(), 1);
        assert_eq!(result[0], Action::LoadScreen("menu".into()));

        // Without the flag — block is skipped
        let result2 = execute_actions(&actions, &ctx!(&vars));
        assert!(result2.is_empty());
    }

    // -- EVT proxy tests --

    #[test]
    fn parse_evt_play_sound() {
        assert_eq!(
            parse_action("evt:PlaySound(75)"),
            Action::EvtProxy("PlaySound(75)".into())
        );
    }

    #[test]
    fn parse_evt_status_text() {
        assert_eq!(
            parse_action("evt:StatusText(\"You found it!\")"),
            Action::EvtProxy("StatusText(\"You found it!\")".into())
        );
    }

    #[test]
    fn parse_evt_hint() {
        assert_eq!(
            parse_action("evt:Hint(\"Cast Spell\")"),
            Action::EvtProxy("Hint(\"Cast Spell\")".into())
        );
    }

    #[test]
    fn compare_blocks_evt_proxy() {
        let vars = GameVariables::default();
        let actions = vec![
            "Compare(\"quest_bit(99)\")".into(),
            "evt:PlaySound(75)".into(),
            "End()".into(),
        ];
        let result = execute_actions(&actions, &ctx!(&vars));
        assert!(result.is_empty());
    }
}
