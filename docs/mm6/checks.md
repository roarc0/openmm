# MM6 verification records

[Status](../status.md) · [Evidence sources](evidence.md) · [Decisions](../decisions.md)

Reference for C01–C05 is the installed PE32 `MM6.exe`, 851,968 bytes, SHA-256 `b804fda03f56c38cfeecd1a620ac97c2eeebe916e3048189520b34d43688e3e6` and its companion archives. Addresses are preferred virtual addresses at base `0x400000`. The executable was inspected statically. No original gameplay session or original-engine save readback was performed.

## Reproduce

From the repository root with an owned installation, substitute the address range for each check. Record a different hash as a separate edition. The examples below use GNU objdump and an exclusive stop address.

```sh
sha256sum data/mm6/MM6.exe
objdump -d -Mintel --no-show-raw-insn --start-address=0x485f59 --stop-address=0x485fa2 data/mm6/MM6.exe
export OPENMM_PATH_MM6="$PWD/data/mm6/data"
cargo test --workspace --lib --no-fail-fast -- --include-ignored --skip oute3_goblin_spawn_near_player_position
```

At `2111f1e`, 187 game and 275 data tests passed (462 total), including all 21 named regressions below. The excluded goblin spawn check needs the original random generator state. It remains open under AI. These totals count Rust tests, including installed-data fixtures. They do not measure campaign coverage.

## C01

**Verified · START · initial resources.** At `0x485F59..0x485FA2` the party receives 0x21C00 ticks at +0x98 with a zero high word, 200 gold at +0xE0, zero bank gold at +0xE4 and 7 food at +0xBC. At 256 ticks per game minute this is 09:00.

