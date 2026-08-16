<!-- PRESERVATION RULE: Never delete or replace content. Append or annotate only. -->
# Story & Systems — The Last Likeness

**Updated:** 2026-08-15
**Status:** Intent draft. Not a build spec. Nothing here is approved for implementation
except what is already tagged **SHIPPED**.

[AMENDED 2026-08-15]: User asked to build an equipment keybind and equipment menu.
Starting-kit wear/stow is **SHIPPED**. Loot, extra items, stats, and a general inventory
were not requested and stay gated.

This is the design gate for the game. Technical how-to lives in
[ARCHITECTURE.md](ARCHITECTURE.md) and [MAP_PIPELINE.md](MAP_PIPELINE.md).
This file answers *what the game is for*, *what kind of play it should become*,
and *what must not be added quietly*.

---

## How to use this document

### Status tags

| Tag | Meaning |
| --- | --- |
| **SHIPPED** | In the current build. Agents may fix/harden it. |
| **INTENT** | Player wants this direction. Do **not** code it until it is scoped and the user says to build it. |
| **PROPOSED** | Agent suggestion. Treat as unasked. Do **not** treat as a decision. |
| **OPEN** | Needs a user answer before anyone picks an option. |
| **APPROVED** | User said yes (this chat or an `[AMENDED]` note). Still wait for an explicit "build this" unless they already asked. |
| **REJECTED** | User said no. Do not revive it unless they bring it back. |

### Design gate (agents)

Before adding a **player-facing system, content type, loop, or fantasy change**:

1. Find it in this file.
2. If it is not **SHIPPED** or **APPROVED** with an explicit build request, **stop and ask**.
3. Do not "just scaffold" ships, jobs, hunger, towns, henchmen, guns, magic, multiplayer, or new combat styles.
4. Bugfixes, map-builder plumbing, and docs that do not change the fantasy are allowed.
5. If a request could be read two ways, ask. Do not pick the bigger interpretation.
6. Record new user decisions here with `[AMENDED YYYY-MM-DD]:`. Never delete old intent.

If this file and the user disagree, **the latest user message wins**, then amend this file.

---

## Purpose

**INTENT.** Work a life in an age-of-sail pirate world: survive, take jobs, hire a crew in port,
and own bigger ships over time. The mix is survival + adventure (Pirates of the Caribbean *tone*,
not Disney IP) + RPG growth + Guild Wars 1-style town hubs, hireable henchmen, and job/profession
play.

Short version of the fantasy:

> Start with almost nothing. Live off the water and the ports. Hire people who will actually
> follow you out. Take a vocation that changes how you fight and work. Earn a small boat, then
> a larger one, until the ship is the character as much as the person on the deck.

Working title remains **The Last Likeness** until the user changes it. **OPEN:** whether the
name stays, and what "likeness" means in-world (portrait, wanted poster, cursed painting, or
just a title).

---

## Pillars

These are the filters for future features. A feature that does not serve one of them should be
questioned, not added.

1. **Boat as progression.** The long arc is ownership: dinghy-scale toward something that feels
   like a real ship. Gear and ranks matter; the hull you stand on matters more.
2. **Ports are home.** Towns are safe hubs where you hire, re-job, trade, repair, and brag.
   Danger lives outside the gate / off the dock.
3. **People you hire.** Crew and henchmen are a party, not flavor text. You pick them in town
   and they come with you.
4. **A vocation, not a loadout tray.** Jobs change what you *are* allowed to do, in the Guild
   Wars sense: a profession with skills/attributes, not a menu of every ability at once.
5. **Survive the voyage.** Food, weather, hull, and being far from port should matter. It should
   feel like a voyage, not a spreadsheet.
6. **Adventure first.** Superstition, spectacle, and "what is over that spit of land" beat
   historical lecture. This is not a museum sim and not a clone of any one licensed film.

---

## What exists today

Do not confuse the current slice with the north star.

**SHIPPED** (training-arena prototype):

