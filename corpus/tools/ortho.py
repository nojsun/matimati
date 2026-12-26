"""Spelling rules shared by the importers of Corpus dictionaries.

Everything here works on ILV-style spellings (k, kw, w, tz, j) and writes
Tlâjkuilolpamitl: k, ku, u, ts, j, with the circumflex on a vowel that absorbed
another one, and transitive verbs cited with tla- instead of ki-/k-.
"""
import re
import unicodedata

VOWELS = "aeio"
HAT = str.maketrans("aeio", "âêîô")


def plain(s):
    """Without accents, diaereses or circumflexes (the ñ stays)."""
    s = s.replace("ñ", "\0")
    s = "".join(c for c in unicodedata.normalize("NFD", s) if not unicodedata.combining(c))
    return s.replace("\0", "ñ")


def sep(s):
    """An ILV spelling in Tlajkuilolpamitl letters; prefixes untouched."""
    s = plain(s.lower())
    s = s.replace("tz", "ts").replace("qu", "k").replace("jw", "u").replace("hw", "u").replace("z", "s")
    s = re.sub(r"c(?!h)", "k", s)
    s = re.sub(r"kw(?=[aeio])", "ku", s)
    s = s.replace("kw", "uk").replace("w", "u")   # nekwtli → neuktli
    return s


LETTER = re.compile(r"ch|ts|tl|ku(?=[aeioâêîô])|.")


def letters(s):
    return LETTER.findall(s)


def starts_with_cluster(s):
    """jkuiloa, xmati, tskia: what is left when a prefix absorbed a weak i."""
    l = letters(s)
    return len(l) > 1 and l[0][0] not in VOWELS and l[1][0] not in VOWELS


def tla(stem):
    """tla- before a verb stem: tla + (i)jkuiloa → tlâjkuiloa."""
    if starts_with_cluster(stem):
        return "tlâ" + stem
    if stem.startswith("i") and starts_with_cluster(stem[1:]):
        return "tlâ" + stem[1:]
    return "tla" + stem


def reflexive(prefix, stem):
    """mo-/no- before a verb stem, where the o may have been absorbed:
    mo + altia → mâltia, mo + (i)jkuiloa → môjkuiloa."""
    c = prefix[0]
    if starts_with_cluster(stem):
        return c + "ô" + stem
    return prefix + stem


# A doubled vowel inside one stem (reduplication included): it is written once.
ONE_STEM = [(re.compile(a), b) for a, b in (l.split() for l in r"""
\buu ou
ouu ou
uuej uej
tlaaai\b tlaai
\b([aeo])\1 \1
\byee ye
\b(mo|ne|te|tla|motla)aa \1a
\b(mo|ne|te|tla|motla)oo(?=[ml]) \1o
\bneii nei
ooo oo
aaa aa
eee ee
\baoo ao
chikoo chiko
chikuee chikue
kochaa kocha
tenaa tena
chichiualaa chichiuala
omaa oma
""".strip().splitlines())]
DOUBLE = re.compile(r"([aeioâêîô])([aeioâêîô])")

# ki-, ni-, ti- before a verb that starts with i (ijtoa, itta, its-, ixkaua,
# ijtlakoa, ijkak): the i- is only written once, so it has to be told here.
KI = re.compile(r"\b((?:o|ni|oni|ti|oti)?k)i(?=jto|tta|tti|ta\b|tsti|xkau|jtlako)|\b([nt])i(?=jkak\b|tstiui\b)", re.I)


def one_vowel(text):
    """No vowel is written twice. Two pieces of a word that meet in the same
    vowel take the circumflex (tla + ana → tlâna, a + altia → âltia); inside
    a stem the vowel is written once (aasini → asini).
    ki- fuses the same way with a verb in i-: ki + ijtoa → kîjtoa."""
    text = KI.sub(lambda m: (m[1] or m[2]) + "î", text)
    if not re.search(r"aa|ee|ii|oo|uu", plain(text)):
        return text
    for pattern, by in ONE_STEM:
        text = pattern.sub(by, text)
    return DOUBLE.sub(lambda m: plain(m[1]).translate(HAT) if plain(m[1]) == plain(m[2]) else m[0], text)


def ack(word):
    """The Andrews-Campbell-Karttunen spelling, without vowel length."""
    s = plain(word)
    out = []
    ls = letters(s)
    for i, l in enumerate(ls):
        nxt = ls[i + 1] if i + 1 < len(ls) else ""
        n = nxt[:1]
        if l == "k":
            out.append("qu" if n in ("e", "i") and n else "c")
        elif l == "ku":
            out.append("cu")
        elif l == "u":
            prev = ls[i - 1] if i else ""
            if n and n in VOWELS:
                out.append("hu")
            elif nxt == "k" or (nxt == "ku"):
                out.append("u")           # neuktli → neuctli
            else:
                out.append("uh" if prev else "hu")
        elif l == "s":
            out.append("c" if n in ("e", "i") and n else "z")
        elif l == "ts":
            out.append("tz")
        elif l == "j":
            out.append("h")
        else:
            out.append(l)
    return "".join(out)


def inali(word):
    """The INALI spelling: w for u, kw for ku, h for j."""
    return "".join({"ku": "kw", "u": "w", "j": "h"}.get(l, l) for l in letters(plain(word)))


if __name__ == "__main__":
    assert sep("nekwtli") == "neuktli" and sep("tzajtzi") == "tsajtsi"
    assert tla("jkuiloa") == "tlâjkuiloa" and tla("nemilia") == "tlanemilia" and tla("kua") == "tlakua"
    assert tla("tskia") == "tlâtskia" and tla("chiua") == "tlachiua" and tla("tlasa") == "tlatlasa"
    assert reflexive("mo", "jkuiloa") == "môjkuiloa"
    for w, a in {"kalli": "calli", "siuatl": "cihuatl", "tlâjtoa": "tlahtoa", "kuauitl": "cuahuitl", "neuktli": "neuctli",
                 "nokniu": "nocniuh", "metstli": "metztli", "sintli": "cintli", "tekitl": "tequitl", "michin": "michin"}.items():
        assert ack(w) == a, (w, ack(w))
    for w, a in {"kuauitl": "kwawitl", "tlâjtoa": "tlahtoa", "neuktli": "newktli", "kalli": "kalli"}.items():
        assert inali(w) == a, (w, inali(w))
    for w, one in {"aasini": "asini", "tlaana": "tlâna", "tlaaaxixa": "tlâxixa", "tlaajsi": "tlâjsi", "mooloa": "môloa", "moaaltia": "moaltia",
                   "teejekatl": "têjekatl", "kuikaamatl": "kuikâmatl", "chichikoome": "chichikome", "siuatl": "siuatl",
                   "okijtoj": "okîjtoj", "nikitta": "nikîtta", "kita": "kîta", "kitemoa": "kitemoa"}.items():
        assert one_vowel(w) == one, (w, one_vowel(w))
    print("ok")
