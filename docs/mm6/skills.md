# Might and Magic VI skill audit

[Party](party.md) · [Combat](combat.md) · [Investigations](investigations.md)

Compared the installed Windows VI executable with MM6R revision `590da7fb` and the OpenMM skill consumers. Addresses below are executable virtual addresses. This was static inspection and automated testing. The campaign and live combat cases remain open.

All 31 indices agree. The 186 class-family permissions at file offset `0xc2694`, starting and elective choices, 13 base recovery entries at `0xc2750`, and 99 sets of three spell recovery values at `0xbdd70` agreed with MM6R. The 60 teacher services agree on skill and fee. This comparison does not cover every prerequisite or spell outcome.

| Skill | Gameplay check | VI evidence |
| --- | --- | --- |
| Staff | Expert and Master add rank to AC | 0x483c66 |
| Sword | Expert reduces recovery, Master permits offhand | 0x481df9 and equipment checks |
| Dagger | Expert offhand, Master rolls a separate 10% triple hit per dagger | 0x47e50b, 0x47e62f |
| Axe | Expert reduces recovery, Master adds rank to damage | 0x481df9, 0x483bbd |
| Spear | Extra die with free offhand, Expert AC and Master damage | 0x47e410, 0x483bbd, 0x483c66 |
| Bow | Expert reduces recovery, Master fires two independently rolled arrows for one recovery | 0x481df9, 0x422ca6 |
| Mace | Expert and Master add rank to damage | 0x483bbd |
| Blaster | Main hand overrides bow. Attack scales by 1, 1, 3. Expert and Master use near range. Master also adds rank to the hit roll | 0x47e82c, 0x483ac3, 0x431508 |
| Shield | Rank adds 1×, 2×, 3× AC. Delay falls to half then zero | 0x483cb1, 0x481c10 |
| Leather, Chain, Plate | Each adds rank to AC. Each delay falls to half then zero | 0x483cc9, 0x481c10 |
| Fire, Air, Water, Earth | School equipment and mastery cost and recovery checks for each book | 0x4227e1–0x422bfe |
| Spirit, Mind, Body | Same checks for each clerical book | 0x4227e1–0x422bfe |
| Light, Dark | Same checks plus the noon and midnight exceptions | 0x4227e1–0x422bfe |
| Identify Item, Repair Item | Inspection and service checks, separate item flags | 0x41c59b, 0x41c664, 0x41c71c |
| Merchant | Active speaker, profession stacking and service price floors | 0x485340 |
| Bodybuilding, Meditation | HP and SP use their respective class growth factors and rank × 1, 2, 3 | 0x483994, 0x4839c5 |
| Perception | Each party member gets a separate chest blast avoidance check using the packed skill. Scripted checks are separate | 0x430aa6, 0x47fdc0 |
| Diplomacy | Speaker and followers affect bribe price and reputation loss. Resident mood and party bribe count persist | 0x4852d0, 0x4a3f4b, 0x4a409f, 0x4a4116 |
| Thievery | No eligible class or teacher. The item enchantment is separate | Class permissions and teacher services |
| Disarm Traps | Rank scales by 2, 3, 4 before the lock check | 0x4853e0, 0x41e569 |
| Learning | Trained XP bonus starts at 9 plus rank × 1, 2, 3 and applicable followers | 0x4215b9–0x42161a |

The combat profession check at 0x483930 adds weapon and armor ranks before mastery. Broken gear contributes neither skill nor equipment bonuses. Temporary ranks stay out of trained skill bytes and speed reductions.

## Limits and replay checks

MM6R documents intentional changes in `docs/en/deviations.md` C3–C7 and C10. Follow the executable for packed Perception, dagger chance, Blaster, hirelings and Disarm. No additional Staff or Mace stun was established. Check a controlled hit and target recovery in the original before adding one.

Street residents use stable map and actor identities. OpenMM saves mood in its world state and bribe count in the party record. Greeting substitutions for similar names and awards use deterministic matches. Compare their selection, reactions and conversation timing during live play.

For K7/K8 compare an intact and broken weapon, swap followers, then fire a Master bow and a blaster at one target. For F7/F8 compare failed disarm with untrained and Master Perception. For D7/D8 change speakers on the same quote, try one gold short, pay and reload. For E7/E8 and L7/L8 repeat the class and school checks through actual promotion and casting.
