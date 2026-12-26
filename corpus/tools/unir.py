"""Joins the raw entries of the importers into the dictionary's data files.

One word is one entry, whatever its spelling or dialect; unrelated words with
the same meaning are separate entries that point to each other.

    python3 unir.py ngu_nuz.json      writes ../data/nahuatl/entries/*.jsonl
    python3 unir.py ngu_nuz.json missing.txt      also lists what has no English
"""
import collections
import json
import pathlib
import re
import sys

import ortho
from glosas import SUFFIXES, base, key, pieces

HERE = pathlib.Path(__file__).parent
ROOT = HERE.parent
CONJ = ROOT.parent / "coniugatio" / "data" / "languages"
VERBS = {"vi", "vt", "vr"}
ORDER = ["centro", "clasico", "tlamacazapa", "hueyapan", "guerrero", "bajio", "michoacan", "mecayapan"]


def table(name):
    for line in (HERE / name).read_text(encoding="utf-8").splitlines():
        if line.strip() and not line.startswith("#"):
            yield line.split("|")


ENGLISH, SPANISH = {}, {}      # the Spanish only where the source has a slip
for f in sorted(HERE.glob("glosas_en*.tsv")):
    for line in f.read_text(encoding="utf-8").splitlines():
        if "\t" in line:
            k, en, *es = line.split("\t")
            ENGLISH[k] = en
            if es:
                SPANISH[k] = es[0]
MISSING = collections.Counter()


def english(piece):
    whole = piece.lower()
    if whole in ENGLISH and key(piece)[1]:
        return ENGLISH[whole]     # word order: «take something out», not «take out something»
    k, suffix = key(piece)
    en = ENGLISH.get(k)
    if not en:
        MISSING[k] += 1
        return None
    return en + suffix


def spanish(piece):
    """The piece, corrected if the source has a slip."""
    if piece.lower() in SPANISH:
        return SPANISH[piece.lower()]
    k, suffix = key(piece)
    if k not in SPANISH:
        return piece
    return SPANISH[k] + next((s for s, e in SUFFIXES if e == suffix and piece.endswith(s)), "")


def translate(sense):
    b, tag_es, tag_en = base(sense)
    ps = pieces(b)
    whole = SPANISH.get(b.lower()) or ", ".join(dict.fromkeys(map(spanish, ps)))
    es = whole + (f" ({', '.join(tag_es)})" if tag_es else "")
    en = [english(p) for p in ps]
    if len(ps) > 1 and b.lower() in ENGLISH:      # «mango, cabo»: the handle, not the fruit
        en = [ENGLISH[b.lower()]]
    out = {"es": es}
    if en and all(en):
        text = ", ".join(dict.fromkeys(w for e in en for w in e.split(", ")))
        if "for someone" in tag_en and text.endswith(" for"):
            text += " someone"
        # «build someone's house» already says for whom.
        tag_en = [t for t in tag_en if t.split()[-1] not in text]
        out["en"] = text + (f" ({', '.join(tag_en)})" if tag_en else "")
    return out


CIRCUMFLEX = [(re.compile(r"^tlaj(?=kuil|tol|toa|toua|toan|tlako)"), "tlâj")]


def central(w, pos, hatted):
    """Last touches on a headword: the fusion mark and -iya → -ia in verbs."""
    if VERBS & set(pos.split()):
        w = re.sub(r"(?<=[a-zâ]i)ya$", "a", w)
    for pattern, by in CIRCUMFLEX:
        w = pattern.sub(by, w)
    return hatted.get(w, w)


def hat_form(form, word):
    """tlajkuiloua under tlâjkuiloa is written tlâjkuiloua too."""
    if word.startswith("tlâ") and form.startswith("tla") and form[3:6] == word[3:6]:
        return "tlâ" + form[3:]
    return form


