# Corpus

Online dictionaries of indigenous languages, by Mati Mati: Nahuatl at `/corpus/nahuatl/`, Yucatec Maya at `/corpus/maya/` and Wixárika (Huichol) at `/corpus/wixarika/` (English: `/corpus/en/…`). Every word has its own page with:

1. the word (Nahuatl in Tlâjkuilolpamitl, Maya in the 1984 alphabet, Wixárika in the spelling of the conjugator)
2. its translation in Spanish and English
3. other spellings (ACK, INALI and the ones in the sources)
4. the dialects that use it: macro-dialect and sub-dialect, after the classification in Mati Mati's *Sun Central Nahuatl*. Maya and Wixárika have no dialects here: their words show the materials that record them
5. how it is used
6. phrases
7. for verbs, links to the conjugator

The search takes each language in any usual spelling (calli, kajli, kalli; ts'íib, tz'ib, dzib; kwie, cuíe), Spanish and English. «Show words in» turns the list around, so it can start from Spanish or English words.

## Rules for the entries

For every language:

- One word, one entry. Every numbered Spanish meaning has its English on the same line.

For Nahuatl:

- **One word, one entry**, whatever its spelling or dialect: kalli, kajli and kali are the same entry. Words that are unrelated get their own entries, linked to each other under «Other words with this meaning».
- The headword is the **most common form** (kuauitl, not kojtli).
- **Transitive verbs** are cited with tla- (kikua → tlakua). Intransitive verbs keep their form, reflexive ones take mo-.
- A circumflex marks a vowel that absorbed another one: tla + ijkuiloa → tlâjkuiloa.
- **No vowel is written twice**, in words or phrases. Inside one piece of a word it is a single vowel (Molina's aacini → asini); where two pieces meet with the same vowel it takes the circumflex (a + altia → âltia, te + ejekatl → têjekatl, ki + ijtoa → kîjtoa). `one_vowel` in `tools/ortho.py` does this, and `unir.py` then joins the entries that become the same word. The source's own spelling stays under «other spellings» and in the search.

For Maya:

- No dialect filter: words are filtered by type and by material (the dictionary they come from).
- Verbs with an object are cited with -ik (xokik); the antipassive (xook) is an entry of its own. Words of one family are linked under «Related words».
- x- and j- are written joined to the word.
- Example sentences come only from the 2025 dictionary; long definitions of the other two are reworded.
- A verb links to the conjugator only when its ending says which kind of verb it is (`maya_class_is_clear` in `crates/site/src/pages.rs`).

For Wixárika:

- No dialect filter: the materials hardly ever say which community uses a word. Words are filtered by type and by material.
- The spelling is the conjugator's: ɨ, k, kw, ts, w, ', long vowels doubled, and an accent only when the stress is not on the second-to-last syllable. The linguists' ï, c, qu, cu, s and v stay under «other spellings» and in the search.
- Words that seem to begin with a vowel begin with ' and are listed under that vowel.
- A final hyphen (wiwiye-) marks a root that the 1981 study gives on its own.
- Example sentences come only from the two vocabularies under CC BY-NC-SA.
- A verb links to the conjugator only when `hch_palabras.tsv` names the conjugator's verb for it, because that conjugator needs the prefixes of each verb.

## Folders

| Path | What it is |
|---|---|
| `data/<language>/entries/*.jsonl` | The words, one JSON per line. **Generated** by `tools/`: change the tables there, not these files |
| `data/<language>/language.json`, `sources.json` | Dialects, dictionaries of the filter, categories, letters and the texts of its pages (`ui`); the sources and how to cite them |
| `data/<language>/about.json` | The page `/<language>/acerca/`: what the language is, our spelling, its dialects or materials. Written by hand |
| `crates/core` | Entry format, spelling key and search, with the tests that check the data |
| `crates/wasm` | The search for the browser |
| `crates/site` | Builds the pages |
| `static/` | css and js |
| `tools/` | Importers (Python) and the hand-made tables |

## Build

```sh
cargo test --workspace --exclude corpus-wasm
cargo run -p corpus-site --release -- --serve      # http://127.0.0.1:3000/
```

Needs the `wasm32-unknown-unknown` target and wasm-bindgen-cli 0.2.100, like the conjugator.

## Add a language

Make `data/<language>/` with the same files as `data/maya/`, add it to `LANGUAGES` in `crates/site/src/main.rs` and to `Language` in `crates/core/src/spelling.rs` (its letters, its search key and its alphabetical order). With an empty `macrodialects` list its pages have no dialects.

## Add or correct words

### Maya

- `yua_palabras.tsv`: id, word, types, family (words with the same one are linked), sources with their other spellings, Spanish, English. Meanings are separated by ` / `, as many in English as in Spanish
- `yua_frases.tsv`: id of the word, Maya, Spanish, English, the work the 2025 dictionary quotes (its abbreviations are in `sources.json`)

```sh
python3 unir_maya.py
```

### Wixárika

- `hch_palabras.tsv`: id, word, types, plural (an ending or the whole word), verb of the conjugator, sources with their other spellings, Spanish, English. Meanings are separated by ` / `, as many in English as in Spanish
- `hch_frases.tsv`: id of the word, Wixárika, Spanish, English, source

```sh
python3 unir_wixarika.py
```

### Nahuatl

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

### Maya

Shigeto Yoshida and Ángel Abraham Ucan Dzul (compilers), *Diccionario de Uso del Maya Yucateco* (Universidad Intercultural Maya de Quintana Roo, 2025), is an open educational resource: it may be shared freely at no cost and its parts reused. Its sentences are here with the work each one is quoted from, except those it quotes from the INEA dictionary.

INEA, *Diccionario bilingüe maya-español-maya* (1998), forbids copying it, even in part, and Javier Abelardo Gómez Navarrete, *Diccionario introductorio español-maya, maya-español* (Universidad de Quintana Roo, 2009), states no licence. **We have no permission from either.** Only their words are here, with short meanings and credit, and none of their sentences. If one of them objects, take its code (`yua-1998` or `yua-2009`) out of the `fuentes` column of `yua_palabras.tsv`, delete the rows left without a source, and run `unir_maya.py`.

The spelling choices, the joining of repeated words and the English are ours. **The CC BY-NC-SA licence below is for the Nahuatl data, not for `data/maya/`.**

### Wixárika

Juan B. McIntosh and José Grimes, *Niuqui 'Iquisicayari. Vocabulario huichol-castellano, castellano-huichol* (Instituto Lingüístico de Verano, 1954, re-edited 1995-96), and Juan McIntosh, *Vocabulario médico* (La Piedra Gorda, Nayarit, c. 1950), are © SIL International under [CC BY-NC-SA 4.0](https://creativecommons.org/licenses/by-nc-sa/4.0/). All the sentences come from them. We changed the spelling, joined repeated words, corrected slips in the Spanish and added English.

These have no licence for reuse, and **we have no permission from their owners**. Only their words are here, with short meanings and credit, and none of their sentences:

- `hch-1981`: José E. Grimes with Pedro de la Cruz Avila, José Carrillo Vicente, Filiberto Díaz, Román Díaz, Antonio de la Rosa and Toribio Rentería, *El huichol: apuntes sobre el léxico* (Cornell University, 1981), © Joseph E. Grimes
- `hch-2007`: Francisco Benítez De la Cruz and Gabino Medina Carrillo (compilers), *Matɨari niukitɨarika. Mi primer vocabulario wixárika-español* (Universidad Pedagógica Nacional, Unidad 145 Zapopan, and Secretaría de Educación Jalisco, 2007)
- `hch-2018`: Stefanie Ramos Bierge, Félix López and Julián Carrillo Díaz, *El origen de la mujer: un relato de la cosmogonía huichol (wixárika)* (Tlalocan XXIII, UNAM, 2018)
- `hch-glosario`: *Cuitïrica Není, Wixárika, Glosario*, no author given; it adds no word that the 1954 vocabulary lacks

If one of them objects, take its code out of the `fuentes` column of `hch_palabras.tsv`, delete the rows left without a source, and run `unir_wixarika.py`. The words of the two SIL vocabularies, their sentences and our English for them are shared under the same CC BY-NC-SA licence: credit, no commercial use, no ads.

### Nahuatl

The words come from five dictionaries.

Alonso de Molina, *Vocabulario en lengua mexicana y castellana* (Mexico, 1571), is in the public domain. It covers the Nahuatl to Spanish half: words in `molina.tsv`, expressions of several words in `molina_frases.tsv`. From the Spanish to Nahuatl half it has the words that are only there and that the scan reads clearly (about 1,300); words that could be read only once with doubts are still missing.

Carl Wolgemuth, Marilyn Minter de Wolgemuth, Plácido Hernández Pérez, Esteban Pérez Ramírez and Christopher Hurst Upton, *Diccionario náhuatl de los municipios de Mecayapan y Tatahuicapan de Juárez, Veracruz* (2nd electronic ed., © Instituto Lingüístico de Verano, 2002), may be reproduced not for profit and without any alteration. Its articles are quoted word for word (`quotes` in the entries), with their credit, and **stay under those terms, not under the licence below**. The spelling and the English beside them are ours.

Pascual Aburto and David Mason P., *Vocabulario comparativo del náhuatl de Guerrero y del náhuatl de Tlamacazapa* (draft, SIL International, 2005), is under [CC BY-NC-SA 4.0](https://creativecommons.org/licenses/by-nc-sa/4.0/). We changed the spelling, joined repeated words and added English.

Guillermo Sischo H. (compiler) and Elena Erickson de Hollenbach (editor), *Vocabulario del Náhuatl de Michoacán* (draft, SIL International, 2015), is under the same CC BY-NC-SA 4.0. We changed the spelling, joined its words with those of the other dictionaries, corrected slips in the Spanish and added English.

Marcelino Montero Baeza, *Ejercicios para el aprendizaje de la lengua náhuatl de Hueyapan y diccionario español-náhuatl* (electronic ed., 2016), gives no licence for reuse: **the rights are the author's, and his words and sentences are not under the licence below**. They are here with credit; if he objects, delete `nhm_palabras.tsv` and `nhm_frases.tsv` and their lines in `unir.py`, and run it again. The spelling and the English are ours.

**The rest of the data in `data/nahuatl/` is shared under the same licence: credit the authors, no commercial use, so these pages must not carry ads.**
