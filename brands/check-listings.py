"""Checks the Store texts of every brand against the limits of Partner Center:  python3 brands/check-listings.py"""
import difflib, json, pathlib, re, sys

KEYS = ["title", "shortTitle", "shortDescription", "description", "releaseNotes", "features", "captions", "keywords"]
here, bad, seen = pathlib.Path(__file__).parent, [], {}
# The languages of the program. Simplified Chinese is "zh" here, as the Store falls back to it from any other Chinese.
LANGUAGES = {"zh" if p.stem == "zh-cn" else p.stem for p in (here.parent / "crates/core/src/lang").glob("*.txt")}
for toml in sorted(here.glob("*/brand.toml")):
    brand = toml.parent.name
    files = sorted(toml.parent.glob("store/listing.*.json"))
    if missing := LANGUAGES - {f.name.split(".")[1] for f in files}:
        bad.append(f"{brand}: no text in {' '.join(sorted(missing))}")
    for f in files:
        d, no = json.loads(f.read_text("utf8")), lambda why: bad.append(f"{brand} {f.name}: {why}")
        seen[brand, f.name] = d
        if list(d) != KEYS:
            no(f"keys {list(d)}")
            continue
        for key, most in ("title", 50), ("shortDescription", 500), ("description", 10000), ("releaseNotes", 1500):
            if not 0 < len(d[key]) <= most:
                no(f"{key} has {len(d[key])} characters of {most}")
        pictures = [x for x in (toml.parent / "store/pictures.txt").read_text("utf8").splitlines() if x and x[0] != "#"]
        if len(d["features"]) != 20 or max(map(len, d["features"])) > 200:
            no("20 features of up to 200 characters")
        if len(d["captions"]) < len(pictures) or max(map(len, d["captions"])) > 200:
            no("a caption of up to 200 characters for each picture")
        if len(d["keywords"]) > 7 or max(map(len, d["keywords"])) > 40 or sum(len(k.split()) for k in d["keywords"]) > 21:
            no("7 keywords of up to 40 characters, 21 words in all")
        text = json.dumps(d, ensure_ascii=False)
        if "@" in text or "http" in text:
            no("an address")
        if not d["title"].startswith(brand) or "GNU General Public License" not in text or "Smooth" not in text:
            no("the name, the licence or the program it comes from is missing")
        english = json.loads((f.parent / "listing.en.json").read_text("utf8"))
        for mark in "■", "•", "\n":
            if d["description"].count(mark) != english["description"].count(mark):
                no(f"another number of {mark!r} than the English text")
        for other, name in seen:
            if other != brand and name == f.name:
                same = set(re.split(r"\n+", d["description"])) & set(re.split(r"\n+", seen[other, name]["description"]))
                if same or difflib.SequenceMatcher(None, d["title"], seen[other, name]["title"]).ratio() > 0.8:
                    no(f"the same as in {other}: {sorted(same)[:3]}")
    print(f"{brand}: {len(files)} languages")
print("\n".join(bad) or "all good")
sys.exit(bool(bad))
