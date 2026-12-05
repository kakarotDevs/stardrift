# Kaito

*Ascendant · Fighter · M* · **Art status:** Not started

Pipeline: [docs/art/README.md](../../../../docs/art/README.md) ·
Style: [STYLE_GUIDE.md](../../../../docs/art/STYLE_GUIDE.md) ·
Blender: [BLENDER.md](../../../../docs/art/BLENDER.md)

## Kit (from roster.csv)

| Slot | Ability |
|---|---|
| Passive | Ascension – transforms at levels 6, 11 and 16; each tier changes his aura colour (crimson → white → void) and boosts his abilities |
| Q | Burst Palm – close-range energy strike |
| W | Charge – channels to restore energy and gain armour |
| E | Flicker Step – instant short blink |
| R | Heaven Cannon – charged energy beam in a long line |

**Influences (internal only, never ship or market):** Dragon Ball Z, Naruto, shōnen growth arcs

---

## Step 1: References

Folder: [`1-references/`](1-references/)

**Brief**

- Three adjectives:
- One-line pitch:
- Silhouette idea (what reads from above):
- Palette idea (60% base / 30% race secondary / 10% energy):
- Energy colour:
- Personality and voice:

**Reference sources** (at least 3 unrelated):

1.
2.
3.

**Gate**
- [ ] Brief fits the Ascendant visual language
- [ ] Originality check passed (a blend of sources, not a copy)

## Step 2: Sketch and concept art

Folder: [`2-concept/`](2-concept/)

- [ ] Thumbnails (10-20 silhouettes)
- [ ] 2-3 rough sketches
- [ ] Colour comps (3 palettes)
- [ ] Final turnaround (front / side / back)
- [ ] Top-down view from the game camera
- [ ] Callouts: materials, glow parts, **TeamAccent zone**, weapon
- [ ] Ability sheet (Q / W / E / R / Surge poses or VFX notes)

**Final palette**

| Role | Colour | Hex |
|---|---|---|
| Base (60%) | | |
| Secondary (30%) | | |
| Energy (10%) | | |

**Gate**
- [ ] Passes the 64-px top-down test (identity and facing)
- [ ] Silhouette distinct from other finished champions
- [ ] TeamAccent zone marked
- [ ] Follows the 60 / 30 / 10 rule

## Step 3: 3D model

Folder: [`3-model/`](3-model/)

- Body type / rig: Standard / Heavy / Small / custom
- Height (m):
- Triangle count:

- [ ] Blockout at correct scale
- [ ] Blockout checked in-game from the real camera
- [ ] Final low-poly mesh
- [ ] UVs mapped to the palette texture
- [ ] `Body`, `Emissive` and `TeamAccent` materials assigned

**Gate**
- [ ] Within the triangle budget, transforms applied, origin at the feet
- [ ] Still passes the 64-px test in-engine

## Step 4: Avatar

Folder: [`4-avatar/`](4-avatar/)

- [ ] Rigged on the shared rig
- [ ] Animations: `idle` `run` `attack` `cast_q` `cast_w` `cast_e` `cast_r` `charge` `surge` `death`
- [ ] Exported to `assets/models/characters/kaito.glb`
- [ ] Integrated in Bevy (model, animations, VFX colours, team tint)
- [ ] Portrait (512x512) in `4-avatar/ui/`
- [ ] Ability icons (passive, Q, W, E, R at 256x256) in `4-avatar/ui/`

**Gate**
- [ ] Every animation plays in-game, no foot sliding
- [ ] Ability VFX in the energy colour, gold in Surge
- [ ] Reviewed in a match alongside another finished champion

## Notes and feedback log

| Date | Step | Note |
|---|---|---|
