"""Splits the Spanish glosses of a dictionary into senses and pieces, the unit
that is translated into English (glosas_en.tsv: Spanish piece → English)."""
import re

# "(para él)" and the like: what an applicative or reflexive verb adds.
TAGS = [
    (r"\(para (él|ella|él/élla|él, ella)\)", "para alguien", "for someone"),
    (r"\((para|por|a|de|en)?\s*s[íi]\s+mism[oa]s?\)", "a sí mismo", "to oneself"),
    (r"\((él|ella|ellos|éllas)( sí)? mi[sd]m[oa]s?\)", "a sí mismo", "to oneself"),
    (r"\(para (él|ella) mismo?a?\)", "para sí mismo", "for oneself"),
    (r"\((a|de|por|con|hacia|acerca de) (él|ella|alguien)\)", "", ""),
    (r"(?<=[aeií]r) a él(/ella|/élla)?$", "", ""),
]
SUFFIXES = [(" a alguien", " someone"), (" algo/alguien", " something or someone"), (" alguien", " someone"),
            (" algo", " something"), (" a la gente", " people"), (" a las personas", " people")]


# Slips of the vocabulary's draft that would confuse a reader.
TYPOS = {"ca+D1130sa": "casa", "abrir para él)": "abrir (para él)", "odio (": "odio) (", "señal de odio": "señal de odio)",
         "odio))": "odio)", "hacer comida de ..., ": "", "(tirado o acostado": "(tirado o acostado)", "acostado))": "acostado)",
         "(zoquiyaquej?": "", "…": "..."}


def senses(gloss):
    g = re.sub(r"\{.*?\}|\[.*?\]", "", gloss)
    g = re.sub(r"\s+", " ", g).strip(" ,.;")
    for wrong, right in TYPOS.items():
        g = g.replace(wrong, right)
    parts = re.split(r"(?:^|(?<=[ ,.;/)]))\d{1,2}[ab]?\s*(?:[.,]\s*|\s(?=[a-zá]))", g)
    return [p.strip(" ,;.") for p in parts if p.strip(" ,;.")]


def base(sense):
    """The sense without its tags, and the tags in Spanish and English."""
    es, en = [], []
    for pattern, tag_es, tag_en in TAGS:
        if re.search(pattern, sense):
            sense = re.sub(pattern, "", sense)
            if tag_es and tag_es not in es:
                es.append(tag_es)
                en.append(tag_en)
    return re.sub(r"\s+", " ", sense).strip(" ,;."), es, en


def pieces(sense):
    out, depth, cur = [], 0, ""
    for ch in sense:
        depth += (ch == "(") - (ch == ")" and depth > 0)
        if ch in ",;" and depth == 0:
            out.append(cur)
            cur = ""
        else:
            cur += ch
    out.append(cur)
    out = [re.sub(r"^\d+[ab]?\.?\s+", "", re.sub(r"\s+", " ", p).strip(" .;,")) for p in out]
    out = [p for p in out if p]
    return list(dict.fromkeys(out))


def key(piece):
    """What is looked up in glosas_en.tsv, and the English suffix to add."""
    q = re.sub(r"\((a|as|os|es)\)", "", piece).strip(" ¿?¡!")
    suffix = ""
    for s, e in SUFFIXES:
        if q.endswith(s) and re.match(r"\w+[aeií]r(l[oea]s?)?\b", q):
            q, suffix = q[: -len(s)], e
            break
    m = re.fullmatch(r"(\w+[aeií]r)(l[oea]s?|sel[oea]s?)", q)
    if m:
        q = m.group(1)
    return q.lower(), suffix
