# Mati Mati · coniugatio

A website where people can learn about indigenous languages and conjugate their verbs, built with the Mati Mati brand.

Live site: https://nojsun.github.io/matimati/conjugator/ (in English: https://nojsun.github.io/matimati/conjugator/en/)

## How it works

Everything is static, so it runs on GitHub Pages:

- **`crates/core`**: the conjugation engine in Rust (clitics, root changes, plural).
- **`crates/wasm`**: compiles the engine to WebAssembly so it runs in the browser.
- **`crates/site`**: builds the site into `dist/`, and can also serve it locally.
- **`data/languages/*.json`**: one file per language (text, orthography, grammar, conjugation tables).
- **`static/`**: HTML templates, CSS (Mati Mati design tokens) and JavaScript.

## Run it locally

You need Rust, plus these two tools (one-time setup):

```bash
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.100 --locked
```

Then build and serve the site at http://127.0.0.1:3000/:

```bash
cargo run -p coniugatio-site -- --serve
```

Run the tests:

```bash
cargo test --workspace --exclude coniugatio-wasm
```

## Publishing

It is published with the Mati Mati site: every push to `main` builds it into `/matimati/conjugator/` with `scripts/build-projects.sh`, run by the root `.github/workflows/pages.yml`. The old `/matimati/coniugatio/` addresses redirect there.

## English pages

Every page also exists in English under `/en/` (`/conjugator/en/otomi/`…), with a button at the top right to switch between the two.

- **Text:** `data/languages/en/<slug>.json` holds only the translated text and is merged over the Spanish file at build time. Objects merge key by key, lists of tenses, persons and verbs merge by `id` or `entry`, and other lists merge by position, so keep the same order.
- **Equivalents:** on English pages each tense's `es` spec and each verb's `es` meaning are given in English, and `crates/core/src/english.rs` conjugates them ("I was singing"). Constructions use English auxiliaries: `{ "tense": "present", "aux": "need", "link": "to" }`.
- **Checks:** the build warns when a listed verb has a form without its English equivalent.

## Adding a language

1. Add `data/languages/<slug>.json` with `"status": "soon"`; a card appears on the home page.
2. When its conjugation data is ready, add a `conjugation` block and set `"status": "available"`.

## Sources

