//! Every group, command and option. Help, completion, the CLI and the libraries all read this table.
use crate::engine::Command;
use crate::ops::{find, plan, read, tools};

pub struct Group {
    pub name: &'static str,
    /// Turkish name; both work.
    pub also: &'static str,
    /// Command that runs when none is named.
    pub default: &'static str,
    pub en: &'static str,
    pub tr: &'static str,
}

pub struct Opt {
    pub name: &'static str,
    pub short: &'static str,
    pub value: bool,
    pub en: &'static str,
    pub tr: &'static str,
}

const fn g(name: &'static str, also: &'static str, default: &'static str, en: &'static str, tr: &'static str) -> Group {
    Group { name, also, default, en, tr }
}

const fn o(name: &'static str, short: &'static str, value: bool, en: &'static str, tr: &'static str) -> Opt {
    Opt { name, short, value, en, tr }
}

macro_rules! commands {
    ($($group:literal $name:literal $args:literal $options:literal $run:expr, $en:literal, $tr:literal, $example:literal;)*) => {
        pub const COMMANDS: &[Command] = &[$(Command { group: $group, name: $name, args: $args, options: $options, en: $en, tr: $tr, example: $example, run: $run }),*];
    };
}

pub const GROUPS: &[Group] = &[
    g("ayah", "ayet", "show", "Read ayahs, with translations", "Ayet oku, mealiyle"),
    g("surah", "sure", "list", "Surahs: read, find, compare", "Sureler: oku, bul, karşılaştır"),
    g("juz", "cuz", "list", "The 30 juz", "30 cüz"),
    g("hizb", "hizip", "list", "The 60 hizb", "60 hizb"),
    g("quarter", "ceyrek", "list", "The 240 quarters of a hizb", "240 hizb çeyreği"),
    g("page", "sayfa", "show", "The 604 pages of the Madinah mushaf", "Medine mushafının 604 sayfası"),
    g("manzil", "menzil", "list", "The 7 manzils", "7 menzil"),
    g("ruku", "ruku", "list", "The 556 rukus", "556 rükû"),
    g("sajda", "secde", "list", "Ayahs of prostration", "Secde ayetleri"),
    g("search", "ara", "text", "Search translations or the Arabic text", "Mealde ya da Arapça metinde ara"),
    g("word", "kelime", "info", "Words of the Arabic text", "Arapça metnin kelimeleri"),
    g("letter", "harf", "info", "Letters of the Arabic text", "Arapça metnin harfleri"),
    g("meal", "tercume", "list", "Translations", "Mealler"),
    g("tajweed", "tecvid", "show", "Recitation rules, marked in the text", "Tecvid kuralları, metin üzerinde"),
    g("stats", "istatistik", "quran", "Counts and comparisons", "Sayılar ve karşılaştırmalar"),
    g("text", "metin", "find", "Recognise, check and clean Arabic text", "Arapça metni tanı, denetle, sadeleştir"),
    g("ref", "yer", "parse", "Work with references", "Ayet yerleriyle çalış"),
    g("khatm", "hatim", "plan", "Khatm plans", "Hatim planları"),
    g("hifz", "ezber", "blanks", "Memorising", "Ezber"),
    g("quiz", "soru", "next", "Questions to test yourself", "Kendini sınama soruları"),
    g("audio", "ses", "url", "Links to recitations", "Tilavet bağlantıları"),
    g("export", "aktar", "markdown", "Write out in other formats", "Başka biçimlere aktar"),
    g("info", "bilgi", "about", "About qurany", "qurany hakkında"),
    g("completion", "tamamlama", "bash", "Shell completion scripts", "Kabuk tamamlama betikleri"),
];

