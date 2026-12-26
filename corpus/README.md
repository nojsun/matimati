# Corpus

Online dictionaries of indigenous languages, by Mati Mati. Nahuatl is the first: `/corpus/nahuatl/` (English: `/corpus/en/nahuatl/`). Every word has its own page with:

1. the word in Tlâjkuilolpamitl
2. its translation in Spanish and English
3. other spellings (ACK, INALI and the ones in the sources)
4. the dialects that use it: macro-dialect and sub-dialect, after the classification in Mati Mati's *Sun Central Nahuatl*
5. how it is used
6. phrases
7. for verbs, links to the conjugator

The search takes Nahuatl in any usual spelling (calli, kajli, kalli), Spanish and English. «Show words in» turns the list around, so it can start from Spanish or English words.

## Rules for the entries

- **One word, one entry**, whatever its spelling or dialect: kalli, kajli and kali are the same entry. Words that are unrelated get their own entries, linked to each other under «Other words with this meaning».
- The headword is the **most common form** (kuauitl, not kojtli).
- **Transitive verbs** are cited with tla- (kikua → tlakua). Intransitive verbs keep their form, reflexive ones take mo-.
- A circumflex marks a vowel that absorbed another one: tla + ijkuiloa → tlâjkuiloa.
- **No vowel is written twice**, in words or phrases. Inside one piece of a word it is a single vowel (Molina's aacini → asini); where two pieces meet with the same vowel it takes the circumflex (a + altia → âltia, te + ejekatl → têjekatl, ki + ijtoa → kîjtoa). `one_vowel` in `tools/ortho.py` does this, and `unir.py` then joins the entries that become the same word. The source's own spelling stays under «other spellings» and in the search.

## Folders

| Path | What it is |
|---|---|
| `data/nahuatl/entries/*.jsonl` | The words, one JSON per line. **Generated** by `tools/`: change the tables there, not these files |
| `data/nahuatl/language.json`, `sources.json` | Dialects, categories, letters; the sources and how to cite them |
| `data/nahuatl/about.json` | The page `/nahuatl/acerca/`: what Nahuatl is, our spelling, the macro-dialects and their sub-dialects. Written by hand |
| `crates/core` | Entry format, spelling key and search, with the tests that check the data |
| `crates/wasm` | The search for the browser |
| `crates/site` | Builds the pages |
| `static/` | css and js |
| `tools/` | Importers (Python) and the hand-made tables |

## Build

```sh
cargo test --workspace --exclude corpus-wasm
cargo run -p corpus-site --release -- --serve      # http://127.0.0.1:3000/nahuatl/
```

Needs the `wasm32-unknown-unknown` target and wasm-bindgen-cli 0.2.100, like the conjugator.

## Add or correct words

The tables in `tools/` are plain text:

- `palabras_clave.tsv`: headword, forms that belong to it, and how it is used
- `palabras_clase.tsv`: words of the Mati Mati classes
- `frases.tsv`: phrases, with their headwords and source. Entries of several words in the source («kikua metstli») also become phrases of their words, never entries
- `glosas_en.tsv`: English for each Spanish meaning (third column: the Spanish, corrected)
- `molina.tsv`: Molina 1571: his spelling, headword, type, Spanish (today's spelling), English (all the meanings the Spanish has). A type `=word` only records that he has that word. Molina doesn't write the saltillo: `clasico.py` turns his spelling into Tlâjkuilolpamitl and puts it back in the roots it knows
- `molina_frases.tsv`: Molina's expressions of several words, as phrases: his spelling, Nahuatl, Spanish, English, headwords they go under
- `glosas_en_frases.tsv`: the same for whole phrases, where piece by piece would come out wrong (word order, «mango, cabo»)

- `nhx_articulos.txt`: the articles of the Mecayapan dictionary, word for word, one per line (`*bold*`, `_italics_`, subentries after ` ¶ `). **Never edit them**: their terms only allow copies without any change. `importar_nhx.py` makes this file from the PDF
- `nhx_palabras.tsv`: the words found in those articles: line of the article, printed spelling, our spelling, type, headword it joins (when it isn't the Mecayapan form, as in tâjtoua → tlâjtoa), Spanish, English. A type `=` is a variant
- `ncl_palabras.tsv`: the words of the Michoacán dictionary, in the same columns; the first one has the numbers of their articles in what `importar_ncl.py` writes. Its tl is written ł
- `nhm_palabras.tsv`: the words of the Hueyapan dictionary, in the same columns; the first one only numbers them. Its final -e is our -i (ojtle → ojtli) and its g is k. Its inflected forms are left out
- `nhm_frases.tsv`: the sentences of the lessons in the same book: headwords each one goes under, sentence in our spelling, Spanish, English

Then, in `tools/`:

```sh
pip install pdfplumber
python3 importar_ngu_nuz.py vocabulario.pdf > ngu_nuz.json
python3 unir.py ngu_nuz.json missing.txt     # missing.txt lists meanings without English
```

`importar_ncj.py` reads the North Puebla dictionary (Brockway, ILV, 2018). Its terms don't allow republishing without permission, so none of its data is here; use it only once ILV agrees.

A new dictionary needs its own importer that writes the same JSON, and an entry in `sources.json`.

## Sources and licence

The words come from five dictionaries.

Alonso de Molina, *Vocabulario en lengua mexicana y castellana* (Mexico, 1571), is in the public domain. It covers the Nahuatl to Spanish half: words in `molina.tsv`, expressions of several words in `molina_frases.tsv`. From the Spanish to Nahuatl half it has the words that are only there and that the scan reads clearly (about 1,300); words that could be read only once with doubts are still missing.

Carl Wolgemuth, Marilyn Minter de Wolgemuth, Plácido Hernández Pérez, Esteban Pérez Ramírez and Christopher Hurst Upton, *Diccionario náhuatl de los municipios de Mecayapan y Tatahuicapan de Juárez, Veracruz* (2nd electronic ed., © Instituto Lingüístico de Verano, 2002), may be reproduced not for profit and without any alteration. Its articles are quoted word for word (`quotes` in the entries), with their credit, and **stay under those terms, not under the licence below**. The spelling and the English beside them are ours.

Pascual Aburto and David Mason P., *Vocabulario comparativo del náhuatl de Guerrero y del náhuatl de Tlamacazapa* (draft, SIL International, 2005), is under [CC BY-NC-SA 4.0](https://creativecommons.org/licenses/by-nc-sa/4.0/). We changed the spelling, joined repeated words and added English.

Guillermo Sischo H. (compiler) and Elena Erickson de Hollenbach (editor), *Vocabulario del Náhuatl de Michoacán* (draft, SIL International, 2015), is under the same CC BY-NC-SA 4.0. We changed the spelling, joined its words with those of the other dictionaries, corrected slips in the Spanish and added English.

Marcelino Montero Baeza, *Ejercicios para el aprendizaje de la lengua náhuatl de Hueyapan y diccionario español-náhuatl* (electronic ed., 2016), gives no licence for reuse: **the rights are the author's, and his words and sentences are not under the licence below**. They are here with credit; if he objects, delete `nhm_palabras.tsv` and `nhm_frases.tsv` and their lines in `unir.py`, and run it again. The spelling and the English are ours.

**The rest of the data in `data/nahuatl/` is shared under the same licence: credit the authors, no commercial use, so these pages must not carry ads.**