class Dictionary:
    def __init__(self):
        self.entries = {}
        self.keyed = {}
        self.use = {}
        self.possessed = set()
        for head, forms, es, en in table("palabras_clave.tsv"):
            self.use[head] = (es, en)
            for f in forms.split(","):
                self.keyed[f.lstrip("*")] = head
                if f.startswith("*"):
                    self.possessed.add(f[1:])

    def entry(self, head, pos, homonym):
        verb = bool(VERBS & set(pos.split()))
        k = (head, verb, homonym)
        if head in self.use and homonym in (0, 1, "larga"):
            k = (head, verb, 0) if homonym != "larga" else k
        e = self.entries.get(k)
        if not e:
            e = self.entries[k] = {"word": head, "pos": [], "senses": [], "forms": [], "examples": [], "see": []}
        for p in pos.split():
            p = "s" if p == "sp" and head in self.use else p
            if p not in e["pos"]:
                e["pos"].append(p)
        return k, e


def add_form(e, form, variant, source, ref, possessed=False):
    for f in e["forms"]:
        if f["f"] == form and f["v"] == variant:
            if source and source not in f.setdefault("as", []):
                f["as"].append(source)
            return
    f = {"f": form, "v": variant, "ref": ref}
    if source:
        f["as"] = [source]
    if possessed:
        f["poss"] = True
    e["forms"].append(f)


def add_senses(e, senses):
    """Adds the senses that say something new («comer algo» after «comer» does not)."""
    def keys(s):
        return {re.sub(r"[()]", "", key(p)[0]) for p in pieces(re.sub(r" \([^()]*\)$", "", s["es"]))}
    have = set().union(*(keys(s) for s in e["senses"]))
    for s in senses:
        new = keys(s) - have
        if new:
            have |= new
            e["senses"].append(s)


def load_vocabulary(d, raw):
    hatted = {}
    for r in raw:
        if "vt" in r["pos"]:
            for g in r["grupos"]:
                for i in g:
                    if "â" in i["cabeza"][:4]:
                        hatted.setdefault(ortho.plain(i["cabeza"]), i["cabeza"])
    for r in raw:
        keys = []
        for g in r["grupos"]:
            heads = [i["cabeza"] for i in g]
            head = heads[0]
            # Guerrero no-/n- for the reflexive, mo-/m- everywhere else.
            if len(heads) > 1 and head[0] == "n" and heads[-1][0] == "m" and g[-1]["variante"] == "tlamacazapa":
                head = "m" + head[1:]
            head = next((d.keyed[h] for h in heads if h in d.keyed), None) or central(head, next((i["pos"] for i in g if "pos" in i), r["pos"]), hatted)
            head = d.keyed.get(head, head)
            n = next((i["n"] for i in g if i["n"]), 0) or ("larga" if any(i["larga"] for i in g) else 0)
            if head in ("xiuitl", "kema"):
                n = 0
            pos = next((i["pos"] for i in g if "pos" in i), r["pos"])
            k, e = d.entry(head, pos, n)
            for i in g:
                add_form(e, hat_form(i["forma"], e["word"]), i["variante"], i["fuente"], "ngu-nuz", i["cabeza"] in d.possessed)
            strip = any(i["cabeza"] in d.possessed for i in g)
            ss = [translate(re.sub(r"\bsus? ", "", s) if strip else s) for s in r["es"]]
            add_senses(e, ss)
            keys.append(k)
        for k in keys:
            for o in keys:
                if o != k and o not in d.entries[k]["see"]:
                    d.entries[k]["see"].append(o)


# Words too common to file a phrase under, unless it has nothing else.
SMALL = set("""ka san se ma mas on in amo ika sa de kej xe ye non nin nion no xok x maka para tla kemach ken pan ipan iuan ok
    okse seki aman kine keman kampa kan ne itech niman uejka kuali kualli ueyi mochi chika uiliui miyek pero semi maski yeua sekan""".split())
# Forms inside phrases that prefix cutting alone does not lead to their word.
INSIDE = dict(p.split("=") for p in """
chiua=tlachiua ajsis=ajsi insepan=sekan kajsitika=tlaajsi tlekaj=tlen kan=kanon kanion=kanon yokipoluilij=tlapolouilia
nakaska=nakastli xueka=uejka ouejtikaj=ouijtikaj seidoj=chika totauan=tajtli xoxouik=xoxoktik tikaj=kenion kochij=kochi kich=kech
xkaj=kuali kistij=kisa kaman=keman mouikaj=mouika tleko=tletl motlalojtikaj=motlaloa ke=kej tokaki=tlatoka
""".split())