`reset_campaign_discards_developer_progress` in `openmm-data/src/save/party/start.rs` checks the reset from installed `new.lod`. The template contains advanced progress. See [template inventory](persistence.md#template-inventory). Shop stock and custom party generation need separate checks.

## C02

**Verified · START · quest initialization.** At `0x4862B6..0x4862DB` the game passes party +0xFD, IDs 0x51 and 0xB5 and value 1 to `0x43FDF0`. At `0x43FDF0..0x43FE3B` the byte index is `id >> 3` and mask is `0x80 >> (id & 7)`. Q81 sets mask 0x40 at +0x107 and Q181 sets 0x04 at +0x113.

Run `reset_campaign_discards_developer_progress` and `journal_ids_are_msb_first_and_only_notes_start_at_one`. The latter covers byte boundaries. Autonote numbering has separate dump evidence in [persistence](persistence.md#journal-bit-order) and falls outside this direct check.

## C03

**Verified · START · placement.** `0x4588B8..0x458905` stores −9728, −11319, 160 and direction 512 at consecutive words spaced four bytes apart from `0x908C98` through `0x908CA4`. `quick_start_is_not_the_previous_campaign` in `openmm/src/game/save/new_game.rs` checks OUTE3, Bevy position `(-9728, 160, 11319)` and yaw zero. This covers the starting pose only.

## C04

**Verified · SKILL · raising a learned skill.** At `0x42D0C7..0x42D114` the rank is the low six bits of the byte at character +0x60 + skill index. Compare points at +0x1410 with rank + 1 and enforce the rank 60 cap. Increment the skill byte and subtract the resulting rank. The high mastery bits survive.

`spending_skill_points_preserves_mastery_and_stops_at_sixty` in `openmm-data/src/assets/progression.rs` checks 0x43 with three points fails, eight points yields 0x44 with four left, and 0x80 + 59 with 60 points reaches the cap. A further attempt with 99 points fails. Scope assumes a learned skill and nonnegative points.

## C05

**Mismatch · EVT · archive comparison at `2be71d6`.** Walk GLOBAL plus the 67 map scripts, excluding unrelated archive members. Across 2,860 event groups there are 14,477 records and 43 opcode values. `EvtFile::parse` retains 13,912. The [four guards](events.md) drop 123 + 272 + 129 + 41 = 565. The earlier 612 included 47 face expressions now retained. Also check OUTC3 220 for opcode 0x18 and T7 1 for 0x2B. Equal counts cannot detect wrong operands.

To repeat, put this temporary example in `openmm-data/examples/compat_audit.rs` and run `cargo run -p openmm-data --example compat_audit` with the environment above. The assertion expresses the desired result and fails on the reviewed parser.

```rust
use openmm_data::{Assets, evt::EvtFile};

fn main() {
    let assets = Assets::new(openmm_data::get_data_path()).unwrap();
    let mut names = vec![String::from("global")];
    for file in assets.files_in("games").unwrap() {
        if let Some((stem, "odm" | "blv")) = file.to_lowercase().rsplit_once('.') {
            names.push(stem.to_owned());
        }
    }
    let (mut raw, mut parsed) = (0, 0);
    for name in &names {
        let bytes = assets.get_decompressed(format!("icons/{name}.evt")).unwrap();
        let mut pos = 0;
        while pos < bytes.len() {
            pos += 1 + usize::from(bytes[pos]);
            raw += 1;
        }
        assert_eq!(pos, bytes.len());
        let script = EvtFile::parse(&assets, name).unwrap();
        parsed += script.events.values().map(Vec::len).sum::<usize>();
    }
    assert_eq!((names.len(), raw), (68, 14477));
    assert_eq!(parsed, raw);
}
```

The separate `76cef38` data work retained all records including nine opaque instructions. Verify source order, duplicate labels, opaque payloads and handler effects again after integration. This is data evidence only.

## C06

**Tested · SAVE · local restore.** `checkpoint_reloads_live_values_without_overwriting_source` in `openmm/src/game/save/write.rs` writes a distinct temporary checkpoint and compares source bytes. Check position [213, 86, 50], direction 1024, HP 7, condition mask 2, gold 654, bank 123, Q62, NPC 1 location 111 and second topic 123, active index 2, map variable 17 = 2 and dead OUTE3 actor 88.

The menu writer stages, verifies and publishes a separate `openmm-*.mm6` checkpoint. A successful local restore leaves [native interchange](persistence.md) open. Back up originals, compare hashes and use only disposable copies for that test.

## C07

**Planned · QUEST · letter delivery.** The [campaign trace](campaign.md) supplies these script predictions. Fill the last two columns with actual observations. Use separate disposable runs for missing and present items. Record the active member, all four packs, starting flags and gold before each attempt.

Action | Expected from GLOBAL.EVT | Original run | OpenMM run
---|---|---|---
House 92, NPC 1, G1 without item 505 | Message 3, no reward or topic change | Pending | Pending
G1 with letter | Message 1, +1,000 gold, clear Q81, set Q82, retain letter, slot 0 becomes G2 | Pending | Pending
Quit, load and talk again | Message 2 via G2, no second reward | Pending | Pending
House 154, NPC 4, G9 without letter | Message 199, no reward | Pending | Pending
G9 with letter | Message 12, +5,000 gold, award 58, remove letter, clear Q181/Q82/Q81, party XP operand 3,000, slot 0 becomes G10 | Pending | Pending
Reload and revisit both NPCs | Compare both slots, letter count, individual XP and awards, gold and quest journal with uninterrupted control | Pending | Pending

Record how XP is distributed and whether an incapacitated character receives the award. The script operand alone cannot settle either question.

## Finding a regression to extend

These are local tests. Use the test name as a Cargo filter, for example `cargo test --workspace --lib mm6_calendar_and_party_clock_agree -- --include-ignored`. Check that the named test actually ran. Add a numbered record when an independent reference is available.

Tracker | Existing test filters
---|---
TIME | `mm6_calendar_and_party_clock_agree`, `waits_do_not_spend_food_and_rest_cannot_double_charge`
NPC | `peasant_identity_follows_the_sprite_and_survives_roster_filtering`, `experience_hirelings_stack_by_profession_and_leave_on_defeat`
QUEST | `journal_resolves_live_asset_labels`
ECON | `training_costs_a_week_and_ends_at_nine`, `native_services_use_the_live_world_and_existing_transition_queue`
LOOT | `move_is_atomic_and_roundtrips_links`
SAVE | `saved_actor_preserves_full_hp_and_omits_removed_slots`
PARTY | `rotation_skips_sleepers_and_delayed_members`
FIGHT | `paused_physical_attack_respects_recovery_and_processes_lethal_hit`, `damage_reaches_the_intended_face_and_xp_is_shared`, `outdoor_missiles_stop_at_walls_with_or_without_grid`
PARTY | `defeated_party_waits_for_the_movie_and_returns_exactly_once` covers a party wipe only. The campaign ending needs its own fixture.
MAGIC | `casting_validates_mana_recovery_and_target_before_charging`, `native_damage_rolls`
GPU | `lighting_updates_ten_times_per_second_and_tracks_clock_jumps`

## Matched run template

Copy this section under the next C number. Keep both observations even when they disagree.

- **Scope** — tracker ID, exact behavior, edition hash, OpenMM commit, test name and result.
- **Setup** — map, event and step, party, items, flags, time, RNG state if known, disposable save digest and options.
- **Actions** — numbered inputs and elapsed times. Include cancellation or insufficient resources, success, repetition and restart.
- **Original** — observed message, values before and after, elapsed ticks, visible or audible feedback and persisted bytes. Give a VA range for static evidence.
- **OpenMM** — same measurements, differences and reproduction command. Keep private captures and assets outside Git.
- **Verdict** — verified scope, intentional difference with decision link, or outstanding mismatch with next test. Update [status](../status.md).
