"""Reads the Náhuatl–Spanish half of Wolgemuth, Minter, Hernández, Pérez and
Hurst, «Diccionario náhuatl de los municipios de Mecayapan y Tatahuicapan de
Juárez, Veracruz» (ILV, 2nd electronic edition, 2002).

    python3 importar_nhx.py diccionario.pdf > nhx.tsv

Its terms allow non-profit copies «siempre que no se altere en forma alguna»,
so every article is kept word for word: spelling, examples and Spanish, with
*bold* and _italics_ as printed. One article a line; subentries after « ¶ ».
unir.py shows it as a quotation, apart from what Corpus adds.
"""
import sys
import unicodedata

import pdfplumber

FIRST, LAST = 23, 230        # pages of the PDF, from 0
EDGES = (46.8, 208.8)        # where the lines of each column start
# What the book's own font draws for these characters: long vowels are underlined.
LOW = "\u0331"
GLYPHS = {"â": "a" + LOW, "ê": "e" + LOW, "î": "i" + LOW, "ô": "o" + LOW, "û": "u" + LOW,
          "ã": "a" + LOW + "\u0301", "ÿ": "e" + LOW + "\u0301", "ï": "i" + LOW + "\u0301", "õ": "o" + LOW + "\u0301",
          "¬": "'"}
GLYPHS |= {k.upper(): v[0].upper() + v[1:] for k, v in GLYPHS.items() if k.isalpha() and k != "ÿ"}

RAISED = str.maketrans("123456", "¹²³⁴⁵⁶")


def printed(text):
    return "".join(GLYPHS.get(c, c) for c in text)


def kind(font):
    return "*" if "Bold" in font else "_" if "Italic" in font else ""


def columns(page):
    """The lines of each column: (x, [(kind, text, space before)])."""
    words = page.extract_words(extra_attrs=["fontname", "size"], x_tolerance=1.2, keep_blank_chars=False)
    words = [w for w in words if 34 < w["top"] < 540 and w["size"] < 11.5]
    middle = page.width / 2 + 8
    for ws in ([w for w in words if w["x0"] < middle], [w for w in words if w["x0"] >= middle]):
        rows = []
        for w in sorted(ws, key=lambda w: (w["size"] < 8, w["bottom"])):
            if w["size"] < 8:           # a raised number belongs to the line just below it
                next(r for r in rows if r[0]["bottom"] > w["bottom"]).append(w)
            elif rows and abs(rows[-1][0]["bottom"] - w["bottom"]) < 5:
                rows[-1].append(w)
            else:
                rows.append([w])
        for r in rows:
            r.sort(key=lambda w: w["x0"])
        yield [(r[0]["x0"], [(kind(w["fontname"]), printed(w["text"]).translate(RAISED if w["size"] < 8 else {}), i > 0 and w["x0"] - r[i - 1]["x1"] > 1 and r[i - 1]["size"] > 8)
                             for i, w in enumerate(r)]) for r in rows]


def unfinished(ws):
    """An example in bold that has not reached its full stop."""
    run = []
    for k, t, _ in reversed(ws):
        if k != "*":
            break
        run.insert(0, t)
    return 0 < len(run) < len(ws) and run[0].lstrip("¿¡—")[:1].isupper() and run[-1][-1] not in ".?!…"


def articles(pages):
    """A line at the margin opens an article; one 14 points further in, in bold, a subentry."""
    out = []
    for page in pages:
        for col, edge in zip(page, EDGES):
            for x, ws in col:
                d = x - edge
                now = out[-1][-1] if out else []
                text = "".join(t for _, t, _ in now)
                # An open bracket or a list of headwords goes on, wherever the line starts.
                goes_on = text.count("[") > text.count("]") or (text.endswith(",") and all(k for k, _, _ in now)) or unfinished(now)
                if d < 4 and ws[0][0] == "*" and not goes_on:
                    out.append([list(ws)])
                elif 11 < d < 17 and ws[0][0] == "*" and out and not goes_on:
                    out[-1].append(list(ws))
                elif out:
                    k, t, _ = ws[0]
                    last = now[-1]
                    broken = last[1].endswith("-") and len(last[1]) > 1 and last[0] == k and t[0].islower()
                    if broken:          # a word divided at the end of the line
                        now[-1] = (k, last[1][:-1] + t, last[2])
                    else:
                        now.append((k, t, True))
                    now += ws[1:]
    return out


def markup(ws):
    out, now = "", ""
    for k, t, space in ws:
        gap = " " if space and out else ""
        if not any(c.isalnum() for c in t) and not now:
            k = ""
        if k != now:
            out += now + gap + k
        else:
            out += gap
        out += t
        now = k
    return unicodedata.normalize("NFC", out + now)


if __name__ == "__main__":
    pages = [list(columns(p)) for p in pdfplumber.open(sys.argv[1]).pages[FIRST:LAST]]
    for a in articles(pages):
        # «Error! Objects cannot be created…» is a slip of the file, not text of the dictionary.
        print(" ¶ ".join(markup(ws) for ws in a if ws[0][1] != "Error!"))
