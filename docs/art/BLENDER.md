# Blender Specs

Specs for **Step 3 (3D model)** and **Step 4 (Avatar)**. Following these means
a model drops into Bevy at the right size, facing the right way, with working
animations.

## Install

Blender 5.x from <https://www.blender.org/download/>, or with Chocolatey from
an **admin** PowerShell:

```powershell
choco install blender -y
```

## Scene setup (every file)

| Setting | Value | Where |
|---|---|---|
| Unit system | Metric, unit scale **1.0** | Scene Properties > Units |
| Scale | **1 Blender unit = 1 m = 1 Bevy unit** | |
| Frame rate | **30 fps** | Output Properties |
| Up axis | Model Z-up as normal; the glTF exporter converts to Bevy's Y-up | |
| Facing | Character faces **-Y** (toward you in Front view, Numpad 1) | |
| Origin | **At the feet, centred** (between the soles, on the ground) | |
| Transforms | Apply all (Ctrl+A > All Transforms) before export | |

> **Facing note for the engine:** Blender -Y comes out as +Z in glTF, and Bevy's
> forward is -Z. So the game spawns every character model under a child entity
> rotated 180° around Y. Artists don't need to do anything. Always model
> facing -Y.

## Scale reference

| Unit | Height (m) | Notes |
|---|---|---|
| Standard champion | **2.6** | Matches the current Vega Rook placeholder |
| Heavy champion | 3.0-3.4 | |
| Small champion | 1.8-2.0 | |
| Scrap Drone (melee minion) | 1.4 | |
| Flak Relay (tower) | about 7 | |

The `art/reference/scale_reference.blend` file (to be made in the pilot) should
hold these as grey blockout dummies. Append it into new files to check scale.

## Triangle budgets

| Asset | Triangles |
|---|---|
| Champion (body plus weapon) | **4,000-7,000** |
| Large or beast champion | up to 9,000 |
| Minion | 800-1,500 |
| Jungle monster | 1,500-4,000 |
| Epic monster (Leviathan, Warlord) | 8,000-15,000 |
| Structure | 2,000-6,000 |
| Prop | 50-800 |

Low-poly is the style, not a constraint to fight. Spend triangles on the
silhouette (hat brims, coat tails, weapon shapes), not on flat surfaces.

## Materials and textures

The toon look comes from **flat colour plus an in-engine toon shader**, not
from painted textures.

- **One shared palette texture:** `art/palette/stardrift_palette.png`
  (256x256 grid of flat swatches). Each UV island is scaled down onto the
  swatch for its colour. Many champions can share one texture.
- **Material slots**, named exactly:

| Material name | Use | In-engine |
|---|---|---|
| `Body` | Everything matte | Toon shaded, palette texture |
| `Emissive` | Glowing energy parts (weapon cores, eyes, runes) | Glows in the champion's energy colour |
| `TeamAccent` | The small team-colour zone | Tinted cyan or red at runtime, glows |

- No normal maps, roughness or metalness maps. Leave Principled BSDF at
  defaults apart from Base Color.

## Rigs

One **shared armature per body type** so animations can be reused across
champions:

| Rig | File | Body type |
|---|---|---|
| `RIG_standard` | `art/rigs/rig_standard.blend` | Standard humanoid |
| `RIG_heavy` | `art/rigs/rig_heavy.blend` | Heavy humanoid |
| `RIG_small` | `art/rigs/rig_small.blend` | Small humanoid |
| custom | Inside the champion's `4-avatar/` | Beasts and odd shapes |

The rigs get built during the pilot champion. Keep bone names identical across
humanoid rigs (`hips`, `spine`, `chest`, `neck`, `head`, `shoulder.L`,
`upper_arm.L`, `forearm.L`, `hand.L`, `thigh.L`, `shin.L`, `foot.L`, and so on)
plus a `weapon` bone parented to the right hand.

## Animation set

Action names must match exactly. The game looks them up by name.

| Action | Loop | Notes |
|---|---|---|
| `idle` | yes | Breathing and weapon fidget |
| `run` | yes | Matched to move speed, no foot sliding |
| `attack` | no | Auto-attack, about 0.5 s; mark the hit frame |
| `cast_q` | no | |
| `cast_w` | no | |
| `cast_e` | no | |
| `cast_r` | no | Ultimate |
| `charge` | yes | Holding F to charge Flux: a powered-up stance |
| `surge` | no | Transformation burst at the start of Surge |
| `death` | no | Ends on the ground |
| `recall` | yes | Optional for now |
| `emote` | no | Optional, a personality moment |

Push each action to the NLA (or mark it with a fake user) so the exporter
includes it.

## Export (glTF binary)

File > Export > glTF 2.0:

| Option | Value |
|---|---|
| Format | **glTF Binary (.glb)** |
| Include | Selected objects only (mesh plus armature); no cameras or lights |
| Transform | **+Y Up** ✓ |
| Mesh | Apply Modifiers ✓, UVs ✓, Normals ✓ |
| Material | Export |
| Animation | ✓, Group by NLA track, Always sample animations |

Export to: `assets/models/characters/<champion>.glb`

## File naming

| File | Path |
|---|---|
| Model (Step 3) | `art/characters/<race>/<champion>/3-model/<champion>.blend` |
| Rigged and animated (Step 4) | `art/characters/<race>/<champion>/4-avatar/<champion>_rig.blend` |
| Game export | `assets/models/characters/<champion>.glb` |

`<champion>` is lowercase with hyphens (`cass-riordan`). Blender's `.blend1`
backup files are git-ignored.