def load_phrases(d):
    """«kikua metstli» is a phrase, not a word: it goes under its words."""
    phrases = [(k, e) for k, e in d.entries.items() if " " in e["word"]]
    for k, _ in phrases:
        del d.entries[k]
    gone = {k for k, _ in phrases}
    index = {}
    for exact in (True, False):
        for k, e in d.entries.items():
            words = [e["word"]] if exact else [w for f in e["forms"] for w in [f["f"], *map(ortho.sep, f.get("as", []))]]
            for w in words:
                index.setdefault(ortho.plain(w), k)
        for e in d.entries.values():
            e["see"] = [s for s in e["see"] if s not in gone]

    def find(token):
        w = ortho.plain(ortho.one_vowel(INSIDE.get(token, token)))
        if w in index:
            return index[w]
        for p in ("xki", "x", "kin", "ki", "k", "ni", "ti", "no", "mo", "i", "te"):
            rest = w.removeprefix(p)
            for stem in (rest, rest.removesuffix("j")):
                if rest != w and len(stem) > 2:
                    for guess in ("tla" + stem, "mo" + stem, stem, stem + "tl", stem + "tli", stem + "li"):
                        if guess in index:
                            return index[guess]
        return None

    for _, e in phrases:
        tokens = re.findall(r"[^\W\d_]+", e["word"].split("(")[0])
        homes = [(t, find(t)) for t in tokens]
        good = [k for t, k in homes if k and t not in SMALL] or [k for t, k in homes if k]
        if not good:
            print("phrase without a word:", e["word"])
        phrase = {"nah": e["word"].split("(")[0].strip(), "es": "; ".join(s["es"] for s in e["senses"]),
                  "en": "; ".join(s["en"] for s in e["senses"]), "ref": e["forms"][0]["ref"]}
        for k in dict.fromkeys(good):
            if phrase not in d.entries[k]["examples"]:
                d.entries[k]["examples"].append(phrase)
        if "-v" in sys.argv:
            print(e["word"], "→", ", ".join(k[0] for k in dict.fromkeys(good)), "| missing:", [t for t, k in homes if not k])


# Verbs of the conjugator whose headword is not simply their own form.
CONJUGATOR = {
    "guerrero": {"tlaita": "tlâtta", "tlapiya": "tlapia", "tlapaleuia": "tlapaleuia", "notlaloua": "motlaloa",
                 "nokuepa": "mokuepa", "noseuia": "moseuia", "tlâjkuiloua": "tlâjkuiloa"},
    "mecayapan": {"taita": "tlâtta", "tapia": "tlapia", "takuika": "kuika", "asi": "ajsi", "tisi": "tesi",
                  "maltia": "mâltia", "motalia": "motlalia", "motaloua": "motlaloa", "tekipanoua": "tekipanoa",
                  "panoua": "pano", "tapoloua": "tlapoloa", "tâjtoua": "tlâjtoa", "temoua": "temo",
                  "tailpia": "tlâlpia", "tilana": "tlatilana"},
    "bajio": {"łasojła": "tlatlasojtla", "łâjtoua": "tlâjtoa", "łakakia": "tlakaki", "łaxpana": "tlâchpana", "łapoloua": "tlapoloa",
              "kochia": "kochi", "yolia": "yoli", "pakia": "paki", "kalakia": "kalaki", "neknemia": "nejnemi",
              "panoua": "pano", "tekipanoua": "tekipanoa", "motaloua": "motlaloa", "ueueyoka": "uiuiyoka"},
}
CONJ_FILES = {"centro": "nahuatl", "guerrero": "guerrero", "mecayapan": "mecayapan", "bajio": "bajio"}
SAME_VERB = {"temo": "temoa", "pano": "panoa", "tlâlpia": "tlaijilpia", "tlatlasojtla": "tlatlajsojtla"}


