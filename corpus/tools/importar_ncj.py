"""Reads the Náhuatl–Spanish half of Brockway, Hershey de Brockway and Santos
Valdés, «Diccionario náhuatl del norte del estado de Puebla» (ILV, 2018 PDF).

    python3 importar_ncj.py diccionario.pdf > ncj.json

Writes raw entries for unir.py, with the sentences that show how a word is used. Bold is Náhuatl,
italics are the labels, everything else is Spanish.
"""
import collections
import json
import re
import sys

import pdfplumber

import clasico

FIRST, LAST = 21, 283        # pages of the PDF, from 0
CLASS = re.compile(r"^(adj|adv|art|conj|interj|part|posp|pref|prep|pron|s|suf|v|vt|vi|vr|vti|aux|met|prnl|rec|pl|pos|sing|irr|interr|rel|pers|m|f|reg|cort)\.?$")


def kind(font):
    return "b" if "Bold" in font else "i" if "Italic" in font else "r"


def lines(page):
    """The lines of the page, left column first: (indent, [(kind, word)])."""
    words = page.extract_words(extra_attrs=["fontname", "size"], x_tolerance=1.5, keep_blank_chars=False)
    words = [w for w in words if w["top"] > 40 and 9.5 < w["size"] < 10.6]
    out = []
    for left, right in ((40, 232), (232, 468)):
        ws = [w for w in words if left <= w["x0"] < right]
        if not ws:
            continue
        rows = {}
        for w in ws:
            top = next((t for t in rows if abs(t - w["top"]) < 4), w["top"])
            rows.setdefault(top, []).append(w)
        rows = [sorted(rows[t], key=lambda w: w["x0"]) for t in sorted(rows)]
        out.append([(r[0]["x0"], r[0]["top"], [(kind(w["fontname"]), w["text"]) for w in r]) for r in rows])
    return out


def articles(pages):
    """Groups the lines: a word at the margin opens an article, one further in
    a subentry; everything else goes on from the line before."""
    out = []
    for page in pages:
        for col in page:
            if not col:
                continue
            # Most lines go on from another one, 7 points inside the margin.
            edge = collections.Counter(round(x) for x, _, _ in col).most_common(1)[0][0] - 7
            if not (53 <= edge <= 58 or 242 <= edge <= 247):
                edge = 55 if edge < 200 else 244.5
            for x, _, ws in col:
                d = x - edge
                if ws[0][0] == "b" and d < 4:
                    out.append((False, list(ws)))
                elif ws[0][0] == "b" and 10 < d < 16 and out:
                    out.append((True, list(ws)))
                elif out and d < 60:
                    out[-1][1].extend(["\n", w] if n == 0 else w for n, w in enumerate(ws))
    return out


def flat(ws):
    """Joins the words split at the end of a line."""
    out = []
    for w in ws:
        if isinstance(w, list) and w[0] == "\n":
            k, t = w[1]
            if out and out[-1][1].endswith("-") and out[-1][0] == k and len(out[-1][1]) > 1:
                out[-1] = (k, out[-1][1][:-1] + t)
            else:
                out.append((k, t))
        else:
            out.append(tuple(w))
    return out


REMARK = {"Véase", "Sinón.", "Variante", "Variantes", "Sinóns.", "véase"}


def parse(ws):
    a = {"nah": [], "class": [], "senses": []}
    i = 0
    while i < len(ws) and ws[i][0] == "b":
        a["nah"].append(ws[i][1])
        i += 1
    sense, mode = None, "class"

    def new():
        s = {"class": [], "es": [], "nah": [], "tr": []}
        a["senses"].append(s)
        return s

    remark = None
    depth = 0
    for k, t in ws[i:]:
        if t in REMARK:
            remark = t.rstrip(".").lower()
            a.setdefault(remark, [])
            continue
        if remark:
            if k == "b":
                a[remark].append(t)
                continue
            if t in {",", ";"} or k == "i":
                continue
            remark = None
        if t.startswith("[") or depth:
            depth += t.count("[") - t.count("]")
            a.setdefault("note", []).append(t)
            continue
        if re.fullmatch(r"\d\.", t) and k != "b":
            sense = new()
            continue
        if k == "i" and CLASS.match(t) and (sense is None or not sense["es"]):
            (sense or a)["class"].append(t.rstrip("."))
            continue
        if sense is None:
            sense = new()
        if k == "b":
            sense["nah"].append(t)
        elif sense["nah"]:
            sense["tr"].append(t)
        else:
            sense["es"].append(t)
    a["nah"] = " ".join(a["nah"])
    for s in a["senses"]:
        for f in ("es", "nah", "tr"):
            s[f] = re.sub(r"\s+([.,;:)?!])", r"\1", " ".join(s[f])).replace("( ", "(")
    a["note"] = " ".join(a.get("note", []))
    return a