/// Options every command takes come last, from `json` on.
pub const OPTIONS: &[Opt] = &[
    o("meal", "m", true, "translation ids or languages: tr-ozek,en; none for Arabic only", "meal ya da dil: tr-ozek,en; yalnız Arapça için none"),
    o("limit", "n", true, "how many results; 0 shows all", "kaç sonuç; 0 hepsini gösterir"),
    o("in", "i", true, "only within a passage: 2, \"juz 30\", 2:1-50", "yalnız bir bölümde: 2, \"cüz 30\", 2:1-50"),
    o("notes", "", false, "show the translator's footnotes", "mütercimin dipnotlarını göster"),
    o("n", "", true, "how many", "kaç tane"),
    o("around", "", true, "how much context on each side", "her yanda ne kadar bağlam"),
    o("within", "", true, "how many words apart at most", "aralarında en çok kaç kelime"),
    o("min", "", true, "at least this many letters", "en az bu kadar harf"),
    o("days", "", true, "length of the plan", "planın uzunluğu"),
    o("start", "", true, "first day, as 2027-02-08; today if left out", "ilk gün, 2027-02-08 gibi; yazılmazsa bugün"),
    o("from", "", true, "go on from this ayah", "bu ayetten devam et"),
    o("percent", "", true, "share of words to hide", "gizlenecek kelime yüzdesi"),
    o("times", "", true, "repetitions", "tekrar sayısı"),
    o("ayahs", "", true, "new ayahs a day", "günlük yeni ayet"),
    o("date", "", true, "a day, as 2027-02-08", "bir gün, 2027-02-08 gibi"),
    o("language", "", true, "only this language, as tr", "yalnız bu dil, tr gibi"),
    o("reciter", "r", true, "reciter id or name", "okuyucu adı ya da kimliği"),
    o("seed", "", true, "same number, same random choice", "aynı sayı aynı seçimi verir"),
    o("answer", "a", false, "show the answer", "cevabı göster"),
    o("json", "j", false, "machine-readable output", "makine için JSON çıktısı"),
    o("lang", "l", true, "language of the interface: tr or en", "arayüz dili: tr ya da en"),
    o("color", "", true, "always, never or auto", "always, never ya da auto"),
    o("help", "h", false, "help for a group or command", "grup ya da komut yardımı"),
];

