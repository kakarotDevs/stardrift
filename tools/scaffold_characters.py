"""Create an art folder and design sheet for every champion in roster.csv.

Usage (from the repo root):
    python tools/scaffold_characters.py

For each champion it makes:
    art/characters/<race>/<champion>/
        README.md         design sheet, from docs/art/CHARACTER_TEMPLATE.md
        1-references/
        2-concept/
        3-model/
        4-avatar/ui/

Safe to re-run: existing design sheets are never overwritten, so add new
champions to roster.csv and run it again.
"""

import csv
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
ROSTER = ROOT / "docs" / "characters" / "roster.csv"
TEMPLATE = ROOT / "docs" / "art" / "CHARACTER_TEMPLATE.md"
OUT = ROOT / "art" / "characters"
STEPS = ["1-references", "2-concept", "3-model", "4-avatar/ui"]


def slug(text: str) -> str:
    return re.sub(r"[^a-z0-9]+", "-", text.lower()).strip("-")


def main() -> None:
    template = TEMPLATE.read_text(encoding="utf-8")
    created = skipped = 0
    with ROSTER.open(encoding="utf-8", newline="") as f:
        for row in csv.DictReader(f):
            name, race = row["Name"].strip(), row["Race"].strip()
            folder = OUT / slug(race) / slug(name)
            for step in STEPS:
                d = folder / step
                d.mkdir(parents=True, exist_ok=True)
                keep = d / ".gitkeep"
                if not any(p for p in d.iterdir() if p.name != ".gitkeep" and p.is_file()):
                    keep.touch()
            sheet = folder / "README.md"
            if sheet.exists():
                skipped += 1
                continue
            text = template
            fields = {
                "name": name,
                "race": race,
                "role": row["Role"],
                "gender": row["Gender"],
                "passive": row["Passive"],
                "q": row["Q"],
                "w": row["W"],
                "e": row["E"],
                "r": row["R"],
                "influences": row["Influences (internal only)"],
                "slug": slug(name),
                "root": "../../../../",
            }
            for key, value in fields.items():
                text = text.replace("{{" + key + "}}", value.replace("|", "/"))
            sheet.write_text(text, encoding="utf-8")
            created += 1
    print(f"Design sheets created: {created}, already existed: {skipped}")


if __name__ == "__main__":
    main()
