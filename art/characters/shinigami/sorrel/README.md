# Sorrel

*Shinigami · Support · F* · **Art status:** Not started

Pipeline: [docs/art/README.md](../../../../docs/art/README.md) ·
Style: [STYLE_GUIDE.md](../../../../docs/art/STYLE_GUIDE.md) ·
Blender: [BLENDER.md](../../../../docs/art/BLENDER.md)

## Kit (from roster.csv)

| Slot | Ability |
|---|---|
| Passive | Last Rites – an ally killed near her gets a 2s window to be pulled back |
| Q | Soul Thread – tethers an ally and an enemy; ally heals as the enemy takes damage |
| W | Wardlight – shields an ally |
| E | Passage – teleports a tethered ally to her |
| R | Requiem – zone where allies can't drop below 1 HP for 3s |

**Influences (internal only, never ship or market):** Bleach (support arts), Mushi-shi mood, psychopomp myths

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
- [ ] Brief fits the Shinigami visual language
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
- [ ] Exported to `assets/models/characters/sorrel.glb`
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
