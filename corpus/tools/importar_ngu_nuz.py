"""Reads the «Vocabulario comparativo del náhuatl de Guerrero y del náhuatl de
Tlamacazapa» (Aburto and Mason, SIL 2005, CC BY-NC-SA 4.0) and writes raw
entries for unir.py. The four columns are: Guerrero, Tlamacazapa, grammatical
category and Spanish.

    python3 importar_ngu_nuz.py vocabulario.pdf > ngu_nuz.json     (needs pdfplumber)
"""
import json
import re
import sys
from difflib import SequenceMatcher

import ortho
from glosas import senses

G, T = "guerrero", "tlamacazapa"
POS = {"s": "s", "s.": "s", "s (pos)": "sp", "adj": "adj", "adv": "adv", "vi": "vi", "vt": "vt", "vr": "vr",
       "vt/vr": "vt vr", "vr/vt": "vt vr", "vr/tr": "vt vr", "vr/vr": "vr", "rv": "vr", "vp": "vt", "vs": "ve",
       "v est": "ve", "v. est": "ve", "copu": "ve", "exist": "ve", "conj": "conj", "prep": "prep",
       "pron": "pron", "pron (rel)": "pron", "ind el": "int", "": "exp"}
# Verbs written with one k where k- (the object) meets a stem in k-.
KEEP_K = re.compile(r"kak[aio]|kala[kcw]|kalch|kalm|kaln|kalp|kalt|kalx|kält|kam|kapa|kapis|kasai|kawa|kawi|kaya|kechp"
                    r"|kejkoltia|kejkot|kejkowa|ketz|koch|koj|koko[jw]|kom|kont|kopa|kopi|kosti|kotew|kox(?!onia|otilia)|koya|koyo"
                    r"|kototz|kot|kaxtil|kech|kelp|konch|konij")
# Words that look alike to a person but not to the comparison, and the reverse.
SAME = {("ajaka", "yejyeka"), ("ajakatl", "yejyekatl"), ("kojtli", "kowitl"), ("kontli", "komitl")}


def rows(pdf):
    import pdfplumber
    with pdfplumber.open(pdf) as p:
        for page in p.pages[11:193]:
            for table in page.extract_tables():
                for r in table:
                    r = [(c or "").strip() for c in r]
                    if len(r) == 4 and any(r[1:]) and not r[0].startswith("Náhuatl de"):
                        yield r


def split_forms(cell):
    """«1. chawilin,\n2. pochiwistli» → [(chawilin, 0), …]; keeps homonym numbers."""
    cell = re.sub(r"\{.*?\}|\[.*?\]|\((?!\d\)).*?\)", "", cell)
    out = []
    for f in re.split(r",|/|(?:^|\s)\d\s*\.\s*|\n(?=ki|ke|ko|mo|no)", cell):
        num = re.search(r"\((\d)\)", f)
        f = re.sub(r"\(.*?(\)|$)", "", f)
        f = re.sub(r"\s+", " ", re.sub(r"\d", "", f)).strip(" .¿?¡!`-()")
        if f and "." not in f:
            out.append((f, int(num.group(1)) if num else 0))
    return out


def verb(form, pos, variant, other, gloss):
    """(form with tla-/no-/mo-, headword, object kind) for a verb."""
    w = ortho.sep(form)
    if " " in w:
        return w, w
    no = "no" if variant == G else "mo"
    refl = None
    if pos == "vt vr":
        for p in ("kino", "kimo"):
            if w.startswith(p) and len(w) > 6:
                stem = w[4:]
                t = ortho.tla(stem)
                return no + t, "mo" + t
    if re.match(r"ki[ae]wis?", form):             # kiawi, to rain: the ki- is the root
        return w, w
    if "vt" in pos and w.startswith("kua") and not w.startswith("kuajkuau"):
        # k- written once: k + ualana (toward here) → ualana, k + kualnextia → kualnextia
        here = re.match(r"kua[lj]", w) and re.search(r"\bacá\b|traer|\bvenir", gloss)
        t = "tla" + (w[1:] if here else w)
        return t, t
    if "vt" in pos and re.match(r"ku[ei]", w):
        # ueyi, uejka, uitek-, uilan-…: the k- is the object; kuepa, kuitla-, kui: it is the root
        root = re.match(r"kue(p|tl|lpach|ch|kue)|kui(tla|jkui|$|ka|ltono|li)", w)
        t = "tla" + (w if root else w[1:])
        return t, t
    if "vt" in pos and re.match(r"k(?!u)", w) and not w.startswith("ku"):
        if w.startswith("kin") and other.startswith("kin") and re.match(r"kin(ten)", form):
            stem = w[3:]
        elif w.startswith("ki"):
            stem = w[2:]
            if w in ("kita", "kitas", "kititia", "kitilia") and form in ("kita", "kitilia", "kititia"):
                stem = "i" + stem       # k + ita, see
        elif KEEP_K.match(form):
            if form.startswith(("kalch", "kalmaka")) and variant:
                stem = w
            else:
                stem = w
        else:
            stem = w[1:]
        if stem == "ita" or stem.startswith(("itili", "ititi")):
            return "tlaita" + stem[3:] if stem == "ita" else "tla" + stem, "tla" + stem
        t = ortho.tla(stem)
        return t, t
    if "vr" in pos:
        first = {"no": 2, "mo": 2}.get(w[:2])
        if first:
            stem = w[2:]
            if stem == "ta":
                return no[0] + "ôta", "môta"
            return ortho.reflexive(no, stem), ortho.reflexive("mo", stem)
        if re.match(r"[nm][aeio]", w):          # n + altia: the o was absorbed
            v = w[1].translate(ortho.HAT)
            if w[1] == "o":
                v = "o"
            return w[0] + v + w[2:], "m" + v + w[2:]
    return w, w