- Bevy 0.14 third/first-person melee: chibi in a linen loincloth, sword, shield, dummies.
- Worn gilt / soot-velvet menus (portrait-card, brass, mahogany).
- Session-only settings and keybinds.
- In-game Equipment panel (default `I`, remappable): Head / Chest / Legs / Main Hand /
  Off Hand. Starting kit is linen loincloth, training sword, training shield. Stow and
  wear; unequipped gear hides on the chibi. Attack needs the sword; block needs the shield.
- Yoleck map builder and `training_ground.yol` (grass/dirt/stone grid, floors, walls, doors,
  props, dummy and player spawn). Collision on walls is still missing.

**Not shipped:** ships, water travel, survival meters, towns, NPCs, henchmen, jobs, quests,
loot beyond the three starting items, persistence, pause/return-to-menu, story.

The loincloth chibi is a useful *start-from-nothing* silhouette. The gilt UI can read as a
port-office ledger / captain's portrait. Neither is a promise that the final look stays
Victorian parlour or Greco-bronze weapons. **OPEN:** keep gilt-port aesthetic, shift to
Caribbean wood-and-canvas, or mix both.

---

## Tone and references

Inspiration, not cloning. No Disney characters, scores, or plot beats. No Guild Wars maps,
professions-by-name, or skill lists unless the user later asks to homage them.

| Reference | Steal this | Do not steal this |
| --- | --- | --- |
| Age of sail / pirate era | Ports, hulls, rumours, prize-taking, charts, weather | Real-world genocide, slave-trade sim, museum accuracy |
| Pirates of the Caribbean (tone) | Wonder, curses as *maybe*, sea chases, odd crews, humour with teeth | Jack Sparrow, named IP, ride structure |
| Guild Wars 1 towns | Safe hub → leave with a party → come back | Always-online MMO requirement |
| Guild Wars 1 henchmen | Hire in town, they fill party slots, they fight on their kit | Fully custom heroes (Nightfall+) unless later asked |
| Guild Wars jobs/professions | You *are* a vocation; skills/attributes belong to it; dual-role is possible | Copying Warrior/Monk/etc. names and skill bars |
| Survival games | Voyage pressure: hunger, repair, getting stuck out there | Punishing meter management as the whole game |

**OPEN:** how supernatural the sea is (none / rumour / rare curses / full ghost ships).

**OPEN:** single-player first vs GW1-like social towns. Default assumption until answered:
**single-player**, towns still *feel* like hubs.

---

## Player fantasy and loop

**INTENT** loop, not a schedule:

1. **Ashore (town).** Hire henchmen, pick or swap a job, buy food and gear, repair, take a
   contract or a rumour.
2. **Out.** Leave the hub into wild coast, sea, or a job site. Survive the trip. Fight,
   forage, salvage.
3. **The boat.** Your current hull is the stash, the camp, and the status symbol. Lose it or
   wreck it and you feel it.
4. **Back.** Sell prize, pay or replace crew, maybe afford the next size of ship.
5. **Repeat**, but the map and the deck get larger.