def load_conjugator(d):
    for variant, slug in CONJ_FILES.items():
        es = json.loads((CONJ / f"{slug}.json").read_text(encoding="utf-8"))["conjugation"]["lexicon"]
        en = json.loads((CONJ / "en" / f"{slug}.json").read_text(encoding="utf-8"))
        en = {x["entry"]: x["meaning"] for x in en["conjugation"]["lexicon"] if "meaning" in x}
        for v in es:
            form = v["entry"]
            head = CONJUGATOR.get(variant, {}).get(form)
            if not head:
                head = {"mecayapan": re.sub(r"^ta", "tla", form), "bajio": form.replace("ł", "tl")}.get(variant, form)
            pos = {"mo": "vr", None: "vi"}.get(v.get("object"), "vt")
            alt = SAME_VERB.get(head)
            if alt and (alt, True, 0) in d.entries and (head, True, 0) not in d.entries:
                e = d.entries.pop((alt, True, 0))
                e["word"] = head
                d.entries[(head, True, 0)] = e
                for o in d.entries.values():
                    o["see"] = [(head, True, 0) if s == (alt, True, 0) else s for s in o["see"]]
            _, e = d.entry(head, pos, 0)
            add_form(e, form, variant, None, "conjugador")
            if not e["senses"] or not any(v["es"] in s["es"] for s in e["senses"]):
                add_senses(e, [{"es": v["meaning"], "en": en[form]}])


def fold(w):
    """The same word with or without its saltillo, double l, y-glide or fusion mark."""
    w = ortho.plain(w).replace("j", "").replace("ll", "l").replace("iy", "i").replace("uy", "u")
    return re.sub(r"([aeio])\1", r"\1", w).replace("mp", "np").replace("mm", "m")


def content(text):
    """The words of a gloss that carry its meaning, cut short so that endings do not matter."""
    empty = "algo otro alguna cosa para with someone something make thing person that from into como ser estar the and por que una los las del poner hacer out"
    return {w[:5] for w in re.findall(r"\w{3,}", text.lower())} - {w[:5] for w in empty.split()}


# Same letters, unrelated word: Molina's gets its own entry.
APART = {("ajko", "perhaps"), ("ayotl", "turtle"), ("ayotl", "turtle, juice of crushed plants"), ("ika", "at some time, once"), ("ma", "fish, catch fish"),
         ("tlachichi", "mend clothes or shoes"), ("tlakokolia", "hate someone"), ("pialli", "deposit, thing kept"),
         ("tlakamiktia", "sacrifice people to the gods"), ("tlakoloa", "go somewhere by a roundabout way"), ("tlasojtli", "precious or expensive thing"),
         ("tlatlakouia", "buy something for someone"), ("tlatlakouia", "do half of something"), ("xopilli", "toe")}
# Same word although the glosses share nothing (Molina's headword → ours).
SAME = dict(p.split("=") for p in """nejuatl=neuatl nepantla=nepantlaj xolopitli=xolopijtli xomatli=xomajtli chitatli=chitajtli
ikxipepechtli=ikxipejpechtli tlatlajtlautia=tlatlatlautia tlatlajtlautilia=tlatlatlautilia tlapepena=tlapejpena tlapepentli=tlapejpentli
tlamachtli=tlajmachtli tlatleuatsa=tlatliuatsa tlatotoma=tlatojtoma tlatotomilia=tlatojtomilia motataka=motajtaka tlatlatlalia=tlatlajtlalia
auiaya=auiyaya tlaalpichia=tlalpichia""".split())


