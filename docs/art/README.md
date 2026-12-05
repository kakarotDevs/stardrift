# Stardrift Art Bible

How every piece of Stardrift art gets made, from first reference to the
champion running around in the game.

| Doc | What's in it |
|---|---|
| [README.md](README.md) (this file) | The 4-step pipeline and the rules for moving between steps |
| [STYLE_GUIDE.md](STYLE_GUIDE.md) | The look: style pillars, shading, colour, shape language, race visual language |
| [BLENDER.md](BLENDER.md) | Blender setup, scale, budgets, rigging, animation names, export to Bevy |
| [CHARACTER_TEMPLATE.md](CHARACTER_TEMPLATE.md) | The design sheet every champion folder starts from |
| [../../art/README.md](../../art/README.md) | Where the files live |

Kits (abilities, roles) stay in [`docs/characters/roster.csv`](../characters/roster.csv).
Each champion's art work lives in its own folder,
`art/characters/<race>/<champion>/`, with a `README.md` design sheet that tracks
it through the four steps.

---

## The 4-step pipeline

```
 1. References  ->  2. Sketch & concept art  ->  3. 3D model  ->  4. Avatar
   (research)        (2D design)                 (Blender)        (in the game)
```

Each step has a **deliverable** and a **gate**. Don't start a step until the
previous gate passes. Fixing a silhouette in a sketch takes minutes; fixing it
after rigging takes days.

### Step 1: References

Collect what the character is *made of* before drawing anything.

**Do**
- Read the kit in `roster.csv`. Abilities drive the design (a gunslinger needs a
  readable gun; a grappler needs big hands).
- Collect 15-40 images in the champion's `1-references/` folder. Group them by:
  - **Mood**: the vibe and attitude.
  - **Costume and materials**: clothing, armour, fabric, metal wear.
  - **Silhouette and pose**: body shapes and stances you like.
  - **Props and weapons**.
  - **Energy and VFX**: how their power should look when it glows.
- Pull from **at least three unrelated sources**: film, fashion, history,
  nature, machinery. Never just one anime or one game.
- Fill in the **Brief** section of the design sheet: three adjectives, a
  one-line pitch, silhouette idea, palette idea.

**Deliverable:** a reference board (a PureRef `.pur` file or one collage image)
plus the filled-in Brief.

**Gate**
- [ ] The brief fits the race's visual language ([STYLE_GUIDE.md](STYLE_GUIDE.md#race-visual-language)).
- [ ] Originality check: the references blend several sources, and nothing
      reads as a copy of one existing character.

### Step 2: Sketch and concept art

Turn the references into a design that works **from the game camera**.

**Do**, in this order:
1. **Thumbnails**: 10-20 small, solid black silhouettes. Shape only, no detail.
2. **Pick 2-3** and develop them into rough sketches.
3. **Colour comps**: 3 palette options per sketch using the
   [colour rules](STYLE_GUIDE.md#colour).
4. **Final concept**: one clean design with
   - a front / side / back **turnaround** (this is what Step 3 models from),
   - a **top-down view** from the game's camera angle,
   - **callouts**: materials, which parts glow, the team-accent zone, and the weapon,
   - an **ability sheet**: rough poses or VFX notes for Q / W / E / R and Surge.

**Deliverable:** files in `2-concept/`: `thumbs`, `comps`, `turnaround`,
`topdown`, `callouts`.

**Gate**
- [ ] **64-pixel test:** shrink the top-down silhouette to 64 px tall. You can
      still tell who it is and which way they face.
- [ ] Doesn't share a silhouette with another finished champion.
- [ ] The team-accent zone is marked (see [Team colour](STYLE_GUIDE.md#team-colour)).
- [ ] Palette follows the 60 / 30 / 10 rule.

### Step 3: 3D model

Build it in Blender from the turnaround. Full specs are in [BLENDER.md](BLENDER.md).

**Do**
1. **Blockout**: rough primitive shapes at the correct scale. Export it and drop
   it into the game as a placeholder. Check its size next to drones and towers,
   and check readability from the real camera.
2. **Final model**: clean low-poly mesh within the triangle budget.
3. **UVs and materials**: map to the shared palette texture. Use the named
   `Emissive` and `TeamAccent` materials.

**Deliverable:** `3-model/<champion>.blend`.

**Gate**
- [ ] Within the triangle budget, with transforms applied and the origin at the feet.
- [ ] The blockout has been checked in-game from the real camera.
- [ ] Still matches the concept and still passes the 64-px test in-engine.

### Step 4: Avatar

Make it a living, playable champion.

**Do**
1. **Rig** onto the shared armature for its body type.
2. **Animate** the [required animation set](BLENDER.md#animation-set).
3. **Export** `assets/models/characters/<champion>.glb`.
4. **Integrate** in Bevy: hook up the model, animations, ability VFX colours
   and the team-accent tint.
5. **UI art**: portrait (512x512) and ability icons (Q / W / E / R / passive,
   256x256) in `4-avatar/ui/`.

**Deliverable:** `4-avatar/<champion>_rig.blend`, the exported `.glb`, the
portrait and icons, and the champion playable in a match.

**Gate**
- [ ] Every animation plays in-game with no foot sliding at normal move speed.
- [ ] Every ability's VFX uses the champion's energy colour (gold during Surge).
- [ ] Reviewed in a real match next to at least one other finished champion.

---

## Art status

Use these exact values in the design sheet and in the `Art status` column of
`roster.csv`:

| Status | Meaning |
|---|---|
| `Not started` | Nothing yet |
| `1 References` | Working on Step 1 |
| `2 Concept` | Working on Step 2 |
| `3 Model` | Working on Step 3 |
| `4 Avatar` | Working on Step 4 |
| `In game` | Step 4's gate passed, playable |

## Suggested order of work

1. **Lock the style first.** Take one pilot champion through all four steps
   before starting any others. The pilot will expose every pipeline problem
   (scale, outlines, rig, export) while it's cheap to fix.
2. **Pilot: Cass Riordan (Drifter, Marksman).** Drifters are the faction you
   play, he's the most direct expression of the space-western theme, and a
   ranged gunslinger maps cleanly onto the existing Vega Rook gameplay code.
3. **Then one champion per race.** That defines all 10 race visual languages
   early, before the roster fills in.
4. Batch the rest by race, reusing that race's materials, shapes and rig.

## Tools

| Step | Tool | Cost |
|---|---|---|
| 1 References | [PureRef](https://www.pureref.com) (reference boards) | Free / pay what you want |
| 2 Sketch and concept | [Krita](https://krita.org) or any drawing app | Free |
| 3 Model, 4 Avatar | [Blender](https://www.blender.org) 5.x | Free |
| 4 Avatar (in-game) | Bevy, this repo | Free |
