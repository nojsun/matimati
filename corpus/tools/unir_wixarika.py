"""Builds data/wixarika/entries/*.jsonl from the two tables of the Wixárika dictionary.

    python3 unir_wixarika.py

hch_palabras.tsv: id, word, types, plural, verb of the conjugator, sources,
    Spanish, English. «sources» is «hch-2007; hch-1954: other spelling, another».
    The plural is an ending (-te) or the whole word. Meanings are separated by
    « / », as many in English as in Spanish.
hch_frases.tsv: id of the word, Wixárika, Spanish, English, source.
"""

import csv
import json
import re
import unicodedata
from collections import defaultdict
from pathlib import Path

HERE = Path(__file__).parent
OUT = HERE / "../data/wixarika/entries"
# Words with the same meaning shown on each page.
SAME = 8


def table(name):
    with open(HERE / name, encoding="utf-8", newline="") as f:
        return list(csv.DictReader(f, delimiter="\t", quoting=csv.QUOTE_NONE))


def initial(word):
    """The file of a word: its first letter, with i for ɨ."""
    plain = "".join(c for c in unicodedata.normalize("NFD", word.lower()) if not unicodedata.combining(c))
    plain = plain.lstrip("'").replace("ɨ", "i")
    return next((x for x in ("kw", "ts") if plain.startswith(x)), plain[0])


def forms(word, sources):
    out = []
    for part in sources.split("; "):
        source, _, other = part.partition(": ")
        form = {"f": word, "v": "wixarika", "ref": source}
        if other:
            form["as"] = other.split(", ")
        out.append(form)
    return out


def plural(text):
    if not text.startswith("-"):
        return {"es": f"Plural: {text}.", "en": f"Plural: {text}."}
    endings = text.split(", ")
    return {
        "es": f"El plural se forma con {' o '.join(endings)}.",
        "en": f"The plural is formed with {' or '.join(endings)}.",
    }


def pieces(spanish):
    """«sol, día / luz» → sol, día, luz; without notes in brackets."""
    plain = re.sub(r"\([^)]*\)", "", spanish)
    return {p.strip() for p in re.split(r",| / ", plain) if len(p.strip()) > 2}


def main():
    words, phrases, same, meaning = table("hch_palabras.tsv"), defaultdict(list), defaultdict(list), defaultdict(list)
    for x in table("hch_frases.tsv"):
        phrases[x["id"]].append({"text": x["wixárika"], "es": x["español"], "en": x["inglés"], "ref": x["fuente"]})
    for w in words:
        same[w["palabra"]].append(w["id"])
        # Every «name of a man» is not a related word.
        if "np" not in w["tipo"].split(","):
            for p in pieces(w["español"]):
                meaning[p].append(w["id"])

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
        near = [i for p in sorted(pieces(w["español"])) for i in meaning[p]] if "np" not in entry["pos"] else []
        see = [i for i in dict.fromkeys(twins + near) if i != w["id"]][:SAME]
        if see:
            entry["see"] = see
        if w["conjugador"]:
            entry["conj"] = w["conjugador"]
        if w["plural"]:
            entry["use"] = plural(w["plural"])
        files[initial(w["palabra"])].append(entry)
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
