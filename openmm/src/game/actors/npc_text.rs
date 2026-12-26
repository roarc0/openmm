//! NPC dialogue text substitution — expands %01..%XX placeholders in greeting
//! and dialogue strings from npcbtb/proftext.
//!
use openmm_data::utils::time;

#[derive(Default)]
pub struct SubstitutionContext<'a> {
    pub npc_name: &'a str,
    pub hour: u32,
    pub player: &'a str,
    pub male: bool,
    pub profession: &'a str,
    pub cost: u32,
}

/// Expand only the original tokens, never user-supplied names.
pub fn substitute_npc_text(text: &str, ctx: &SubstitutionContext<'_>) -> String {
    let mut result = String::with_capacity(text.len());
    let mut parts = text.split('%');
    result.push_str(parts.next().unwrap_or_default());
    for part in parts {
        let Some((token, rest)) = part.split_at_checked(2) else {
            result.push('%');
            result.push_str(part);
            continue;
        };
        match token {
            "01" => result.push_str(ctx.npc_name),
            "02" => result.push_str(ctx.player),
            "04" => result.push_str(&ctx.cost.to_string()),
            "05" => result.push_str(time::time_of_day_word(ctx.hour)),
            "06" => result.push_str(if ctx.male { "sir" } else { "madam" }),
            "14" => result.push_str(ctx.profession),
            "17" => result.push_str(&(ctx.cost / 100).to_string()),
            _ => {
                result.push('%');
                result.push_str(token);
            }
        }
        result.push_str(rest);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use openmm_data::utils::time;

    #[test]
    fn substitute_npc_name() {
        let ctx = SubstitutionContext {
            npc_name: "Alice",
            hour: 10,
            ..Default::default()
        };
        assert_eq!(
            substitute_npc_text("I'm %01. Pleased to meet you!", &ctx),
            "I'm Alice. Pleased to meet you!"
        );
    }

    #[test]
    fn substitute_time_of_day() {
        let ctx = SubstitutionContext {
            npc_name: "Bob",
            hour: 9,
            ..Default::default()
        };
        assert_eq!(substitute_npc_text("Good %05!", &ctx), "Good morning!");

        let evening_ctx = SubstitutionContext {
            npc_name: "Bob",
            hour: 19,
            ..Default::default()
        };
        assert_eq!(
            substitute_npc_text("Nice %05, isn't it?", &evening_ctx),
            "Nice evening, isn't it?"
        );
    }

    #[test]
    fn substitute_combined() {
        let ctx = SubstitutionContext {
            npc_name: "Carol",
            hour: 14,
            ..Default::default()
        };
        assert_eq!(substitute_npc_text("Good %05! I'm %01.", &ctx), "Good day! I'm Carol.");
    }

    #[test]
    fn unknown_codes_preserved() {
        let ctx = SubstitutionContext {
            npc_name: "Dan",
            hour: 10,
            ..Default::default()
        };
        let result = substitute_npc_text("%99, eh? I'll remember that.", &ctx);
        assert!(result.contains("%99"));
    }

    #[test]
    fn expands_speaker_and_profession_offers_once() {
        let ctx = SubstitutionContext {
            player: "Jo%05",
            profession: "Smith",
            cost: 200,
            ..Default::default()
        };
        assert_eq!(
            substitute_npc_text("%02, %06. %14 %04 gold, %17 percent.", &ctx),
            "Jo%05, madam. Smith 200 gold, 2 percent."
        );
    }

    #[test]
    fn time_of_day_boundaries() {
        assert_eq!(time::time_of_day_word(0), "night");
        assert_eq!(time::time_of_day_word(4), "night");
        assert_eq!(time::time_of_day_word(5), "morning");
        assert_eq!(time::time_of_day_word(11), "morning");
        assert_eq!(time::time_of_day_word(12), "day");
        assert_eq!(time::time_of_day_word(17), "day");
        assert_eq!(time::time_of_day_word(18), "evening");
        assert_eq!(time::time_of_day_word(21), "evening");
        assert_eq!(time::time_of_day_word(22), "night");
        assert_eq!(time::time_of_day_word(23), "night");
    }
}
