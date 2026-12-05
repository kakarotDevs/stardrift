# STARDRIFT: Bounty Lanes

A 3-lane MOBA built in Bevy. The core loop is borrowed from League of Legends
(lanes, waves, towers, jungle, objectives, last-hitting, levels, items), reskinned
as an original **space-western bounty-hunter** setting with a dash of
**martial-arts energy anime**: neon hyperlanes over a dark deck, jazz-noir
outlaws in the asteroid scrap, and heroes who power up by charging raw energy.

## Factions

| | Drifters (you, cyan) | Syndicate (enemy, red) |
|---|---|---|
| Fantasy | Freelance bounty hunters on a beat-up cruiser | A crime syndicate's armored fleet |
| Base | Bottom-left dock | Top-right dock |

## LoL -> Stardrift translation

| League of Legends | Stardrift | Notes |
|---|---|---|
| Summoner's Rift | **The Drift Sector** | Square space-deck map |
| Top / Mid / Bot lanes | **Ion Run / Neon Strip / Rust Belt** | Glowing hyperlanes |
| River | **Nebula Rift** | Purple energy stream, crosses mid diagonally |
| Jungle | **The Scrapyard** | Floating debris, outlaw hideouts |
| Minions | **Drones** (Scrap / Blaster) | Waves every 25 s |
| Super minions | **Bruiser Mechs** | Spawn while the enemy Depot in that lane is down |
| Towers (outer / inner) | **Flak Relays** | Prefer drones, shoot heroes when no drones are near |
| Inhibitors | **Fuel Depots** | Rebuild after 120 s |
| Nexus | **Mothership** | Fires point-defense; destroying it wins the game |
| Fountain | **Dock Pad** | Heals, and is where the shop works |
| Jungle camps | **Wanted Outlaws** | Scrap Rat Gang (3 small), Big Ox (1 large) |
| Dragon | **Void Leviathan** | Team gets **Overdrive**: empowered drones + full Flux |
| Baron | **Iron Warlord** | Team gets **Warlord's Mark**: +30% hero damage, +regen |
| Mana | **Flux** | Not spent on abilities, see twists below |
| Ultimate | **Surge** | Transformation powered by full Flux |

Structures must be destroyed in order: outer Relay, then inner Relay, then
Depot. The Mothership is shielded until at least one Depot is down. Protected
structures show a grey health bar.

## The twists

1. **Flux and Surge (the energy power-up).** Flux isn't a mana bar. It fills
   from landing hits (+5 per auto, +8 per ability hit). You can also **hold F to
   charge**: you stand still and become vulnerable while Flux fills fast. At
   100 Flux, **R triggers Surge** for 10 s: a golden aura, x1.5 damage, +25% move
   speed, faster attacks and halved cooldowns. Risk vs. reward: charging in lane
   makes you an easy target.
2. **The Bounty Board.** Every 75 s one outlaw camp is posted as **MOST WANTED**
   (gold ring on the ground and a feed announcement). Clearing it pays double
   gold and gives the killer **Bounty Heat** (+25% damage for 60 s). This pulls
   both sides into the Scrapyard on a timer, not only at objectives.
3. **Depot pressure.** A downed Fuel Depot adds a Bruiser Mech to every one of
   your waves in that lane until the enemy rebuilds it (120 s).

## Heroes

**Vega Rook** (player): an ex-cop turned bounty hunter. Ranged gunslinger with
martial-arts energy moves.

| Key | Ability | Effect |
|---|---|---|
| RMB | Move / Attack | Right-click ground to move, an enemy to attack |
| Q | Flux Bolt | Skillshot energy bolt toward the cursor |
| W | Jet Dash | Short dash toward the cursor |
| E | Shockwave | Damage burst around you |
| R | Surge | Transform (requires full Flux) |
| F (hold) | Charge | Stand still and charge Flux quickly |

**Redline Voss** (enemy bot): a Syndicate enforcer. He holds mid behind his
drones, avoids diving your Relays, pokes with his own bolt, retreats to heal
when low, and Surges when he can.

## Economy and progression

- Start with 500 gold, +2 gold/s stipend, last hits pay the bounty.
- Heroes gain XP from enemy deaths within 28 units. Max level 18.
- Shop (keys 1-4, only on your Dock Pad): Blaster Mod (+18 dmg), Armor Plating
  (+180 HP), Thruster Boots (+1.8 speed), Flux Capacitor (-12% cooldowns).
  All of them stack.

## Win condition

Destroy the Syndicate Mothership. Press Enter on the end screen to play again.
