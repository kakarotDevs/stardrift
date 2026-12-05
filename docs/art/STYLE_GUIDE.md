# Stardrift Style Guide

> **Status: working direction, not locked.** This is the *Neon noir cel*
> direction. Treat it as the default until the pilot champion (see
> [README.md](README.md#suggested-order-of-work)) proves it out in-game, then
> mark it locked.

## One-line pitch

**Grit under neon.** Matte, worn, low-poly characters with ink outlines and
toon shading, on a dark space-deck, where the only things that glow are
*energy*: abilities, Flux, Surge and the hyperlanes.

## Style pillars

1. **Silhouette first.** Players see champions small, from above, mid-fight.
   Big readable shapes beat detail every time.
2. **Energy is light.** Bodies and clothes are matte. Glow is reserved for
   power: ability VFX, Flux charge, Surge aura, weapon cores, lanes. If
   everything glows, nothing reads.
3. **Grit under neon.** Worn leather, scuffed metal, patched cloth. A lived-in
   frontier, not chrome sci-fi. Flat colour, no shiny PBR.
4. **Original blend.** Every design mixes several influences. Nothing reads as a
   copy of an existing character.

## The camera (design for this view)

These numbers come from the current game code (`src/camera.rs`, `src/hero.rs`).

| Fact | Value | What it means for design |
|---|---|---|
| Camera angle | About 57° looking down, 3/4 top-down | Heads, shoulders, hats, hair and weapons read; faces and feet barely do |
| Camera distance | About 52 units | Fine detail disappears |
| Hero height | About 2.6 units | Around 100 px tall on a 1600x900 screen |
| Facing | Must be readable from above | Asymmetric shoulders, a weapon on one side, or a glowing visor all show direction |

**Rule:** put the identifying shapes **on top and on the outside**: hats,
hair, shoulder pieces, back-mounted weapons, capes, tails. A detail on the
chest or face is invisible in play. Save it for the portrait.

## Proportions

- Stylised heroic, about **5.5-6 heads tall**.
- Exaggerate what reads from above: heads, hands and weapons at about
  **1.2-1.4x** realistic size; shoulders broad on fighters and tanks.
- Each role has a **body type** (see [BLENDER.md](BLENDER.md#rigs)):

| Body type | Used for | Shape |
|---|---|---|
| Standard | Most marksmen, mages, assassins, supports | Lean, readable limbs |
| Heavy | Tanks, big fighters | Wide, top-heavy, triangle-down silhouette |
| Small | Small or child-sized champions | Big head, short limbs |
| Beast | Non-humanoids (Wildborn, Aberrant) | Custom silhouette and rig |

## Shading and rendering

| Element | Spec |
|---|---|
| Shading | Toon ramp with **3 bands**: shadow, mid, light. Hard edges, no soft gradients. |
| Outline | Black ink line, about 2 px at 1080p, done in-engine (post-process). Not modelled into the mesh. |
| Rim light | Thin rim in the champion's **energy colour** on the edge facing away from the light. |
| Materials | Flat colour from the shared palette texture. No normal maps, no metal or roughness detail. |
| Emissive | Only on the `Emissive` and `TeamAccent` materials. Bloom picks these up. |
| Shadows | A soft blob shadow under each unit (cheap, readable). |

Engine work these need: a toon material and an outline post-process. Those are
the first rendering tasks once the pilot model exists.

## Colour

### 60 / 30 / 10 rule (per champion)

- **60% base:** muted, darker tones (leather, cloth, metal). Mid to low value
  so the character sits on the world, not in it.
- **30% secondary:** the race's signature colour family.
- **10% energy:** the champion's personal **energy colour**, which shows only
  on emissive parts and VFX.

### Team colour

Team identity is gameplay-critical, so it is **reserved**:

| Team | Colour | Hex |
|---|---|---|
| Drifters (ally) | Cyan | `#40CCFF` |
| Syndicate (enemy) | Red | `#FF4D59` |

- Every champion has a small **`TeamAccent` zone**: a visor strip, an armband,
  a belt light or a weapon stripe. The engine tints it to the team colour at
  runtime. Mark it in the concept callouts.
- Champions must **not** use pure team cyan or red as their base or secondary
  colour. Energy colours should stay clear of them too.
- The ground ring and health bar also carry team colour.

### Global palette (from `src/theme.rs`)

| Name | Hex | Use |
|---|---|---|
| Deck | `#05050F` | World background |
| Drifter | `#40CCFF` | Ally team |
| Syndicate | `#FF4D59` | Enemy team |
| Outlaw | `#FF9933` | Neutral jungle camps |
| Gold | `#FFD140` | Gold, Bounty Board, **Surge** (reserved for Surge VFX) |
| Flux | `#8CF2FF` | Flux bar and charge |
| Void | `#BF73FF` | Nebula Rift river, Void Leviathan |
| Text | `#E6EBFF` | UI text |

## Race visual language

Starting proposals. Each race's first champion will confirm or change its row.
Copy the final version into the race's section of `ROSTER.md`.

| Race | Fantasy | Shape language | Materials | Secondary colours | Energy colours |
|---|---|---|---|---|---|
| **Shinigami** | Death spirits, soul reapers | Long vertical lines, flowing robes, tattered hems, long blades | Black cloth, bone, paper lanterns, ink | Black, bone white, ash grey | Pale spirit blue-white, violet |
| **Drifter** | Freelance bounty hunters | Long coats, wide hats, holsters, asymmetry | Worn leather, denim, scuffed gunmetal | Rust, tan, faded navy | Warm amber, teal |
| **Ascendant** | Martial artists who power up | Athletic, V-shaped torsos, wraps, gi and spiky hair | Cloth, tape, wraps, simple armour | Saturated primaries (orange, blue, white) | Golden aura variants and sky blue |
| **Esper** | Psychics | Clean, sleek, floating parts, halos | Smooth plastics, lab wear, uniforms | White, slate, soft pastels | Magenta, lilac |
| **Arcanist** | Spellcasters, occult scholars | Pointed shapes, layered robes, books and staffs | Velvet, brass, parchment, glass | Deep purple, emerald, brass | Arcane green, cyan-free teal |
| **Ironwright** | Engineers, mechs, gadgeteers | Boxy, rivets, backpacks, oversized tools | Painted steel, rubber, hazard stripes | Safety yellow, olive, gunmetal | Electric white-blue (not team cyan), orange sparks |
| **Kindled** | Fire, faith and zeal | Upward flame shapes, mantles, censers | Charred metal, embers, vestments | Crimson-orange, black, cream | Fire orange and yellow |
| **Aberrant** | Mutants and monsters | Broken symmetry, extra limbs, organic bulges | Flesh, chitin, lab straps | Sickly greens, bruise purple | Toxic green |
| **Corsair** | Space pirates | Tricorn-inspired hats, sashes, cutlasses and hooks | Weathered cloth, brass, rope | Burgundy, gold trim, deep teal | Plasma pink |
| **Wildborn** | Beast-folk, nature | Rounded, furry and leafy, ears and tails | Fur, wood, leaves, bone charms | Moss green, earth brown | Bioluminescent lime |

## World and environment

- **Ground stays dark and low-contrast** so champions pop. The brightest
  things on screen are always gameplay: lanes, abilities, team colour.
- **Hyperlanes:** glowing strips in team-neutral white-violet; the **Nebula
  Rift** is Void purple.
- **Scrapyard (jungle):** floating debris, junk, outlaw hideouts in rust and
  dark grey, lit by Outlaw orange.
- **Structures:** Drifter buildings are patched-together cruiser parts;
  Syndicate buildings are sleek, armoured and angular. Both factions carry their
  team colour in emissive strips.

## VFX

- Ability VFX use the champion's **energy colour**, additive, with bloom.
- **Surge** turns energy VFX **gold** and adds the aura. Gold is never a
  champion's base energy colour.
- Keep VFX shapes readable: **telegraph** skillshots with a ground indicator,
  and keep big effects short.

## Do and don't

| Do | Don't |
|---|---|
| Big shapes on top and outside | Detail on the chest or face that nobody will see |
| Matte bodies, glowing energy | Glow on clothing or skin |
| A clear facing cue | Fully symmetrical, front-equals-back designs |
| One dominant secondary colour | Rainbow costumes |
| A small, marked TeamAccent zone | Team cyan or red as a costume colour |
| Mix several influences | Lift one recognisable character |
