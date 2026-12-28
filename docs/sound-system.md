# Sound System

## Architecture

- `SoundManager` resource holds DSounds table + SndArchive + cached Bevy audio handles
- Sound files are WAV stored in `Sounds/Audio.snd` (almost always zlib-compressed when `decompressed_size > compressed_size`; rare entries use `decompressed_size == compressed_size` for uncompressed payload), resolved by name from `dsounds.bin`
- Sounds are loaded on-demand and cached by `sound_id`

## Events

- `PlaySoundEvent` — decoration ambience attached to the terrain so the emitter follows outdoor map changes. Only sources within 2,000 world units have a live player. Muting effects removes those players until unmuted.
- `PlayOnceSoundEvent` — single spatial cues, including dawn and dusk
- `PlayUiSoundEvent` — once-and-despawn non-positional audio (UI clicks, menu sounds)
- `PlayMusicEvent` — requests map music by track number + volume

## MM6 monster voices

The four actor slots are attack, death, hit and fidget. The original executable reads the attack slot at 0x403E64, 0x404054, 0x40425D and 0x40446D when melee, missile or spell actions start. A flinch uses the hit slot (0x403844). Entering death uses the death slot (0x4030EB). A lethal strike skips the flinch.

MM6.exe and MM6r agree on the following chances per action start.

| Action | Slot | Chance | MM6.exe |
| --- | --- | --- | --- |
| Pursue | Hit | 2% | 0x402D46 |
| Stand | Fidget | 2% | 0x403CD9 |
| Fidget | Fidget | 5% | 0x40368E |

OpenMM rolls on entering pursuit, stopping in reach and pausing during patrol. Patrol pauses use the stand or fidget choice at 0x404589. The AI represents both poses as idle, so the exact cadence depends on its movement decisions. Walking and flying have no continuous footstep or wingbeat track. Voice rolls use a separate random stream from gameplay.

Actor sounds use foot positions (0x48ECE4). MM6 computes the level as 100 minus the truncated percentage of 4096 units (0x48EC5B). At exactly 4096 the result is zero and playback stops before channel selection. OpenMM uses that level for admission and channel priority. Bevy handles spatial attenuation and panning. Missing samples stay silent.

The installed tests `monster_voices_start_once_per_attack_and_death`, `recoil_pauses_pursuit_without_restarting_or_cancelling_a_windup` and `monster_voices_decode_when_the_sample_exists` check combat events and audio decoding. Compare the final mix by ear during play.

## Spatial channels and temple traps

MM6.exe selects channels by source at 0x48EBE8–0x48EDA9. Actors use 0–3, decorations use 4, projectile impacts use 5–7 and positional map events use 10–12. A request from a playing object keeps an identical sample or replaces a different one (0x48EDDB). Different actors can play the same death cry together (0x40316E). Once a pool fills, a louder object can replace its quietest member (0x48EE76). Events without an object enter with priority 10000 (0x48EBC0). These limits apply to spatial one-shots. UI and speech have separate playback paths.

In the Abandoned Temple, D02 event 30 fires four Sparks casts every five game minutes, about ten seconds at normal speed. The previous UI playback made every volley audible throughout the dungeon. MM6 passes the cast coordinates to the mixer (0x43F985) and uses horizontal distance (0x48F40F–0x48F4F9). MM6r also positions the sound at the source in `World::castFrom`. Spell impacts use their projectile ID, including Ice Blast splitting (0x45D98E and 0x45CB55).

`temple_sparks_are_silent_at_entry_but_still_fire` runs the installed timer continuation at the entrance and beside the trap. It checks all twelve projectiles, zero audio players at entry and three nearby. `bat_voices_share_four_channels_without_restarting` checks duplicate requests, simultaneous deaths and priority. These tests inspect playback entities without an audio device.

## Building visits

The shared HUD in `openmm/assets/mm6/screens/ingame.ron` maps `GoldChanged` to `gold01` in DSounds. Each house action that changes carried gold plays it once, including purchases, sales, transfers and paid services. Previewing a purchase or failing a transaction leaves the balance unchanged and skips the coin sound. Gold loot uses the same binding. Door, item pickup and temple healing sounds also use [screen bindings](hud-rendering.md#shared-building-screens).

The house audio system runs after EVT dispatch and house actions, before party reactions. Entering a building plays sound 6 and the appropriate owner greeting. Closed doors never start a visit. A service page or a conversation with a resident stays within the visit. Returning to the world plays the applicable farewell and sound 7. A map change clears any pending reply.

Weapon, armor and general shops remember successful purchases, sales, repairs and identification. Leaving without trading with more than 10,000 gold prompts a rude farewell and a party reply three seconds later. Otherwise a quiet exit can be intentional. The original reaction table assigns expressions alone to buying and selling. In residential houses 204–550 the active character can speak a greeting. Door sounds and proprietors use effects volume. Character voices use voice volume.

See [building audio checks](mm6/checks.md#building-audio) for the original branches and installed-data tests.

## Music

- Music loads from `Music/{track}.mp3` or `Sounds/{track}.mp3` in the installation root. Loading a map while muted keeps the track available for unmuting.
- The map music cache holds compressed tracks. The decoder loops by rewinding the input. Bevy plays that source once because its own repeat mode retains the decoded samples.
- Map changes remove `MapMusic` entities. Screen music stays with its screen layer.
- Both use the current music volume when an audio sink connects and whenever settings change. Muting and unmuting keep the playback position. These updates leave effects and movie audio alone.
- `menu_music_follows_live_volume_without_affecting_effects` loads the MM6 menu and attaches a simulated playback sink after muting. It checks volume changes on the same menu and map players and leaves a separate sound effect unchanged.

## Spatial Audio

- `SpatialListener` (ear gap=4.0) is on the `PlayerCamera` child entity
- Spatial scale: `1.0 / 800.0` — 800 world units map to one audio unit

## Sound Loading

- `SoundManager::load_sound` validates WAV: checks RIFF header, WAVE tag, and PCM format byte (`audio_fmt == 1`). Unsupported formats are skipped with a warning.
- `chest_open_sound_id` is pre-cached at startup by looking up `"openchest0101"` in DSounds

## Footsteps

Footstep sound IDs by terrain tileset (from OpenEnroth `SoundEnums.h`):

| Tileset | Sound ID |
|---------|----------|
| Grass | 93 |
| Snow | 97 |
| Desert | 91 |
| Volcanic/Badlands | 88 |
| Dirt | 92 |
| Water | 101 |
| CrackedSwamp/Swamp | 100 |
| Road | 96 |

- Footsteps reuse one loop per terrain and gait. A 60 ms grace period bridges movement ticks. A new player entity resets the previous position and loop reference.
- No footstep sound plays in fly mode
- Decorations with `sound_id > 0` trigger `PlaySoundEvent` on spawn

## Linux route captures

Normal play uses the desktop audio session. The disposable Sway desktops in
`scripts/route_live.py` compare frames and saves with audio disabled. Keep
Pulse and PipeWire sockets inside the temporary runtime directory and disable
ALSA device discovery there. Starting another WirePlumber instance can take
the desktop’s physical audio devices even with separate sockets.
