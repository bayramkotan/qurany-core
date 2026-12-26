# Data sources

The MIT licence covers the code. The texts in `data/` keep their owners' terms, and anyone who redistributes qurany must keep this file.

**Arabic text.** Tanzil Quran Text (Uthmani, and Simple Clean for searching), <https://tanzil.net>. Copyright (C) 2007-2021 Tanzil Project, Creative Commons Attribution 3.0. The text may be copied and distributed verbatim; changing it is not allowed. Applications must name the Tanzil Project as the source and link to tanzil.net. `qn text checksum` compares the text inside with the SHA-256 of the original lines. The basmala before a surah is returned in a field of its own; no letter is changed.

**Surah names, juz, hizb quarters, pages, sajdas.** Tanzil metadata, same terms. Turkish surah names: qurany.

**Rukus, manzils, order of revelation.** [quran-meta](https://github.com/quran-center/quran-meta), MIT, copyright (c) 2020 Quran-Center. Its juz, quarters, pages and sajdas are compared with Tanzil's when the data is built; they agree.

**Tajweed marks.** [cpfair/quran-tajweed](https://github.com/cpfair/quran-tajweed), CC BY 4.0. Changed here: the positions were computed again, with that project's classifier, for the current Tanzil text. The sequence of rules equals the published one in all 6236 ayahs.

**Translations.** From [QuranEnc.com](https://quranenc.com), which permits republishing on these conditions: the text is not changed, the publisher and QuranEnc.com are named, the version number is stated, the text is kept up to date, and no improper advertising is shown with it. Publisher and version of each one: `qn info sources`. Two are in the public domain: Pickthall (1930) and Kanzul Iman by Ahmed Raza Khan (1911).

**Translations fetched on request.** `data/catalog.json` lists 101 more QuranEnc.com translations with publisher, version and SHA-256. `qn meal get` downloads them from risan/quran-json at a fixed commit and refuses a file that differs. The same conditions apply to them.

**Names, meanings of the Turkish surah names, notes on the schools at the ayahs of prostration.** Compiled for qurany; the places are found in the Tanzil text.

**Recitations.** Only links to <https://everyayah.com>; no sound file is included.

The snapshots were fetched through [risan/quran-json](https://github.com/risan/quran-json). `tools/build_data.py` rebuilds `data/`.