Early game should still be playable on foot (the training ground is a valid "yard / beach
camp" slice). Ships are the campaign spine, not the first vertical slice unless the user
asks to jump there.

---

## Systems catalog

Every row is gated. **INTENT** and **PROPOSED** are not tickets.

### Combat and body (ashore)

| Piece | Tag | Notes |
| --- | --- | --- |
| Melee sword / shield, dummy hits, camera, HUD health | **SHIPPED** | Keep as the fight feel until a new combat brief is approved |
| Equipment keybind + paper-doll menu (starting kit) | **SHIPPED** | User asked 2026-08-15. Stow/wear only; no loot |
| Player health | **SHIPPED** | No hunger/bleed/disease yet |
| Guns, cannons-on-foot, boarding mechanics | **OPEN** | Age of sail usually has powder. Do not add firearms until asked |
| Magic / voodoo / curses as player skills | **OPEN** | See tone |
| Death / loss penalty | **OPEN** | Currently dummies die; player death is prototype-only |

### World and places

| Piece | Tag | Notes |
| --- | --- | --- |
| Editable 3D levels (`.yol`) | **SHIPPED** | Builder exists; content is a training yard |
| Collision / blocking | **INTENT** (pipeline Phase 2) | Technical, but still ask before a new physics crate |
| Town hubs | **INTENT** | Safe, services, hire, jobs. No town map until scoped |
| Explorable wilds / coasts | **INTENT** | GW1-like: you leave town to go do the dangerous part |
| Open sea as a place, not a loading screen | **INTENT** | How it plays is **OPEN** (swim, sail, map, instanced voyages) |
| Named islands, factions, plot | **OPEN** | Do not invent canon names into code or UI |

### Ships and ownership

| Piece | Tag | Notes |
| --- | --- | --- |
| Player-owned hull that upgrades in size | **INTENT** | Core fantasy |
| Named ladder of classes (skiff → sloop → brig → galleon, etc.) | **PROPOSED** | Names and counts are not locked |
| Ship as moving interior / camp | **PROPOSED** | Strong fit; still ask |
| Naval combat (cannon, sail management, boarding) | **OPEN** | How deep? Arcade chase vs sim? |
| Crew stations (helm, guns, sails, carpenter) | **PROPOSED** | Might overlap jobs; do not merge silently |
| Losing the ship | **OPEN** | Insurance, swimming back, debt, permadeath of hull |

Do not spawn a ship in the training ground "for fun."

### Survival

| Piece | Tag | Notes |
| --- | --- | --- |
| Voyage survival (food, water, weather, hull leak) | **INTENT** | Severity **OPEN** |
| Hardcore meters on a timer in town | **PROPOSED-against** | Towns should be a breath. Confirm before any hunger in hubs |
| Crafting / cooking / carpentry | **OPEN** | Could be jobs; do not add a generic crafting skill tree |
| Permadeath of the character | **OPEN** | Default assumption: **no**, until asked |

### Towns, henchmen, jobs (Guild Wars 1-shaped)

**Henchmen — INTENT**

- You hire them in town, they occupy party slots, they come with you into the outing.
- They fight on a kit you did not fully design (GW1 henchmen, not later customizable Heroes).
- They are the "I am not going out alone" button. Personality and reliability can come later.
- **OPEN:** how many, whether they cost upkeep, whether they die permanently, whether they
  crew the ship or only fight ashore.

**Jobs / professions — INTENT**

- A job is a vocation: it gates skills and how you play, like GW1 professions.
- **OPEN:** combat professions vs ship-role jobs vs both (see questions below).
- **OPEN:** dual-job (GW1 primary + secondary) vs one job at a time vs swap only in town.
- Do not copy GW profession names into the game.

**Town services — INTENT (list not locked)**

Hire, job trainer / swap, vendor, shipwright, rumour/job board. Each service is a separate
ask before it becomes a UI.

### RPG growth

| Piece | Tag | Notes |
| --- | --- | --- |
| Character gets stronger over time | **INTENT** | How (attributes, gear, ship, reputation) is **OPEN** |
| Loot / equipment beyond sword+shield | **INTENT** | Fits the loincloth → dressed captain arc. [AMENDED 2026-08-15]: paper-doll for the *starting* kit is SHIPPED; new items/loot still INTENT |
| Skill bar / 8-skill GW1 bar | **PROPOSED** | Do not implement a skill UI until jobs are chosen |
| Quests / contracts | **INTENT** | Board in town; do not write a quest engine unasked |
| Reputation with ports or flags | **PROPOSED** | |

### Meta

| Piece | Tag | Notes |
| --- | --- | --- |
| Save games / persistence | **INTENT** (needed before a campaign) | Settings are session-only today |
| Pause / return to menu | **INTENT** (quality) | Already a known gap; still a product ask |
| Multiplayer / MMO towns | **OPEN** | Do not network anything until asked |
| Bun CLI as part of the game | not part of this fantasy | Leave dormant unless given a job |

---

## Proposed boat ladder (not approved)

**PROPOSED** only. User may rename, skip rungs, or start later on the list.

| Rung | Player feeling |
| --- | --- |
| None / borrowed dinghy | You are cargo or a hired hand |
| Small boat (skiff / launch) | You can leave the harbour without asking |
| Single-master (sloop-scale) | A home. A few henchmen fit |
| Two-master (brig / schooner-scale) | You are a problem for other ships |
| Large prize (frigate / galleon-scale) | Endgame ownership fantasy |

Numbers, speed, cannon count, and crew caps are **not** defined on purpose.

---

## Story stance (until lore is asked for)

There is **no locked plot**. Do not write a villain, a prophecy, or a named sea into UI.

Safe placeholder frame (**PROPOSED**, flavour only):

- The world is an invented archipelago in an age of sail, not a real century on a textbook map.
- Ports argue over trade, letters of marque, and rumours of a cursed likeness / last true
  portrait — only if the title stays.
- The player is nobody in particular at the start. That is the point.

If the user wants a written campaign later, add a `## Canon` section by amendment. Until then,
levels may be named functionally (`training_ground`) without lore.

---

## What not to add without asking

This list is deliberate. It is not a dare.

- Any new gameplay system not **SHIPPED**
- Firearms, cannons, magic, stealth, horses, diving, fishing minigames
- Inventory, crafting, hunger, stamina, skill trees, XP bars
  [AMENDED 2026-08-15]: the Equipment stow list is only for items already worn. Do not
  add a loot bag, ground pickup, or extra items unless asked.
- NPCs, dialogue, quests, factions, wanted levels
- Ships, water planes that imply sailing, boarding
- Multiplayer, accounts, servers
- Real historical atrocities as mechanics
- Licensed characters, music, or plots
- Renaming the game, replacing the chibi, or throwing out gilt UI
- New crates / Bevy upgrades "because ships will need them"

Engine upgrades and art pipelines stay in [MAP_PIPELINE.md](MAP_PIPELINE.md) and
[SBOM.md](SBOM.md). They still need a user ask if they change the player-facing game.

---

## Current build vs north star

```text
NOW                         NORTH STAR (INTENT)
-------------------------   ----------------------------------
Training yard + dummies     Ports, coasts, sea
Sword / shield chibi        Vocation + gear + crew
Equip menu, starting kit    Loot, more slots filled
No NPCs                     Hireable henchmen in town
No boat                     Owned hull, size ladder
Gilt menu, session settings Campaign, save, pause
One .yol level              Hub maps + outing maps
```

The path between those columns is **not** scheduled. Next implementation slice is whatever
the user points at after answering the questions below.

---

## Open questions for the user

Answer in any order. Until answered, agents must not pick for you.

### World and tone

1. Keep the title **The Last Likeness**, or is that just a working name?
2. How Caribbean / supernatural? (grounded privateer / light curse rumours / ghost ships)
3. Keep worn-gilt port-office UI, or move toward canvas, tar, and bright port colour?
4. Firearms in player hands: yes, later, or melee-forward with cannons only on ships?

### Play shape

5. Single-player first, or do towns need other players?
6. Are outings GW1-style instances (leave town → area → return), an open island, or both?
7. Survival harshness: flavour (eat before a voyage) vs meters that can kill you?

### Jobs and henchmen

8. Are **jobs** combat professions (GW1), ship roles (gunner, carpenter, sailhand), or both?
9. Dual-job like GW1 primary + secondary, or one job swapped in town?
10. Henchmen: fight-only companions, or do they also crew stations on the ship?
11. Can henchmen die for good, or do they wait in town after a wipe?

### Ships

12. Is the **first** real content slice still the yard, a beach camp, a town, or a small boat?
13. Naval combat: arcade, light management, or "boarding is the real fight"?
14. If the ship sinks, what happens to you and the crew?

### Progression

15. What makes you stronger first: better boat, better job skills, better gear, or reputation?
16. Any hard no's besides "don't add systems quietly"? (example: no magic, no guns, no romance)

---

## Agent checklist (copy into a task)

- [ ] Read this file and `docs/SUMMARY.md`
- [ ] Name the system and its tag
- [ ] If not SHIPPED / APPROVED+asked: ask the user, do not implement
- [ ] After a user decision: amend this file, then `SCRATCHPAD.md` / `CHANGELOG.md`
- [ ] Do not invent island names, job names, or ship class names in UI without approval
