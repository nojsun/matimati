"""Reads Sischo and Hollenbach, «Vocabulario del Náhuatl de Michoacán» (SIL, 2015 PDF, CC BY-NC-SA 4.0).

    python3 importar_ncl.py ncl_Diccionario.pdf > ncl_articulos.json

One article for each word, still in the spelling of the book: {"nah", "label", "senses": [{"label",
"es", "ex": [[Náhuatl, Spanish]]}], "note"}. Headwords are 12-point bold at the margin of the column;
Náhuatl is bold, labels are italic, everything else is Spanish; remarks of the editors are in brackets.
"""
import collections
import json
import re
import sys

import pdfplumber

FIRST, LAST = 4, 127         # pages of the PDF, from 0


def rows(page):
    """The lines of the page, left column first: [(kind, word)], with the margin where each starts."""
    words = page.extract_words(extra_attrs=["fontname", "size"], x_tolerance=1.5)
    words = [w for w in words if 60 < w["top"] < 735 and w["size"] < 13]
    margin = min((w["x0"] for w in words), default=0)          # facing pages have different margins
    for left, right in ((margin - 1, margin + 230), (margin + 230, 600)):
        lines = []
        for w in sorted((w for w in words if left <= w["x0"] < right), key=lambda w: w["bottom"]):
            if lines and abs(lines[-1][0]["bottom"] - w["bottom"]) < 5:
                lines[-1].append(w)
            else:
                lines.append([w])
        for line in lines:
            line.sort(key=lambda w: w["x0"])
            yield left > margin, line[0]["x0"], [("h" if w["size"] > 11.5 and "Bold" in w["fontname"] else "b" if "Bold" in w["fontname"]
                                   else "i" if "Italic" in w["fontname"] else "r", w["text"]) for w in line]


def articles(pdf):
    out = []
    for page in pdf.pages[FIRST:LAST + 1]:
        cols = collections.defaultdict(list)
        for right, x, line in rows(page):
            cols[right].append((x, line))
        for right, col in cols.items():
            edge = min(x for x, _ in col)
            for x, line in col:
                if line[0][0] == "h" and x < edge + 5:
                    out.append([])
                elif line[0][0] == "b" and edge + 22 < x < edge + 32:      # a word under another one
                    out.append([])
                    line = [("h" if all(k == "b" for k, _ in line[:n + 1]) else k, t) for n, (k, t) in enumerate(line)]
                if out:
                    out[-1] += line
    return out


def joined(ws):
    """Puts together what the change of font splits: «2» «.», and «quichihuaj» «(qu)» «e»."""
    out = []
    for k, t in ws:
        if t.startswith(".") and out and re.fullmatch(r"[1-9]", out[-1][1]):
            out[-1] = (out[-1][0], out[-1][1] + ".")
            t = t[1:]
        elif len(out) > 1 and out[-1][1] == "(qu)" and out[-2][0] == "b":
            out.pop()
            out[-1] = ("b", out[-1][1] + "qu" + t)
            continue
        elif re.fullmatch(r"[.,;:?!)]+", t) and out:
            out[-1] = (out[-1][0], out[-1][1] + t)
            continue
        if t:
            out.append((k, t))
    return out


def parse(ws):
    ws = joined(ws)
    a = {"nah": "", "label": "", "senses": [], "note": ""}
    depth, kind, sense, number = 0, "", None, ""
    for k, t in ws:
        m = re.fullmatch(r"([1-9])\.", t)
        if not depth and "[" in t and k != "b" or depth:
            depth += t.count("[") - t.count("]")
            a["note"] += " " + t
            continue
        if k == "h":
            if sense is None:
                a["nah"] += " " + t
                continue
            k = "b"
        if m or sense is None and k != "i":
            sense = {"label": "", "es": "", "ex": []}
            a["senses"].append(sense)
            kind = ""
            if m:
                continue
        if sense is None or k == "i" and not sense["es"]:
            (a if sense is None else sense)["label"] += " " + t
        elif k == "b":
            if kind != "b":
                sense["ex"].append(["", ""])
            sense["ex"][-1][0] += " " + t
        elif sense["ex"]:
            sense["ex"][-1][1] += " " + t
        else:
            sense["es"] += " " + t
        kind = "b" if k == "b" else "r"
    tidy = lambda s: re.sub(r"\s+", " ", s).strip()
    a["nah"], a["label"], a["note"] = tidy(a["nah"]), tidy(a["label"]), tidy(a["note"])
    for s in a["senses"]:
        s["label"], s["es"], s["ex"] = tidy(s["label"]), tidy(s["es"]), [[tidy(x), tidy(y)] for x, y in s["ex"]]
    a["senses"] = [s for s in a["senses"] if s["es"] or s["ex"]]
    return a


if __name__ == "__main__":
    with pdfplumber.open(sys.argv[1]) as pdf:
        found = [parse(ws) for ws in articles(pdf)]
    print("[" + ",\n".join(json.dumps(a, ensure_ascii=False) for a in found) + "]")