- Otomí (hñähñu): Hernández Cruz, Victoria Torquemada y Sinclair Crawford, *Diccionario del hñähñu (otomí) del Valle del Mezquital*, Instituto Lingüístico de Verano, 2010.
- Náhuatl (maseuallâjtolli): Thelma D. Sullivan, *Compendio de la gramática náhuatl* (UNAM); David Charles Wright Carr, *Lectura del náhuatl* (INALI, 2016); spelling: Tlâjkuilolpamitl (SEP).
- P'urhépecha: Ma. Guadalupe Hernández Dimas, Roberto Fabián Luis y Sereno Coló, *Curso de lengua p'urhépecha* (apuntes de la clase de Fernando Nava, IIA-UNAM, 1998–1999); Alberto Medina Pérez, *Guía lingüística p'urhépecha* (UMSNH, 2006); Paul P. de Wolf, *Curso básico del tarasco hablado* (El Colegio de Michoacán).
- Maya yucateco (maayat'aan): Fidencio Briceño Chel, *Los verbos del maya yucateco actual* (INALI, 2021); INALI, *Normas de escritura para la lengua maya* (2014); also the *Diccionario maya de uso cotidiano* (Quintana Roo) and Bolles, *A Grammar of the Yucatecan Mayan Language*.
- Mopan: Charles Andrew Hofling, *Mopan Maya–Spanish–English Dictionary* (University of Utah Press, 2011); Academia de Lenguas Mayas de Guatemala, *Muuch' t'an mopan* (2003); *Diccionario bilingüe maya mopán y español*.
- Zoque (tsunitsame), Copainalá: Ralph y Mary Engel, *Diccionario zoque de Copainalá* (ILV, 1981), con su gramática; INALI, *Norma de escritura de la lengua otetzame (zoque)*, escrita con ts en lugar de tz; also Engel, *Diccionario zoque de Francisco León* (ILV, 1987).
- Wixárika (huichol): Stefanie Ramos Bierge, *Clause Types and Transitivity in Wixárika (Huichol)* (Universidad de Colorado, 2016); José Luis Iturrioz Leza, Paula Gómez López y Xitakame Ramírez de la Cruz, «La morfología verbal», en *Lenguas y literaturas indígenas de Jalisco*; also Grimes et al., *El huichol: apuntes sobre el léxico* (1981).
- Lacandón (jach t'aan, del sur): Charles Andrew Hofling con Florinda Chanaj Kin, *Lacandon Maya–Spanish–English Dictionary* (University of Utah Press, 2014), §4 for the verb; written with ts for tz.
- Timucua: Francisco Pareja, *Arte de la lengua timuquana* (1614), ed. Lucien Adam and Julien Vinson (Maisonneuve, 1886). Written in a new Mati Mati spelling: k /k/, q /kʷ/, w and y for the glides, h for Pareja's h/g/x/j, t for t/d, a macron for long vowels and an acute for unexpected (final) stress.
- Guarani: Bruno Estigarribia, *A Grammar of Paraguayan Guarani* (UCL Press, 2020); Antonio Guasch, *El idioma guaraní* and *Diccionario castellano-guaraní, guaraní-castellano* (CEPAG). Official Paraguayan spelling.
- Wayuu (wayuunaiki): José Álvarez, *Compendio de la gramática de la lengua wayuu* (2017) and *Manual de la lengua wayuu*.
- Quichua santiagueño: Domingo A. Bravo, *¿Quiere Ud. aprender quichua?* (La Banda: CEBIL, 5th ed., 1990), for the grammar and the spelling (Bravo's signografía: ck, j, ll, sh, 'r, hu, qu); Equipo Quichua en Buenos Aires (Del Federico, Navarro, Suárez, Torem), *Yanasuspura, entre amigos: vocabulario y acercamiento al quichua santiagueño* (Editorial FFyL-UBA, 2018, CC BY-NC-SA), for the vocabulary; the online dictionary of the Alero Quichua Santiagueño (https://www.aleroquichua.org.ar/sitio/diccionario.php), which uses a unified k/q spelling. Not yet consulted, but the fullest grammar: Lelia Inés Albarracín de Alderetes, *La Quichua*, vols. 1–3 (Dunken), listed at https://www.aacademica.org/lelia.i.albarracin.

- Kichwa (Ecuador): Mons. Alejandro Múgica, *Aprendamos kichwa: gramática kichwa actualizada* (Napo), for the verb; *Aprenda usted mismo el quichua*, for the highland forms; Ministerio de Educación del Ecuador, *Kichwa Yachakukkunapak Shimiyuk Kamu* (2009), for the unified spelling (shukyachishka killkay). Historical reference: Juan M. Grimm, *La lengua quichua (dialecto de la República del Ecuador)* (Herder, 1896).

- Quechua cuzqueño (qheswa simi): Antonio Cusihuamán G., *Gramática quechua Cuzco-Collao* (Cusco: CBC, 2nd ed., 2001), ch. 6 for the verb; Academia Mayor de la Lengua Quechua, *Diccionario quechua–español–quechua* (Cusco, 2005), for the five-vowel spelling and the vocabulary.

- Mapudungun (mapuzugun): Arturo Hernández Sallés, Nelly Ramos Pizarro y Rosa Huenchulaf Cayuqueo, *Gramática básica de la lengua mapuche*, tomo 1 (UC Temuco / CONADI, 2006), §7 for the verb, in its Azümchefe alphabet; Elba Jara Trecanahuel, Gilberto Melipil Melipil y Juan Ñancupil Railaf, *Cuaderno pedagógico de mapudügun* (Servicio Nacional del Patrimonio Cultural, Maule, 2020), for -le / -küle and vocabulary; Ineke Smeets, *A Grammar of Mapuche* (Mouton de Gruyter, 2008), for the 1st plural -(iy)iñ.

- Haida (X̱aad Kíl, Alaskan): Jordan Lachler, *Dictionary of Alaskan Haida* (Sealaska Heritage Institute, 2010), for each verb's present, direct and indirect past (the stem rules reproduce 901 of its ~1,300 listed verbs, and all those in our lexicon) and the spelling; Erma Lawrence, *Alaskan Haida Phrasebook* (SHI, 2010), for the future, negation and commands; background: Lachler, *Haida Handbook*; Levine, *The Skidegate Dialect of Haida* (1977); Harrison, *Haida Grammar* (1895); Keen, *A Grammar of the Haida Language* (1906).

- Ch'ol (lakty'añ): Viola Warkentin and Ruby Scott, *Gramática ch'ol* (SIL, 1980), for the verb (aspects, future, perfect, imperative, persons); H. Wilbur Aulie and Evelyn W. de Aulie, *Diccionario ch'ol de Tumbalá, Chiapas* (SIL, 3rd ed., 2009), and its grammar, for participles, the imperative and vocabulary; Jessica Coon, «Ch'ol», in *The Mayan Languages* (2015 draft, after Juan Jesús Vázquez Álvarez, *A Grammar of Chol*, 2011), for split ergativity; INALI, *Norma de escritura de la lengua ch'ol*, for the spelling (every form from the SIL sources is rewritten in it: c, qu, ʌ → k, ä) and the plurals (la'a-, -lojoñ); Miguel Sánchez Álvarez (coord.), *Vocabulario de la lengua ch'ol* (UNICH, 2013), for vocabulary and examples; also Jiménez Jiménez and Guzmán Gutiérrez, *Its'ijbuñtyel ña'alty'añ Ch'ol* (INALI, 2013), and the *Cuaderno de trabajo chol* (SIL and SEP, 1974).
- Jejueo (제주어, jejumal): Changyong Yang, Sejung Yang and William O'Grady, *Jejueo: The Language of Korea's Jeju Island* (University of Hawai'i Press, 2020), for the Romanization (one Latin letter per Hangeul letter, aw = ㆍ), vowel harmony, the aspect, modality and tense suffixes (-eoms, -eos, -euk, -eun, -eon, -eul), the sentence enders and levels of speech, negation and the examples; Sejung Yang, «A Revised Analysis of the Tense-Aspect Markers in Jejueo» (*UHWPL* 49, 2018); UNESCO, *Atlas of the World's Languages in Danger* (2010).

In the Mayan languages (Itza', Yucatec, Mopan, Lacandon) the implosive b is written without an apostrophe (b, not b').
- Maya itza': Charles Andrew Hofling con Fernando Tesucún, *Itzaj Maya Grammar*, University of Utah Press, 2000; *Jiilt'an Maya Itza: Vocabulario Itza'*, Academia de Lenguas Mayas de Guatemala, 2001.

All text in an indigenous language should be checked with speakers before publishing.

Each language's `conjugation` block names its `engine` (`otomi`, `itza`, `nahuatl`, `purhepecha`, `yucatec`, `mopan`, `zoque`, `wixarika`, `lacandon`, `timucua`, `guarani`, `wayuu`, `quichua`, `kichwa`, `qheswa`, `mapudungun`, `haida`, `chol` or `jejueo`), which selects the rules in `crates/core`.