def load_molina(d):
    """Molina (1571): his words join ours where form and meaning agree; the most common form stays the headword."""
    index = collections.defaultdict(list)
    for k, e in d.entries.items():
        for w in {fold(e["word"]), *(fold(f["f"]) for f in e["forms"])}:
            index[w].append(k)

    def home(head, pos, es, en):
        verb = pos in VERBS
        if (head, en) in APART:
            return None
        best, score = None, 0
        for k in index.get(fold(head), []):
            e = d.entries[k]
            if k[1] != verb or pos in ("vt", "vr") and pos not in e["pos"]:
                continue
            same = ortho.plain(e["word"]) == ortho.plain(head)
            # tla- + a stem in a- (ayekijtoa, «speak ill») is not the stem without it (yekijtoa, «praise»).
            if head.startswith("tlaa") and e["word"][3:4] != "a" and head not in SAME:
                continue
            shared = len(content(es + " " + en) & content(" ".join(s["es"] + " " + s.get("en", "") for s in e["senses"])))
            points = shared * 10 + (25 if same else 0) + (5 if SAME.get(head) == e["word"] else 0) - (k[2] != 0)
            if points > score and (shared or points >= 4):
                best, score = k, points
        return best

    old = set(d.entries)
    homes = {}
    for spelling, head, pos, es, en in table("molina.tsv"):
        if pos.startswith("="):
            ks = [k for k in old if k[0] == pos[1:]]
            for k in sorted(ks, key=lambda k: str(k[2]))[:1]:
                add_form(d.entries[k], head, "clasico", spelling, "molina")
            continue
        k = home(head, pos, es, en)
        if not k:
            verb = pos in VERBS
            taken = any((head, verb, n) in old for n in (0, 1, 2, "larga"))
            k, _ = d.entry(head, pos, "molina" if taken else 0)
        e = d.entries[k]
        if pos not in e["pos"] and not (k in old):
            e["pos"].append(pos)
        add_form(e, head, "clasico", spelling, "molina")
        known = " ".join(s["es"] for s in e["senses"]), " ".join(s.get("en", "") for s in e["senses"])
        if not (content(es) <= content(known[0]) or content(en) <= content(known[1])) or not e["senses"]:
            e["senses"].append({"es": es, "en": en})
        homes[(spelling, head, en)] = k
    if "-v" in sys.argv:
        for (spelling, head, en), k in homes.items():
            if k in old and k[0] != head:
                print("molina", spelling, head, "→", k[0], "|", en, "|", "/".join(s["es"] for s in d.entries[k]["senses"])[:60])


# The same word with and without its doubled vowel in the sources; the value is how it is written now.
FUSED = dict(p.split("=") for p in """tlabonaroa=tlâbonaroa tlanako=tlânako tlanato=tlânato tlajkauia=tlâjkauia tlajania=tlâjania tlajxilia=tlâjxilia
tlauichia=tlâuichia tlateokuitlauilli=tlateokuitlâuilli tlapolaktia=tlâpolaktia tlapolaktilia=tlâpolaktilia tlapolaktilli=tlâpolaktilli
tlatekia=tlâtekia tlatekilli=tlâtekilli tlatepeuilia=tlâtepeuilia mokuatekia=mokuâtekia molochoa=môlochoa moya=môya
nekalilistli=nêkalilistli istayotl=istâyotl""".split())
# Written the same once the vowel is single, but another word.
OTHER = {"aki", "amoxtli"}


def written(head):
    return FUSED.get(head) or ortho.one_vowel(head)


def single_vowels(d):
    """No repeated vowels: renames the entries and joins those that become the same word.
    What each source writes stays in «as», so it can still be searched."""
    new = {}
    for k in list(d.entries):
        head = written(k[0])
        if head == k[0]:
            continue
        e = d.entries.pop(k)
        e["word"] = head
        to = (head, *k[1:])
        if k[2] == 0 and to in d.entries and k[0] not in FUSED:
            if head in OTHER:
                to = (head, k[1], "vocal")
        while to in d.entries and k[2] != 0:
            to = (head, k[1], f"{to[2]}b")
        new[k] = to
        if to not in d.entries:
            d.entries[to] = e
            continue
        o = d.entries[to]
        o["pos"] += [p for p in e["pos"] if p not in o["pos"]]
        for f in e["forms"]:
            for source in f.get("as", [None]):
                add_form(o, f["f"], f["v"], source, f["ref"], f.get("poss", False))
        for x in e["senses"]:
            if not content(x["es"]) <= content(" ".join(y["es"] for y in o["senses"])):
                o["senses"].append(x)
        o["examples"] += e["examples"]
        o["see"] += e["see"]
        if "-v" in sys.argv:
            print("joined", k[0], "→", head, "|", "/".join(y["en"] for y in o["senses"])[:90])
    for k, e in d.entries.items():
        e["see"] = [s for s in dict.fromkeys(new.get(s, s) for s in e["see"]) if s != k]
        for f in e["forms"]:
            if ortho.one_vowel(f["f"]) != f["f"]:
                f.setdefault("as", [f["f"]])
                f["f"] = ortho.one_vowel(f["f"])
        forms, e["forms"] = e["forms"], []
        for f in forms:
            for source in f.get("as", [None]):
                add_form(e, f["f"], f["v"], source, f["ref"], f.get("poss", False))


