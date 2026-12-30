# Data sources

The MIT licence covers the code. The texts in `data/` keep their owners' terms, and anyone who redistributes qurany must keep this file.

**Arabic text.** Tanzil Quran Text (Uthmani, and Simple Clean for searching), <https://tanzil.net>. Copyright (C) 2007-2021 Tanzil Project, Creative Commons Attribution 3.0. The text may be copied and distributed verbatim; changing it is not allowed. Applications must name the Tanzil Project as the source and link to tanzil.net. `qn text checksum` compares the text inside with the SHA-256 of the original lines. The basmala before a surah is returned in a field of its own; no letter is changed.

**Surah names, juz, hizb quarters, pages, sajdas.** Tanzil metadata, same terms. Turkish surah names: qurany.

**Rukus, manzils, order of revelation.** [quran-meta](https://github.com/quran-center/quran-meta), MIT, copyright (c) 2020 Quran-Center. Its juz, quarters, pages and sajdas are compared with Tanzil's when the data is built; they agree.

**Tajweed marks.** [cpfair/quran-tajweed](https://github.com/cpfair/quran-tajweed), CC BY 4.0. Changed here: the positions were computed again, with that project's classifier, for the current Tanzil text. The sequence of rules equals the published one in all 6236 ayahs.

**Translations.** From [QuranEnc.com](https://quranenc.com), which permits republishing on these conditions: the text is not changed, the publisher and QuranEnc.com are named, the version number is stated, the text is kept up to date, and no improper advertising is shown with it. Publisher and version of each one: `qn info sources`. Two are in the public domain: Pickthall (1930) and Kanzul Iman by Ahmed Raza Khan (1911).

**Translations fetched on request.** `data/catalog.json` lists 101 more QuranEnc.com translations with publisher, version and SHA-256, and six in the public domain: Sale (1734), Rodwell (1861), Palmer (1880), Keyzer, Sablukov (1878) and Mahmud al-Hasan. `qn meal get` downloads them from the Open Islamic Repo, record [oir-007593](https://openislamicrepo.com/oir-007593), at a fixed commit and refuses a file that differs. The conditions of QuranEnc.com apply to its translations.

**Other readings, fetched on request.** Warsh and Qalun (Nafi), ad-Duri and as-Susi (Abu Amr) and Shubah (Asim): text and numbering from [Quranpedia.net](https://quranpedia.net), dumps of 29 September to 27 December 2026, after the printed mushafs of the King Fahd Complex. The text is not changed. The Indo-Pak script: [DigitalKhatt](https://github.com/DigitalKhatt/digitalkhatt-js), MIT. None of them is part of this package; `qn reading get` downloads them from the Open Islamic Repo, record [oir-000137](https://openislamicrepo.com/oir-000137), at a fixed commit and compares the checksum.

**Roots and dictionary forms, fetched on request.** [Quranic Arabic Corpus](https://corpus.quran.com) 0.4, copyright (C) 2011 Kais Dukes, GNU General Public License, in the corrected edition [mustafa0x/quran-morphology](https://github.com/mustafa0x/quran-morphology). The file is not part of this package. `qn root get` downloads it from its publisher at a fixed commit, compares the checksum, and keeps root, dictionary form and verb form of each word on the reader's computer; that file stays under the GPL.

**Names, meanings of the Turkish surah names, notes on the schools at the ayahs of prostration.** Compiled for qurany; the places are found in the Tanzil text.

**Recitations.** Only links to <https://everyayah.com>; no sound file is included.

**Grammar, fetched on request.** The same file of the Quranic Arabic Corpus, under the same licence: `qn grammar get` keeps every part of every word with its class, tense, person, number and case. The English and Turkish names of the terms are ours.

**Commentaries, fetched when they are read.** 34 Arabic commentaries whose authors died before 1375 AH, from the [Open Islamic Repo](https://openislamicrepo.com), which took them from [spa5k/tafsir_api](https://github.com/spa5k/tafsir_api) (MIT, as stated there). `data/tafsirs.json` lists them with their records. None of their text is part of this package; each surah comes from a fixed commit and is compared with its git object id. The wording is not changed: an explanation that the source repeats under several ayahs stands once here, with its first and last ayah.

**Records in the Open Islamic Repo.** The Arabic text: [oir-000137.ar.4](https://openislamicrepo.com/oir-000137.ar.4). The other readings: [oir-000137](https://openislamicrepo.com/oir-000137). The translations: [oir-007593](https://openislamicrepo.com/oir-007593). Versions are those of 29 December 2026.

The Arabic text was fetched through [risan/quran-json](https://github.com/risan/quran-json), the translations through the [Open Islamic Repo](https://github.com/openislamicrepo/openislamicrepo). `tools/build_data.py` rebuilds the text, `tools/build_meals.py` the translations and the catalog.
