"""Builds data/maya/entries/*.jsonl from the two tables of the Maya dictionary.

    python3 unir_maya.py

yua_palabras.tsv: id, word, types, family, sources, Spanish, English.
    «sources» is «yua-2025; yua-2009: other spelling, another». Meanings are
    separated by « / », as many in English as in Spanish.
yua_frases.tsv: id of the word, Maya, Spanish, English, and the work the 2025
    dictionary quotes.
"""

import csv
import json
import re
import unicodedata
from collections import defaultdict
from pathlib import Path

HERE = Path(__file__).parent
OUT = HERE / "../data/maya/entries"
# Words of the same family shown on each page.
FAMILY = 12
# The longest first: k' is a letter, not k.
LETTERS = ["ch'", "ts'", "ch", "ts", "k'", "p'", "t'"]


def table(name):
    with open(HERE / name, encoding="utf-8", newline="") as f:
        return list(csv.DictReader(f, delimiter="\t", quoting=csv.QUOTE_NONE))


def initial(word):
    plain = "".join(c for c in unicodedata.normalize("NFD", word.lower()) if not unicodedata.combining(c))
    return next((x for x in LETTERS if plain.startswith(x)), plain[0])


def forms(word, sources):
    out = []
    for part in sources.split("; "):
        source, _, other = part.partition(": ")
        form = {"f": word, "v": "yucateco", "ref": source}
        if other:
            form["as"] = other.split(", ")
        out.append(form)
    return out


def main():
    words, phrases, family, same = table("yua_palabras.tsv"), defaultdict(list), defaultdict(list), defaultdict(list)
    for x in table("yua_frases.tsv"):
        example = {"text": x["maya"], "es": x["español"], "en": x["inglés"], "ref": "yua-2025"}
        if x["obra"]:
            example["cite"] = x["obra"]
        phrases[x["id"]].append(example)
    for w in words:
        same[w["palabra"]].append(w["id"])
        if w["familia"]:
            family[w["familia"]].append(w)

    files = defaultdict(list)
    for w in words:
        es, en = w["español"].split(" / "), w["inglés"].split(" / ")
        if len(es) != len(en):
            raise SystemExit(f"{w['id']}: {len(es)} meanings in Spanish, {len(en)} in English")
        entry = {"id": w["id"], "word": w["palabra"]}
        twins = same[w["palabra"]]
        if len(twins) > 1:
            entry["n"] = twins.index(w["id"]) + 1
        entry["pos"] = w["tipo"].split(",")
        entry["senses"] = [{"es": a, "en": b} for a, b in zip(es, en)]
        entry["forms"] = forms(w["palabra"], w["fuentes"])
        if w["id"] in phrases:
            entry["examples"] = phrases.pop(w["id"])
        # Its twins first, then the family, the best known and shortest words first.
        near = sorted(family[w["familia"]] if w["familia"] else [], key=lambda o: (-o["fuentes"].count("yua-"), len(o["palabra"])))
        see = [i for i in dict.fromkeys(twins + [o["id"] for o in near]) if i != w["id"]][:FAMILY]
        if see:
            entry["see"] = see
        files[re.sub("'", "_", initial(w["palabra"]))].append(entry)
    if phrases:
        raise SystemExit(f"phrases of words that are not in the table: {sorted(phrases)[:10]}")

    OUT.mkdir(parents=True, exist_ok=True)
    for old in OUT.glob("*.jsonl"):
        old.unlink()
    for letter, entries in files.items():
        with open(OUT / f"{letter}.jsonl", "w", encoding="utf-8") as f:
            f.writelines(json.dumps(e, ensure_ascii=False) + "\n" for e in entries)
    print(len(words), "words in", len(files), "files")


if __name__ == "__main__":
    main()