commands! {
    "ayah" "show" "ref..." "meal notes" read::ayah_show, "Read ayahs", "Ayet oku", "2:255 --meal tr,en";
    "ayah" "text" "ref..." "" read::ayah_text, "Arabic text only", "Yalnız Arapça metin", "ayah text 112";
    "ayah" "plain" "ref..." "" read::ayah_plain, "Arabic without vowel marks", "Harekesiz Arapça", "ayah plain 1";
    "ayah" "words" "ref..." "" read::ayah_words, "Word by word, numbered", "Kelime kelime, numaralı", "ayah words 1:1";
    "ayah" "info" "ref..." "" read::ayah_info, "Juz, page, ruku, words, letters", "Cüz, sayfa, rükû, kelime, harf", "ayah info 2:255";
    "ayah" "notes" "ref..." "meal" read::ayah_notes, "The translator's footnotes", "Mütercimin dipnotları", "ayah notes 2:1-5 --meal en-saheeh";
    "ayah" "next" "ref..." "n meal" read::ayah_next, "The ayahs after", "Sonraki ayetler", "ayah next 2:255 --n 2";
    "ayah" "previous" "ref..." "n meal" read::ayah_prev, "The ayahs before", "Önceki ayetler", "ayah previous 2:255";
    "ayah" "context" "ref..." "around meal" read::ayah_context, "With the ayahs around it", "Çevresindeki ayetlerle", "ayah context 94:5 --around 2";
    "ayah" "random" "" "n in seed meal" read::ayah_random, "A random ayah", "Rastgele bir ayet", "ayah random --in \"juz 30\"";
    "ayah" "daily" "" "date meal" read::ayah_daily, "The ayah of the day", "Günün ayeti", "today";
    "ayah" "same" "ref?..." "limit meal" read::ayah_same, "Ayahs with identical text", "Metni birebir aynı ayetler", "ayah same 55:13";
    "ayah" "longest" "" "limit in" read::ayah_longest, "The longest ayahs", "En uzun ayetler", "ayah longest --in 2";
    "ayah" "shortest" "" "limit in" read::ayah_shortest, "The shortest ayahs", "En kısa ayetler", "ayah shortest";
    "ayah" "cite" "ref..." "meal" read::ayah_cite, "A quotation ready to paste", "Yapıştırmaya hazır alıntı", "ayah cite 94:5-6";
    "surah" "list" "" "" read::surah_list, "All 114 surahs", "114 surenin hepsi", "surah list";
    "surah" "show" "ref..." "meal notes" read::ayah_show, "Read a surah", "Sure oku", "surah show yasin";
    "surah" "info" "ref..." "" read::surah_info, "Names, place, order, counts", "Adlar, iniş yeri, sıra, sayılar", "surah info kehf";
    "surah" "find" "query..." "" read::surah_find, "Find a surah by name or meaning", "Adına ya da anlamına göre sure bul", "surah find cave";
    "surah" "first" "ref..." "n meal" read::surah_first, "Its first ayahs", "İlk ayetleri", "surah first bakara --n 5";
    "surah" "last" "ref..." "n meal" read::surah_last, "Its last ayahs", "Son ayetleri", "surah last bakara --n 2";
    "surah" "order" "" "" read::surah_order, "In order of revelation", "İniş sırasına göre", "surah order";
    "surah" "meccan" "" "" read::surah_meccan, "Revealed in Mecca", "Mekke'de inenler", "surah meccan";
    "surah" "medinan" "" "" read::surah_medinan, "Revealed in Medina", "Medine'de inenler", "surah medinan";
    "surah" "longest" "" "limit" read::surah_longest, "The longest surahs", "En uzun sureler", "surah longest";
    "surah" "shortest" "" "limit" read::surah_shortest, "The shortest surahs", "En kısa sureler", "surah shortest";
    "surah" "random" "" "seed" read::surah_random, "A random surah", "Rastgele bir sure", "surah random";
    "surah" "letters" "" "" read::surah_letters, "Surahs that open with separate letters", "Mukattaa harfleriyle başlayan sureler", "surah letters";
    "surah" "unique" "ref..." "limit" read::surah_unique, "Words found in no other surah", "Başka surede geçmeyen kelimeler", "surah unique 112";
    "surah" "compare" "ref..." "" read::surah_compare, "Side by side", "Yan yana", "surah compare 2, 3, 4";
    "juz" "list" "" "limit" read::unit_list, "All juz with their borders", "Bütün cüzler, sınırlarıyla", "juz list";
    "juz" "show" "n" "meal notes" read::unit_show, "Read a juz", "Bir cüz oku", "juz show 30";
    "juz" "info" "n" "" read::unit_info, "Borders and counts", "Sınırlar ve sayılar", "juz info 30";
    "juz" "of" "ref..." "" read::unit_of, "Which juz an ayah is in", "Ayet hangi cüzde", "juz of 2:255";
    "juz" "random" "" "seed" read::unit_random, "A random juz", "Rastgele bir cüz", "juz random";
    "hizb" "list" "" "limit" read::unit_list, "All hizbs with their borders", "Bütün hizbler, sınırlarıyla", "hizb list";
    "hizb" "show" "n" "meal notes" read::unit_show, "Read a hizb", "Bir hizb oku", "hizb show 60";
    "hizb" "info" "n" "" read::unit_info, "Borders and counts", "Sınırlar ve sayılar", "hizb info 60";
    "hizb" "of" "ref..." "" read::unit_of, "Which hizb an ayah is in", "Ayet hangi hizbde", "hizb of 2:255";
    "hizb" "random" "" "seed" read::unit_random, "A random hizb", "Rastgele bir hizb", "hizb random";
    "quarter" "list" "" "limit" read::unit_list, "All quarters with their borders", "Bütün çeyrekler, sınırlarıyla", "quarter list";
    "quarter" "show" "n" "meal notes" read::unit_show, "Read a quarter", "Bir çeyrek oku", "quarter show 1";
    "quarter" "info" "n" "" read::unit_info, "Borders and counts", "Sınırlar ve sayılar", "quarter info 1";
    "quarter" "of" "ref..." "" read::unit_of, "Which quarter an ayah is in", "Ayet hangi çeyrekte", "quarter of 2:255";
    "quarter" "random" "" "seed" read::unit_random, "A random quarter", "Rastgele bir çeyrek", "quarter random";
    "page" "list" "" "limit" read::unit_list, "All pages with their borders", "Bütün sayfalar, sınırlarıyla", "page list";
    "page" "show" "n" "meal notes" read::unit_show, "Read a page", "Bir sayfa oku", "page show 604";
    "page" "info" "n" "" read::unit_info, "Borders and counts", "Sınırlar ve sayılar", "page info 604";
    "page" "of" "ref..." "" read::unit_of, "Which page an ayah is in", "Ayet hangi sayfada", "page of 2:255";
    "page" "random" "" "seed" read::unit_random, "A random page", "Rastgele bir sayfa", "page random";
    "manzil" "list" "" "limit" read::unit_list, "All manzils with their borders", "Bütün menziller, sınırlarıyla", "manzil list";
    "manzil" "show" "n" "meal notes" read::unit_show, "Read a manzil", "Bir menzil oku", "manzil show 7";
    "manzil" "info" "n" "" read::unit_info, "Borders and counts", "Sınırlar ve sayılar", "manzil info 7";
    "manzil" "of" "ref..." "" read::unit_of, "Which manzil an ayah is in", "Ayet hangi menzilde", "manzil of 2:255";
    "manzil" "random" "" "seed" read::unit_random, "A random manzil", "Rastgele bir menzil", "manzil random";
    "ruku" "list" "" "limit" read::unit_list, "All rukus with their borders", "Bütün rükûlar, sınırlarıyla", "ruku list";
    "ruku" "show" "n" "meal notes" read::unit_show, "Read a ruku", "Bir rükû oku", "ruku show 1";
    "ruku" "info" "n" "" read::unit_info, "Borders and counts", "Sınırlar ve sayılar", "ruku info 1";
    "ruku" "of" "ref..." "" read::unit_of, "Which ruku an ayah is in", "Ayet hangi rükûda", "ruku of 2:255";
    "ruku" "random" "" "seed" read::unit_random, "A random ruku", "Rastgele bir rükû", "ruku random";
    "sajda" "list" "" "" read::sajda_list, "The 15 places", "15 yer", "sajda list";
    "sajda" "show" "n?" "meal" read::sajda_show, "Read them", "Secde ayetlerini oku", "sajda show 1";
    "sajda" "next" "ref..." "meal" read::sajda_next, "The next one from an ayah on", "Bir ayetten sonraki ilk secde ayeti", "sajda next 20:1";
    "sajda" "in" "ref..." "meal" read::sajda_in, "Those within a passage", "Bir bölümün içindekiler", "sajda in 22";
    "search" "text" "query..." "meal limit in notes" find::search_text, "Words that begin this way; all must occur", "Böyle başlayan kelimeler; hepsi geçmeli", "search 'sabır namaz' --meal tr";
    "search" "word" "query..." "meal limit in notes" find::search_word, "Whole words", "Tam kelime", "search word rahmet --meal tr";
    "search" "exact" "query..." "meal limit in notes" find::search_exact, "Words side by side, in this order", "Yan yana ve bu sırayla", "search exact 'namazı kılın' --meal tr";
    "search" "suffix" "query..." "meal limit in notes" find::search_suffix, "Words that end this way", "Böyle biten kelimeler", "search suffix ون --in 23";
    "search" "contains" "query..." "meal limit in notes" find::search_contains, "Anywhere inside a word", "Kelimenin herhangi bir yerinde", "search contains niyet --meal tr";
    "search" "any" "query..." "meal limit in notes" find::search_any, "At least one of the words", "Kelimelerden en az biri", "search any 'zeytin incir' --meal tr";
    "search" "near" "query..." "meal limit in within notes" find::search_near, "Words close to each other", "Birbirine yakın kelimeler", "search near 'sabır namaz' --within 4 --meal tr";
    "search" "count" "query..." "meal in" find::search_count, "Only the numbers", "Yalnız sayılar", "search count cennet --meal tr";
    "search" "surahs" "query..." "meal in" find::search_surahs, "How the results spread over the surahs", "Sonuçların surelere dağılımı", "search surahs musa --meal tr";
    "search" "forms" "query..." "meal in limit" find::search_forms, "The forms the word appears in", "Kelimenin geçtiği biçimler", "search forms رحم";
    "search" "notes" "query..." "meal in limit" find::search_notes, "Search the footnotes", "Dipnotlarda ara", "search notes mercy --meal en-saheeh";
    "word" "info" "word..." "in" find::word_info, "How often and where", "Kaç kez, nerede", "word info صلاة";
    "word" "where" "word..." "in limit" find::word_where, "Every place", "Geçtiği her yer", "word where الجنة";
    "word" "context" "word..." "around in limit" find::word_context, "With the words around it", "Çevresindeki kelimelerle", "word context الجنة";
    "word" "neighbors" "word..." "in limit" find::word_neighbors, "What stands before and after it", "Önünde ve ardında ne var", "word neighbors الله";
    "word" "surahs" "word..." "in" find::word_surahs, "Surah by surah", "Sure sure", "word surahs موسى";
    "word" "top" "" "in limit min" find::word_top, "The most frequent words", "En sık kelimeler", "word top --in 2 --min 4";
    "word" "once" "" "in limit" find::word_once, "Words that occur once", "Bir kez geçen kelimeler", "word once --in 18";
    "word" "longest" "" "in limit" find::word_longest, "The longest words", "En uzun kelimeler", "word longest";
    "word" "at" "at..." "" find::word_at, "The word at a place", "Bir yerdeki kelime", "word at 2:255:3";
    "word" "shared" "ref..." "limit" find::word_shared, "Words two passages share", "İki bölümün ortak kelimeleri", "word shared 113, 114";
    "letter" "info" "letter" "in" find::letter_info, "How often a letter occurs", "Bir harf kaç kez geçer", "letter ق --in 50";
    "letter" "list" "" "in" find::letter_list, "All letters by frequency", "Sıklığa göre bütün harfler", "letter list --in 36";
    "letter" "surahs" "letter" "" find::letter_surahs, "Surah by surah", "Sure sure", "letter surahs ن";
    "letter" "missing" "ref..." "" find::letter_missing, "Letters a passage does not use", "Bir bölümde geçmeyen harfler", "letter missing 1";
    "letter" "all" "" "in meal" find::letter_all, "Ayahs with all 28 letters", "28 harfin hepsini taşıyan ayetler", "letter all";
    "meal" "list" "" "language" read::meal_list, "All translations", "Bütün mealler", "meal list --language tr";
    "meal" "languages" "" "" read::meal_languages, "By language", "Dillere göre", "meal languages";
    "meal" "info" "id" "" read::meal_info, "Publisher, version, source", "Yayıncı, sürüm, kaynak", "meal info tr-ozek";
    "meal" "show" "ref..." "meal notes" read::meal_show, "The translation without the Arabic", "Arapçasız, yalnız meal", "meal show 93 --meal tr";
    "meal" "compare" "ref..." "meal notes" read::meal_show, "Translations one under the other", "Mealler alt alta", "meal compare 1:5 --meal tr,en";
    "tajweed" "show" "ref..." "" plan::tajweed_show, "The text in colours", "Renkli metin", "tajweed 112";
    "tajweed" "list" "ref..." "" plan::tajweed_list, "Every rule, word by word", "Her kural, kelime kelime", "tajweed list 1:7";
    "tajweed" "rules" "" "" plan::tajweed_rules, "The 18 rules", "18 kural", "tajweed rules";
    "tajweed" "rule" "rule..." "" plan::tajweed_rule, "One rule with examples", "Bir kural, örnekleriyle", "tajweed rule iqlab";
    "tajweed" "find" "rule..." "in limit" plan::tajweed_find, "Where a rule occurs", "Bir kural nerelerde geçer", "tajweed find iqlab --in 2";
    "tajweed" "stats" "" "in" plan::tajweed_stats, "How often each rule occurs", "Her kural kaç kez geçer", "tajweed stats --in 36";
    "stats" "quran" "" "" plan::stats_quran, "The whole Qur'an", "Kur'an'ın tamamı", "stats";
    "stats" "of" "ref..." "" plan::stats_of, "One passage", "Bir bölüm", "stats of juz 30";
    "stats" "compare" "ref..." "" plan::stats_compare, "Passages side by side", "Bölümler yan yana", "stats compare 2, 3, juz 30";
    "stats" "surahs" "" "" plan::stats_surahs, "All surahs", "Bütün sureler", "stats surahs";
    "stats" "juz" "" "" plan::stats_juz, "All juz", "Bütün cüzler", "stats juz";
    "stats" "places" "" "" plan::stats_places, "Mecca and Medina", "Mekke ve Medine", "stats places";
    "stats" "lengths" "" "in" plan::stats_lengths, "Ayahs by length", "Uzunluğa göre ayetler", "stats lengths";
    "text" "find" "quote..." "limit" find::text_find, "Which ayah is this?", "Bu hangi ayet?", "text find 'ان مع العسر يسرا'";
    "text" "verify" "ref quote..." "" find::text_verify, "Check a quotation against the ayah", "Alıntıyı ayetle karşılaştır", "text verify 94:6 'ان مع العسر يسرا'";
    "text" "strip" "text..." "" tools::text_strip, "Remove vowel marks", "Harekeleri kaldır", "text strip 'بِسْمِ ٱللَّهِ'";
    "text" "fold" "text..." "" tools::text_fold, "The form used for searching", "Aramada kullanılan biçim", "text fold 'Âl-i İmrân'";
    "text" "digits" "text..." "" tools::text_digits, "2:255 to ٢:٢٥٥ and back", "2:255 ile ٢:٢٥٥ arasında çevir", "text digits 2:255";
    "text" "marks" "text..." "" tools::text_marks, "Every sign with its Unicode number", "Her işaret, Unicode numarasıyla", "text marks 'ٱللَّهِ'";
    "text" "checksum" "" "" tools::text_checksum, "Prove that the text is unaltered", "Metnin değişmediğini kanıtla", "text checksum";
    "ref" "parse" "ref..." "" tools::ref_parse, "What a reference means", "Bir yer yazımı ne anlama gelir", "ref 'yasin 1-12, juz 30'";
    "ref" "expand" "ref..." "" tools::ref_expand, "Every ayah in it", "İçindeki her ayet", "ref expand 112";
    "ref" "id" "ref..." "" tools::ref_id, "Its number from 1 to 6236", "1 ile 6236 arasındaki numarası", "ref id 2:255";
    "ref" "from-id" "id" "" tools::ref_from_id, "The ayah with this number", "Bu numaradaki ayet", "ref from-id 262";
    "ref" "distance" "ref..." "" tools::ref_distance, "How far apart two ayahs are", "İki ayet arası ne kadar", "ref distance 2:255, 3:18";
    "ref" "link" "ref..." "" tools::ref_link, "Links to websites", "Sitelerdeki bağlantıları", "ref link 2:255";
    "ref" "random" "" "in seed" tools::ref_random, "A random reference", "Rastgele bir yer", "ref random";
    "khatm" "plan" "" "days start from" plan::khatm_plan, "Page by page, day by day", "Sayfa sayfa, gün gün", "khatm plan --days 30 --start 2027-02-08";
    "khatm" "day" "day" "days start from meal" plan::khatm_day, "Read the portion of a day", "Bir günün payını oku", "khatm day 5 --days 30";
    "khatm" "progress" "ref..." "" plan::khatm_progress, "How much is read, how much is left", "Ne kadarı okundu, ne kadarı kaldı", "khatm progress 18:110";
    "khatm" "pace" "pages" "start from" plan::khatm_pace, "When it ends at so many pages a day", "Günde şu kadar sayfayla ne zaman biter", "khatm pace 5";
    "khatm" "group" "people..." "" plan::khatm_group, "Share the 30 juz among people", "30 cüzü kişilere dağıt", "khatm group 'Ayşe, Ali, Zeynep'";
    "hifz" "blanks" "ref..." "percent seed" plan::hifz_blanks, "Hide some words", "Bazı kelimeleri gizle", "hifz blanks 67:1-5 --percent 40";
    "hifz" "initials" "ref..." "" plan::hifz_initials, "First letters only", "Yalnız ilk harfler", "hifz initials 112";
    "hifz" "openings" "ref..." "n" plan::hifz_openings, "How each ayah begins", "Her ayetin başı", "hifz openings 78:1-10";
    "hifz" "steps" "ref..." "times" plan::hifz_steps, "Learn, join, repeat", "Öğren, ekle, tekrarla", "hifz steps 112";
    "hifz" "plan" "ref..." "ayahs start" plan::hifz_plan, "New ayahs and repetitions by day", "Güne göre yeni ayet ve tekrar", "hifz plan 67 --ayahs 3";
    "quiz" "next" "" "in seed answer" plan::quiz_next, "Which ayah comes next?", "Hangi ayet gelir?", "quiz next --in \"juz 30\"";
    "quiz" "surah" "" "in seed answer" plan::quiz_surah, "Which surah is it from?", "Hangi sureden?", "quiz surah --in \"juz 30\"";
    "quiz" "missing" "" "in seed answer" plan::quiz_missing, "Which word is missing?", "Hangi kelime eksik?", "quiz missing --in \"juz 30\"";
    "quiz" "meal" "" "in seed answer meal" plan::quiz_meal, "What does it mean?", "Meali hangisi?", "quiz meal --in \"juz 30\"";
    "quiz" "juz" "" "in seed answer" plan::quiz_juz, "Which juz is it in?", "Hangi cüzde?", "quiz juz --in \"juz 30\"";
    "audio" "url" "ref..." "reciter" tools::audio_url, "A link for each ayah", "Her ayet için bağlantı", "audio url 112 --reciter husary";
    "audio" "playlist" "ref..." "reciter" tools::audio_playlist, "An M3U playlist", "M3U çalma listesi", "audio playlist 36";
    "audio" "reciters" "query?..." "" tools::audio_reciters, "All reciters", "Bütün okuyucular", "audio reciters husary";
    "export" "markdown" "ref..." "meal" tools::export_markdown, "Markdown", "Markdown", "export markdown 112 --meal tr";
    "export" "text" "ref..." "meal" tools::export_text, "Plain lines", "Düz satırlar", "export text 112 --meal tr";
    "export" "json" "ref..." "meal" tools::export_json, "JSON", "JSON", "export json 112 --meal tr";
    "export" "csv" "ref..." "meal" tools::export_csv, "CSV", "CSV", "export csv 112 --meal tr";
    "export" "tsv" "ref..." "meal" tools::export_tsv, "TSV", "TSV", "export tsv 112 --meal tr";
    "export" "html" "ref..." "meal" tools::export_html, "HTML", "HTML", "export html 112 --meal tr";
    "info" "about" "" "" tools::info_about, "Version and size", "Sürüm ve kapsam", "info";
    "info" "sources" "" "" tools::info_sources, "Where everything comes from", "Her şeyin kaynağı", "info sources";
    "info" "commands" "group?" "" tools::info_commands, "Every command", "Bütün komutlar", "info commands search";
    "completion" "bash" "" "" tools::completion, "For Bash", "Bash için", "completion bash";
    "completion" "zsh" "" "" tools::completion, "For Zsh", "Zsh için", "completion zsh";
    "completion" "fish" "" "" tools::completion, "For fish", "fish için", "completion fish";
    "completion" "powershell" "" "" tools::completion, "For PowerShell", "PowerShell için", "completion powershell";
}