POS = {"vt": "vt", "vti": "vt", "vi": "vi", "vr": "vr", "v rec": "vr", "v met": "vi", "s": "s", "s pos": "sp", "adj": "adj",
       "adv": "adv", "adv m": "adv", "pron": "pron", "pron rel": "pron", "pron interr": "int", "prep": "prep", "conj": "conj",
       "v": "vi", "v aux": "vi", "part": "adv", "interj": "exp", "art": "pron", "pref": "", "suf": ""}


def letters(s):
    """His spelling (cuahuitl, tzotzoma) in Tlâjkuilolpamitl letters, in words or whole sentences."""
    out = []
    for w in re.split(r"([\wáéíóúñü]+)", s):
        low = w.lower()
        if re.search(r"[bdfgrñáéíóúv]", low) or not low.isalpha():
            out.append(w)           # a Spanish word or a name
            continue
        x = low.replace("tz", "ts").replace("ch", "\1")
        x = re.sub(r"hu(?=[aeio])", "u", x)
        x = re.sub(r"qu(?=[ei])", "k", x)
        x = re.sub(r"c(?=[ei])", "s", x).replace("z", "s")
        x = x.replace("c", "k").replace("q", "k").replace("h", "j").replace("\1", "ch")
        x = re.sub(r"^tlaj(?=kuil|tol|toa|toua|tlako)", "tlâj", x)
        x = re.sub(r"(?<=[a-z]i)ya(?=$|j$|jke$)", "a", x) if len(x) > 4 else x
        out.append(x[0].upper() + x[1:] if w[0].isupper() else x)
    return "".join(out)


ROOT_UA = re.compile(r"(^|tla|mo)(koua|poua|soua|noua)$|tlapoua$")


def headword(form, pos):
    w = letters(form)
    if pos in ("vt", "vr", "vi"):
        if not ROOT_UA.search(w):
            w = re.sub(r"oua$", "oa", w)
        if pos == "vt" and w.startswith("ki"):
            stem = w[2:]
            w = clasico.tla("i" + stem if stem in ("ta", "tilia", "titia") else re.sub(r"^ii", "i", stem))
        elif pos == "vr" and w.startswith("mo"):
            w = clasico.mo(w[2:])
    if pos == "s":
        w = re.sub(r"(?<=[aeio])li$", "lli", w)
    return w


def entries(arts):
    for a in arts:
        cls = " ".join(a["class"]) or " ".join(a["senses"][0]["class"] if a["senses"] else "")
        pos = POS.get(cls, "exp")
        nah = a["nah"].strip(" .;")
        if not pos or not a["senses"] or nah.startswith("-") or nah.endswith("-"):
            continue
        if pos == "vi" and nah.startswith("mo") and "vr" in cls:
            pos = "vr"
        form = letters(nah)
        head = headword(nah, pos)
        if pos in ("vt", "vr"):
            form = head if head.startswith(("tla", "tlâ", "mo", "mô")) else form
        senses = [s["es"].strip(" .,;") for s in a["senses"] if s["es"].strip(" .,;")]
        senses = [re.sub(r"\s+", " ", s) for s in senses]
        phrases = [{"nah": letters(s["nah"]), "es": s["tr"]} for s in a["senses"] if s["nah"] and s["tr"]]
        if senses:
            item = {"forma": form, "variante": "puebla-norte", "fuente": nah, "n": 0, "cabeza": head, "larga": False}
            yield {"grupos": [[item]], "pos": pos, "es": senses, "ref": "ncj", "frases": phrases}


if __name__ == "__main__":
    if sys.argv[1].endswith(".json"):       # the lines, already read
        pages = json.load(open(sys.argv[1]))
    else:
        pages = [lines(p) for p in pdfplumber.open(sys.argv[1]).pages[FIRST:LAST]]
    arts = [parse(flat(ws)) for _, ws in articles(pages)]
    arts = arts[: next(i for i, a in enumerate(arts) if i > 4000 and a["nah"] == "a")]      # «a» opens the Spanish half
    json.dump(list(entries(arts)), sys.stdout, ensure_ascii=False)
