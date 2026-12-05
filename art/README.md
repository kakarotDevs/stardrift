# art/

Source art for Stardrift: references, concept art and Blender files. The
process is described in [docs/art/README.md](../docs/art/README.md).

The game only loads what is exported to [`assets/`](../assets). Everything in
`art/` is source material.

```
art/
├── characters/
│   └── <race>/
│       └── <champion>/
│           ├── README.md        design sheet: brief, checklists, status
│           ├── 1-references/    Step 1: reference images, PureRef board
│           ├── 2-concept/       Step 2: thumbnails, comps, turnaround, top-down
│           ├── 3-model/         Step 3: <champion>.blend
│           └── 4-avatar/        Step 4: <champion>_rig.blend
│               └── ui/          portrait and ability icons
├── style/                       global style references and style frames
├── environment/                 map, structures, jungle (references, concept, models)
├── palette/                     stardrift_palette.png, the shared swatch texture
├── rigs/                        shared armatures: rig_standard, rig_heavy, rig_small
└── reference/                   scale_reference.blend and other shared helpers

assets/
└── models/characters/<champion>.glb   exported from Step 4, loaded by Bevy
```

## Adding a champion

1. Add them to `docs/characters/roster.csv`.
2. Run `python tools/scaffold_characters.py`. It creates the folder and design
   sheet, and never overwrites existing sheets.

## Large files

`.blend`, `.psd`, `.kra`, `.pur`, `.glb` and images under `art/` are stored
with **Git LFS** (see `.gitattributes`). Run `git lfs install` once per machine
before committing art.