def load_variant(d, ref, variant, articles=None):
    """A dictionary whose words were matched by hand with those of the others (<ref>_palabras.tsv).
    A word joins its partner (tajtoa, łajtua, tlâjtoa); one that only this dictionary has gets its own
    entry. The articles, if given, go whole and unaltered as quotations («quotes»): those of the
    dictionary of Mecayapan may not be adapted. Returns the entry of each article."""
    by_word, by_meaning = collections.defaultdict(list), collections.defaultdict(list)
    for k, e in d.entries.items():
        by_word[k[0]].append(k)
        for s in e["senses"]:
            by_meaning[(s["es"], k[1])].append(k)
    old, homes, new = set(d.entries), {}, []
    for lines, spelled, forms, pos, head, es, en in table(f"{ref}_palabras.tsv"):
        lines = lines.split(",")
        line = lines[0]
        forms = forms.split(", ")
        if pos == "=":
            k = homes[line]
        elif head:
            text = content(es + " " + en)

            def points(k):
                e = d.entries[k]
                return (len(text & content(" ".join(s["es"] + " " + s.get("en", "") for s in e["senses"]))), k[1] == (pos in VERBS), pos in e["pos"], k[2] == 0)
            k = max(by_word[head], key=points)
        else:
            head, text = forms[0], content(es + " " + en)
            # quepcohua and taepcohua are one verb, said with its object or without it.
            twin = next((k for k in new if k[:2] == (head, pos in VERBS) and text & content(" ".join(s["es"] + " " + s["en"] for s in d.entries[k]["senses"]))), None)
            k = twin or (head, pos in VERBS, 0 if not by_word[head] else f"z-{ref}{line}")
            while not twin and k in d.entries:
                k = (*k[:2], f"z-{ref}{line}{k[2]}")
            if twin:
                d.entries[k]["pos"] += [p for p in [pos] if p not in d.entries[k]["pos"]]
            else:
                d.entries[k] = {"word": head, "pos": [pos], "senses": [], "forms": [], "examples": [], "see": []}
                new.append(k)
        for n in lines:
            homes.setdefault(n, k)
        e = d.entries[k]
        for f, s in zip(forms, spelled.split(", ")):
            add_form(e, f, variant, s, ref)
            next(x for x in e["forms"] if (x["f"], x["v"]) == (f, variant))["ref"] = ref     # the conjugator has some already
        for a, b in zip(es.split(" ; "), en.split(" ; ")):
            if a and (k not in old or not (content(a) <= content(" ".join(s["es"] for s in e["senses"]))
                                           or content(b) <= content(" ".join(s.get("en", "") for s in e["senses"])))):
                e["senses"].append({"es": a, "en": b})
        if articles:
            article = {"text": articles[int(line) - 1], "ref": ref}
            if article not in e.setdefault("quotes", []):
                e["quotes"].append(article)
    # Other words for the same thing point to each other.
    for k in new:
        for o in by_meaning.get((re.sub(r" \([^()]*\)$", "", d.entries[k]["senses"][0]["es"]), k[1]), [])[:3]:
            d.entries[k]["see"].append(o)
            d.entries[o]["see"].append(k)
    return homes


# Words of the Mati Mati classes that the vocabulary does not have.
CLASS_WORDS = "palabras_clase.tsv"