def headword(form, pos):
    """The central form: Guerrero kajli and Tlamacazapa kali → kalli."""
    w = form
    if pos.startswith("v") and pos != "ve":
        if not re.search(r"(^|tla)koua$|poua$", w):      # the u of koua and poua is part of the root
            w = re.sub(r"oua$", "oa", w)
        return w
    w = re.sub(r"jl(?=[aeio])", "ll" , w)
    if "s" in pos.split() and " " not in w:
        w = re.sub(r"(?<=[aeio])l$", "lli", w)
        w = re.sub(r"(?<=[aeio])li$", "lli", w)
        w = re.sub(r"(jk|t|ch|n|x|s|uj|j|k)ki$", lambda m: m.group(0), w)
    return w


def skeleton(w):
    w = ortho.plain(w)
    w = re.sub(r"^(motla|notla|tla|mo|no)(?=...)", "", w)
    w = re.sub(r"(tsintli|tsin|tzin)$", "T", w)
    w = re.sub(r"(jketl|ketl|jki|ki)$", "K", w)
    w = re.sub(r"(tli|tl|lli|li)$", "", w)
    return re.sub(r"(.)\1", r"\1", w.replace("j", "").replace("u", ""))


def cognate(a, b):
    if (a, b) in SAME:
        return True
    x, y = skeleton(a), skeleton(b)
    if not x or not y:
        return x == y
    r = SequenceMatcher(None, x, y).ratio()
    return r >= (0.76 if min(len(x), len(y)) > 3 else 0.8)


# Filed as intransitive or reflexive in the draft, but their ki- is an object.
TRANSITIVE = {"kikwapitzowa": "vt", "kikwitia": "vt", "kilkawa": "vt", "kipopolowa": "vt", "kitlajsolwilia": "vt", "kitoka": "vt",
              "kiyolajmana": "vt", "kitejtemolia": "vt", "kimonetlatilia": "vt vr", "kimotlatzinilia": "vt vr",
              "kimoxijxitinilia": "vt vr", "kinoiknotlajtlanilia": "vt vr", "kinokajkayawilia": "vt vr",
              "kinotëtzawilia": "vt vr", "kinoyolkwitia": "vt vr", "kitejtemowilia": "vt",
              "kimotetzanwia": "vt vr", "kimokwitia": "vt vr", "keyewaj": "vt"}


def main(pdf):
    out = []
    source = rows(pdf) if pdf.endswith(".pdf") else (r[-4:] for r in json.load(open(pdf)))
    for g, t, cat, es in source:
        codes = [POS.get(re.sub(r"^\d+\s*\.\s*", "", c).strip(" ."), None) for c in cat.split("\n")] or ["exp"]
        codes = [c for c in dict.fromkeys(codes) if c]
        pos = " ".join(dict.fromkeys(" ".join(codes).split())) or "exp"
        kind = "vt vr" if pos in ("vt vr", "vr vt") else pos
        gf, tf = split_forms(g), split_forms(t)
        if not gf or not senses(es):
            continue
        groups = []
        for col, forms, others in ((G, gf, tf), (T, tf, gf)):
            for f, n in forms:
                if re.search(r"[=:;¿?]", f):
                    continue
                f = re.sub(r"\s*\(.*", "", f)
                other = others[0][0] if others else ""
                own = TRANSITIVE.get(f, kind) if pos in ("vi", "vr", "exp") else kind
                form, head = verb(f, own, col, other, es) if own.startswith("v") and own != "ve" else (ortho.sep(f),) * 2
                head = headword(head, own)
                # kitlajkwilowa next to kijkwilowa: the tla- is already there.
                first = groups[0][0]["cabeza"] if groups else ""
                if head.startswith("tlatla") and ortho.plain(first) == head[3:]:
                    form, head = form[3:], first
                item = {"forma": form, "variante": col, "fuente": f, "n": n, "cabeza": head,
                        "larga": bool(re.search("[äëïö]", f))}
                if own != kind:
                    item["pos"] = own
                for gr in groups:
                    if any(cognate(h["cabeza"], head) or (h["fuente"], f) in SAME for h in gr):
                        gr.append(item)
                        break
                else:
                    groups.append([item])
        out.append({"grupos": groups, "pos": pos, "es": senses(es)})
    json.dump(out, sys.stdout, ensure_ascii=False)


if __name__ == "__main__":
    main(sys.argv[1])
