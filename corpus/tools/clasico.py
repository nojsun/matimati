"""Molina's spelling (1571) → Tlâjkuilolpamitl.

Molina writes neither the saltillo nor long vowels, and uses u for some o. The
letters follow from rules; the saltillo, from the roots listed in SALTILLO.
"""
import re

import ortho

TILDE = {"ã": "a", "ẽ": "e", "ĩ": "i", "õ": "o", "ũ": "u"}


def letters(s):
    """His letters in ours: «Quauhtla» → «kuautla», «çoquitl» → «sokitl»."""
    s = s.lower().replace("ſ", "s").replace("&", "ct")
    s = re.sub("([ãẽĩõũ])(?=[mpb])", lambda m: TILDE[m[1]] + "m", s)
    s = re.sub("([ãẽĩõũ])", lambda m: TILDE[m[1]] + "n", s)
    s = re.sub(r"v", "u", s)
    s = re.sub(r"j", "i", s)
    s = re.sub(r"\byn\b", "in", s)
    s = re.sub(r"teu(?=[^aeiouch]|ch|c[aou])", "teo", s)     # teutl, teucalli
    s = re.sub(r"y(?=[^aeiouy ]|$)", "i", s)               # yztac, ytech
    s = re.sub(r"(?<=[^aeiou ])y(?=[aeo])", "y", s)
    s = re.sub(r"iuh(?=[^aeiou]|$)", "iw", s)
    s = re.sub(r"uh(?=[^aeiou]|$)", "w", s)                # quauhtli, cihuauh
    s = re.sub(r"(?<=[aei])hu(?=[aei])", "w", s)
    s = re.sub(r"\bhu(?=[aei])", "w", s)
    s = re.sub(r"(?<=l)hu(?=[aei])", "w", s)
    s = re.sub(r"qu(?=[ei])", "k", s)
    s = re.sub(r"qu(?=[ao])|cu(?=[aei])", "kw", s)
    s = re.sub(r"cw|cuh(?=[^aeiou]|$)", "wk", s)           # neuctli, teuctli
    s = re.sub(r"c(?=[ei])", "s", s).replace("ç", "s").replace("tz", "ts")
    s = re.sub(r"z", "s", s)
    s = re.sub(r"ch", "ĉ", s)
    s = s.replace("c", "k").replace("h", "j").replace("ĉ", "ch")
    # u: a consonant next to a vowel, otherwise his o.
    s = re.sub(r"(?<![aeiokw])u(?=[aei])", "w", s)
    s = re.sub(r"(?<=[aeio])u(?=[aeio])", "w", s)
    s = re.sub(r"(?<=[aei])u(?=[^aeiou]|$)", "w", s)
    s = re.sub(r"u", "o", s)
    s = re.sub(r"\by(?=wk)", "i", s)
    s = s.replace("w", "u")
    s = re.sub(r"n(?=[pm])", "m", s)                       # tlanpa → tlampa
    s = re.sub(r"\byo(?=ki|k\b)", "iu", s)                 # yuhqui
    s = re.sub(r"\byi(?=[aeo])", "y", s)
    s = re.sub(r"\byy(?=[aeo])", "iy", s)                  # yyollo → iyollo
    s = s.replace("kk", "jk")                             # our rule: k + k = jk
    return re.sub(r"\bee", "eje", s)                      # eecatl → ejekatl


# Roots with a saltillo that Molina leaves out (Karttunen 1983; Carochi 1645).
SALTILLO = [(re.compile(a), b) for a, b in (l.split() for l in r"""
\bmatlak(?=t|pa|poal|kan\b|kim|iluit|xiki|se|olo|ipil|xokpal) majtlak
tlato(?=a|l(?!on)|ua) tlâjto
\bito(?=a|l|ua) ijto
(?<!a)(?<=.)ito(?=a$|li|lo) ijto
tlatoka(?=yo|t|pilli|chan|i|kal|ti|ne|sen) tlâjtojka
tlakuilo tlâjkuilo
ikuilo ijkuilo
tlatlako(?=a|l|ua) tlâjtlako
\bitlako(?=a|l|ua|ani) ijtlako
tlatlauti tlajtlauti
tlasot(?=l) tlasojt
tlaso(?=k|m|n) tlasoj
\bako(?=\b|pa|k?ui|lli|kui|mana|tlachi|tlatsa|tlasa) ajko
(\b|k)otli\b \1ojtli
\bo(?=pitsak|patlauak|tlatoka|maxak|tlika|mitik) oj
nenemi nejnemi
tsatsi tsajtsi
(?<!k)ueka uejka
\btatli tajtli
\b(tla|te)?patia \1pajtia
\bpatli pajtli
\bpa(?=chichiua|kalli|namaka|tlali|iti|teka|maka|ichiua) paj
patli\b pajtli
\bmoyaua moyaua
\basi(?=\b|ti) ajsi
\baxi(?=l?ti) ajxi
\biuitl\b ijuitl
\biui(?=y|t(?!l)|tla) ijui
\btotopots totopots
\bseuki seuki
\btetsaui(?=tl|s) tetsaui
\bneua\b nejua
\byeua\b yejua
\bteua\b tejua
\bneuatl nejuatl
\byeuatl yejuatl
\bteuatl tejuatl
\bamo\b amo
xiuitl xiuitl
""".strip().splitlines())]


def saltillo(s):
    for pattern, by in SALTILLO:
        s = pattern.sub(by, s)
    return s


def word(s):
    return saltillo(letters(s))


# The i- of these stems is weak: tla + ijkuiloa → tlâjkuiloa.
WEAK = re.compile(r"i(?=tta|tti|jto|jkuilo|lpi|lkau|lpo|tski|jkuani|lui|tki|jtlako|jtlan|jkali|jchiki|jkiti|xka(\b|l|kin)|ltia\b|pana\b|pitsa|kuania|kxi(?!.))")


def tla(stem):
    m = WEAK.match(stem)
    return "tlâ" + stem[1:] if m else "tla" + stem


def mo(stem):
    m = WEAK.match(stem)
    return "mô" + stem[1:] if m else "mo" + stem


if __name__ == "__main__":
    checks = """Quauitl kuauitl Quauhtli kuautli Ciuatl siuatl Tlatoani tlâjtoani Tlatolli tlâjtolli Icuiloa ijkuiloa Yztac istak
        Xuchitl xochitl Neuctli neuktli Eecatl ejekatl Çoquitl sokitl Tlaçotli tlasojtli Calli kalli Veuetl ueuetl Tecuhtli teuktli
        Iuhqui iuki Yuhqui iuki Atlauhtli atlautli Cueitl kueitl Ichcatl ichkatl Yollotl yollotl Yulli yolli Tlacuilo tlâjkuilo
        Couatl kouatl Michin michin Miquiztli mikistli Cuicatl kuikatl Cuicuitlauia kuikuitlauia Tzatzi tsajtsi Yaotl yaotl
        Ueuetque ueuetke Tlaueliloc tlauelilok Auacatl auakatl Ilhuicatl iluikatl Tequitl tekitl Nauatl nauatl Chiua chiua
        Ihiyotl ijiyotl Miec miek Yepoalli yepoalli Tlaltetecuini tlaltetekuini Cuzcatl koskatl Cuztic kostik Teutl teotl
        Otli ojtli Tlazcalli tlaskalli Chalchiuitl chalchiuitl Ichpuchtli ichpochtli Ueca uejka Acolli ajkolli""".split()
    for a, b in zip(checks[::2], checks[1::2]):
        if word(a) != b:
            print(a, word(a), "≠", b)