def main(path):
    d = Dictionary()
    load_vocabulary(d, json.load(open(path, encoding="utf-8")))
    load_conjugator(d)
    for head, pos, es, en in table(CLASS_WORDS):
        k, e = d.entry(head, pos, 0)
        add_form(e, head, "centro", None, "clase")
        # The meaning taught in class goes first.
        old, e["senses"] = e["senses"], []
        add_senses(e, [{"es": es, "en": en}] + old)

    load_molina(d)
    single_vowels(d)
    load_phrases(d)
    load_variant(d, "nhx", "mecayapan", (HERE / "nhx_articulos.txt").read_text(encoding="utf-8").splitlines())
    homes = load_variant(d, "ncl", "michoacan")
    for articles, nah, es, en in table("ncl_frases.tsv"):
        for k in dict.fromkeys(homes[a] for a in articles.split(",")):
            d.entries[k]["examples"].append({"nah": nah, "es": es, "en": en, "ref": "ncl"})
    load_variant(d, "nhm", "hueyapan")
    same = collections.Counter(k[0] for k in d.entries)
    ids, used = {}, collections.Counter()
    for k in sorted(d.entries, key=lambda k: (ortho.plain(k[0]), str(k[2]), not k[1])):
        slug = re.sub(r"[^a-z0-9ñ]+", "-", ortho.plain(k[0]).lower()).strip("-").replace("ñ", "n")
        used[slug] += 1
        ids[k] = slug if used[slug] == 1 else f"{slug}-{used[slug]}"
    by_head = collections.defaultdict(list)
    for k in d.entries:
        by_head[k[0]].append(k)
    lost = []
    phrases = [*table("frases.tsv"), *((nah, es, en, heads, "molina") for _, nah, es, en, heads in table("molina_frases.tsv")),
               *((nah, es, en, heads, "nhm") for heads, nah, es, en in table("nhm_frases.tsv"))]
    for nah, es, en, heads, src in phrases:
        for h in heads.split(","):
            ks = by_head.get(written(h))
            if not ks:
                lost.append(h)
                continue
            d.entries[sorted(ks, key=lambda k: str(k[2]))[0]]["examples"].append({"nah": ortho.one_vowel(nah), "es": es, "en": en, "ref": src})

    out, count = collections.defaultdict(list), collections.Counter()
    for k in sorted(ids, key=lambda k: (len(ids[k]), ids[k])):
        e = d.entries[k]
        e = {"id": ids[k], **e}
        if same[k[0]] > 1:       # homographs are told apart by a number
            count[k[0]] += 1
            e["n"] = count[k[0]]
        # Whole sentences first.
        e["examples"].sort(key=lambda x: x["ref"] == "ngu-nuz")
        e["see"] = [ids[s] for s in e["see"]][:8]
        e["forms"].sort(key=lambda f: ORDER.index(f["v"]))
        ack = ortho.ack(e["word"])
        if "exp" not in e["pos"] and re.fullmatch(r"[a-zñâêîô ]+", e["word"]) and not re.search(r"[bdfgrñ]", e["word"]):
            e["ack"] = ack
            e["inali"] = ortho.inali(e["word"])
        use = d.use.get(k[0])
        if use and use[0]:
            e["use"] = {"es": use[0], "en": use[1]}
        e = {x: y for x, y in e.items() if y}
        letter = re.match(r"ch|ts|tl|.", ortho.plain(e["word"]).replace("ñ", "n").replace("ł", "tl")).group(0)
        out[letter].append(e)
    folder = ROOT / "data" / "nahuatl" / "entries"
    folder.mkdir(parents=True, exist_ok=True)
    for f in folder.glob("*.jsonl"):
        f.unlink()
    total = 0
    for letter, es in out.items():
        es.sort(key=lambda e: (ortho.plain(e["word"]), e["id"]))
        total += len(es)
        (folder / f"{letter}.jsonl").write_text("".join(json.dumps(e, ensure_ascii=False) + "\n" for e in es), encoding="utf-8")
    print(total, "entries;", sum(1 for es in out.values() for e in es if all("en" in s for s in e.get("senses", []))), "in English;",
          sum(1 for es in out.values() for e in es if e.get("examples")), "with phrases")
    print(len(MISSING), "Spanish pieces without English")
    if len(sys.argv) > 2:
        pathlib.Path(sys.argv[2]).write_text("".join(k + "\n" for k in sorted(MISSING)), encoding="utf-8")
    print("phrases without entry:", sorted(set(lost)))
    unused = [h for h in d.use if h not in by_head]
    print("key words not found:", unused)


if __name__ == "__main__":
    main(sys.argv[1])
