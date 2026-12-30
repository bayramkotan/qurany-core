//! Every group, command and option. Help, completion, the CLI and the libraries all read this table.
use crate::engine::Command;
use crate::ops::{act, ask, count, date, explore, find, grammar, names, own, plan, quote, read, readings, roots, seek, tafsir, tools};
use crate::{serve, session};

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
    g("read", "oku", "show", "Read on, page by page", "Kaldığın yerden, sayfa sayfa oku"),
    g("ayah", "ayet", "show", "Read ayahs, with translations", "Ayet oku, mealiyle"),
    g("surah", "sure", "list", "Surahs: read, find, compare", "Sureler: oku, bul, karşılaştır"),
    g("juz", "cüz", "list", "The 30 juz", "30 cüz"),
    g("hizb", "hizip", "list", "The 60 hizb", "60 hizb"),
    g("quarter", "çeyrek", "list", "The 240 quarters of a hizb", "240 hizb çeyreği"),
    g("page", "sayfa", "show", "The 604 pages of the Madinah mushaf", "Medine mushafının 604 sayfası"),
    g("manzil", "menzil", "list", "The 7 manzils", "7 menzil"),
    g("ruku", "rükû", "list", "The 556 rukus", "556 rükû"),
    g("sajda", "secde", "list", "Ayahs of prostration", "Secde ayetleri"),
    g("search", "ara", "text", "Search translations or the Arabic text", "Mealde ya da Arapça metinde ara"),
    g("word", "kelime", "info", "Words of the Arabic text", "Arapça metnin kelimeleri"),
    g("root", "kök", "info", "Roots, dictionary forms, verb forms", "Kökler, sözlük biçimleri, fiil bâbları"),
    g("grammar", "dilbilgisi", "of", "What every word is: noun, verb, tense, case", "Her kelime nedir: isim, fiil, zaman, irab"),
    g("letter", "harf", "info", "Letters of the Arabic text", "Arapça metnin harfleri"),
    g("sign", "hareke", "list", "Vowel and reading signs", "Harekeler ve okuma işaretleri"),
    g("abjad", "ebced", "of", "The number value of letters", "Harflerin sayı değeri"),
    g("name", "isim", "list", "Prophets, places, peoples and other names", "Peygamber, yer, kavim ve başka adlar"),
    g("meal", "tercüme", "list", "Translations", "Mealler"),
    g("tafsir", "tefsir", "show", "34 classical commentaries, in Arabic", "34 klasik tefsir, Arapça"),
    g("reading", "kıraat", "list", "Other readings beside Hafs, and the Indo-Pak script", "Hafs dışındaki kıraatler ve Hint-Pakistan yazımı"),
    g("tajweed", "tecvid", "show", "Recitation rules, marked in the text", "Tecvid kuralları, metin üzerinde"),
    g("stats", "istatistik", "quran", "Counts and comparisons", "Sayılar ve karşılaştırmalar"),
    g("chart", "grafik", "surahs", "Charts in the terminal", "Terminalde grafikler"),
    g("text", "metin", "find", "Recognise, check and clean Arabic text", "Arapça metni tanı, denetle, sadeleştir"),
    g("ref", "yer", "parse", "Work with references", "Ayet yerleriyle çalış"),
    g("khatm", "hatim", "plan", "Khatm plans", "Hatim planları"),
    g("hifz", "ezber", "blanks", "Memorising", "Ezber"),
    g("ask", "sor", "find", "Questions about the Qur'an and their answers", "Kur'an hakkında sorular ve cevapları"),
    g("quiz", "soru", "next", "Questions to test yourself", "Kendini sınama soruları"),
    g("log", "günlük", "today", "Your reading log, goal and streak", "Okuma günlüğün, hedefin, serin"),
    g("bookmark", "yerimi", "list", "Your bookmarks", "Yer imlerin"),
    g("note", "not", "list", "Your notes on ayahs", "Ayetlere yazdığın notlar"),
    g("collection", "liste", "list", "Your own lists of ayahs, used as @name", "Kendi ayet listelerin, @ad ile kullanılır"),
    g("audio", "ses", "url", "Links to recitations", "Tilavet bağlantıları"),
    g("export", "aktar", "markdown", "Write out in other formats", "Başka biçimlere aktar"),
    g("date", "tarih", "today", "Hijri dates, Ramadan, special days", "Hicrî tarih, Ramazan, özel günler"),
    g("info", "bilgi", "about", "About qurany", "qurany hakkında"),
    g("config", "ayar", "list", "Your settings", "Ayarların"),
    g("alias", "kısayol", "list", "Your own short commands", "Kendi kısa komutların"),
    g("shell", "kabuk", "start", "Many commands in one session", "Tek oturumda çok komut"),
    g("serve", "sun", "http", "For other programs: HTTP and MCP", "Başka programlar için: HTTP ve MCP"),
    g("completion", "tamamlama", "bash", "Shell completion scripts", "Kabuk tamamlama betikleri"),
];

/// Options every command takes come last, from `where` on.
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
    o("not", "", true, "a word that must not occur", "geçmemesi gereken kelime"),
    o("kind", "k", true, "which kind, see the kinds or quiz help", "hangi tür"),
    o("topic", "", true, "surahs, ayahs, stories, sayings, duas, nature, hereafter, facts, terms or meanings", "sureler, bilinen ayetler, kıssalar, kim söyledi, dualar, tabiat, âhiret, sayılar, terimler ya da sure adları"),
    o("level", "", true, "easy, medium or hard", "kolay, orta ya da zor"),
    o("label", "", true, "a name for it", "ona vereceğin ad"),
    o("grade", "g", true, "again, hard, good or easy", "yeniden, zor, iyi ya da kolay"),
    o("year", "", true, "Hijri year, as 1448", "hicrî yıl, 1448 gibi"),
    o("width", "", true, "how many columns", "kaç sütun"),
    o("pace", "", true, "words a minute", "dakikada kelime"),
    o("dir", "", true, "folder for the files", "dosyaların klasörü"),
    o("site", "", true, "quran.com, tanzil or quranenc", "quran.com, tanzil ya da quranenc"),
    o("port", "", true, "port number", "port numarası"),
    o("yes", "y", false, "do not ask again", "tekrar sormadan yap"),
    o("check", "", false, "only look, install nothing", "yalnız bak, bir şey kurma"),
    o("reading", "", true, "which readings: warsh, qalun, duri, susi, shubah, indopak", "hangi kıraat: warsh, qalun, duri, susi, shubah, indopak"),
    o("tafsir", "", true, "which commentaries: jalalayn, ibn-kathir, tabari …", "hangi tefsir: jalalayn, ibn-kathir, tabari …"),
    o("where", "w", true, "only rows like: ayahs>100, revealed=Mecca, name~nur", "yalnız şunlar: ayet>100, indiği yer=Mekke, ad~nur"),
    o("sort", "s", true, "order by a column", "bir sütuna göre sırala"),
    o("desc", "", false, "the other way round", "tersten"),
    o("fields", "", true, "only these columns, in this order", "yalnız bu sütunlar, bu sırayla"),
    o("format", "f", true, "text, json, jsonl, csv, tsv, md, yaml, html, refs, count, plain", "text, json, jsonl, csv, tsv, md, yaml, html, refs, count, plain"),
    o("template", "t", true, "your own line: \"{ref} {meal}\"", "kendi satırın: \"{ref} {meal}\""),
    o("out", "o", true, "write into a file", "dosyaya yaz"),
    o("copy", "c", false, "copy to the clipboard", "panoya kopyala"),
    o("json", "j", false, "machine-readable output", "makine için JSON çıktısı"),
    o("lang", "l", true, "language of the interface: tr or en", "arayüz dili: tr ya da en"),
    o("color", "", true, "always, never or auto", "always, never ya da auto"),
    o("help", "h", false, "help for a group or command", "grup ya da komut yardımı"),
];

/// Turkish names of the commands; both work, with or without the Turkish letters.
pub const TURKISH: &[(&str, &str)] = &[
    ("about", "hakkında"), ("add", "ekle"), ("all", "hepsi"), ("anagrams", "anagram"), ("any", "herhangi"), ("arabic", "arapça"), ("at", "şurada"),
    ("available", "indirilebilir"), ("between", "arası"), ("blanks", "boşluk"), ("calendar", "takvim"), ("cancel", "bırak"), ("cards", "kartlar"), ("card", "kart"),
    ("checksum", "sağlama"), ("cite", "alıntı"), ("clear", "temizle"), ("commands", "komutlar"), ("common", "ortak"), ("compare", "karşılaştır"), ("contains", "içerir"),
    ("context", "bağlam"), ("count", "say"), ("coverage", "kapsam"), ("daily", "günlük"), ("day", "gün"), ("delete", "sil"), ("densest", "yoğunlar"),
    ("density", "yoğunluk"), ("diff", "fark"), ("digits", "rakam"), ("distance", "uzaklık"), ("doctor", "denetim"), ("done", "okundu"), ("download", "indir"),
    ("due", "bekleyen"), ("earlier", "öncekiler"), ("edit", "düzenle"), ("endings", "sonlar"), ("ends", "biten"), ("exact", "tam"), ("examples", "örnekler"),
    ("expand", "aç"), ("export", "aktar"), ("family", "aile"), ("find", "bul"), ("first", "ilk"), ("fold", "sadeleştir"), ("forecast", "tahmin"), ("format", "biçim"),
    ("forms", "biçimler"), ("friday", "cuma"), ("fuzzy", "yaklaşık"), ("get", "getir"), ("goal", "hedef"), ("grade", "not"), ("gregorian", "miladi"), ("group", "grup"),
    ("groups", "gruplar"), ("growth", "artış"), ("history", "geçmiş"), ("id", "numara"), ("from-id", "numaradan"), ("import", "yükle"), ("in", "içinde"),
    ("index", "dizin"), ("info", "bilgi"), ("initials", "başharfler"), ("invert", "tersi"), ("joins", "geçişler"), ("kinds", "türler"), ("label", "etiket"),
    ("languages", "diller"), ("lemmas", "sözlük"), ("brief", "kısaca"), ("conjugate", "çekim"), ("grammar", "dilbilgisi"), ("number", "sayısı"), ("numbers", "sayılar"), ("once", "birkez"), ("root", "kök"), ("verbs", "fiiller"), ("last", "son"), ("later", "sonrakiler"), ("left", "kalan"), ("length", "uzunluk"), ("lengths", "uzunluklar"), ("letters", "harfler"),
    ("link", "bağlantı"), ("list", "liste"), ("longest", "uzunlar"), ("mark", "işaretle"), ("marks", "işaretler"), ("meccan", "mekki"), ("medinan", "medeni"),
    ("merge", "birleştir"), ("middle", "orta"), ("minus", "çıkar"), ("missing", "eksik"), ("month", "ay"), ("months", "aylar"), ("name", "ad"), ("names", "adlar"),
    ("near", "yakın"), ("neighbors", "komşular"), ("next", "sonraki"), ("normalize", "düzelt"), ("notes", "dipnotlar"), ("of", "hangi"), ("on", "üzerine"),
    ("open", "sayfaaç"), ("openings", "başlangıçlar"), ("options", "seçenekler"), ("order", "sıra"), ("own", "benim"), ("pace", "hız"),
    ("page", "sayfa"), ("pages", "sayfalar"), ("pairs", "ikililer"), ("parse", "çöz"), ("path", "konum"), ("phrases", "ifadeler"), ("place", "yer"), ("places", "yerler"),
    ("plain", "harekesiz"), ("plan", "plan"), ("play", "çal"), ("playlist", "çalmalistesi"), ("prayers", "namazlar"), ("previous", "önceki"), ("progress", "ilerleme"),
    ("ramadan", "ramazan"), ("random", "rastgele"), ("reciters", "okuyucular"), ("records", "rekorlar"), ("refs", "yerleri"), ("regex", "kalıp"), ("remove", "kaldır"),
    ("rename", "adlandır"), ("repeat", "tekrarla"), ("repeated", "tekrarlar"), ("reset", "sıfırla"), ("review", "tekrar"), ("rukus", "rükular"), ("rule", "kural"),
    ("rules", "kurallar"), ("run", "çalıştır"), ("sajdas", "secdeler"), ("same", "aynı"), ("sample", "örneklem"), ("scan", "tara"), ("schools", "mezhepler"),
    ("set", "ayarla"), ("setup", "kurulum"), ("shared", "ortaklar"), ("shortest", "kısalar"), ("show", "göster"), ("shuffle", "karıştır"), ("signs", "harekeler"),
    ("similar", "benzer"), ("sources", "kaynaklar"), ("special", "özelgünler"), ("spell", "hecele"), ("spellings", "yazılışlar"), ("split", "böl"), ("start", "başlat"),
    ("starts", "başlayan"), ("stats", "istatistik"), ("status", "durum"), ("steps", "adımlar"), ("streak", "seri"), ("strip", "arındır"), ("suffix", "sonek"),
    ("suggest", "öner"), ("surah", "sure"), ("surahs", "sureler"), ("table", "tablo"), ("text", "metin"), ("time", "süre"), ("timeline", "zaman"), ("tip", "ipucu"),
    ("today", "bugün"), ("together", "birlikte"), ("topics", "konular"), ("top", "sık"), ("undo", "geri"), ("unique", "özgün"), ("unset", "kaldır"), ("update", "güncelle"), ("url", "adres"), ("verify", "doğrula"),
    ("week", "hafta"), ("where", "nerede"), ("with", "ayetli"), ("without", "olmadan"), ("word", "kelime"), ("words", "kelimeler"), ("year", "yıl"),
];
pub fn turkish(name: &str) -> Option<&'static str> {
    TURKISH.iter().find(|t| t.0 == name).map(|t| t.1)
}

/// Options that belong to no command in particular.
pub fn common(name: &str) -> bool {
    OPTIONS.iter().skip_while(|o| o.name != "where").any(|o| o.name == name)
}

commands! {
    "read" "show" "ref..." "meal notes" read::ayah_show, "Read a passage", "Bir bölüm oku", "read 1";
    "read" "open" "ref?..." "meal" session::read_open, "Turn the pages: next, back, bookmark, log", "Sayfaları çevir: ileri, geri, yer imi, kayıt", "read open page 604";
    "read" "next" "" "n meal" own::read_next, "The next ayahs after your place", "Kaldığın yerden sonraki ayetler", "read next --n 3";
    "read" "place" "" "" own::read_place, "Where you stopped", "Kaldığın yer", "read place";
    "read" "mark" "ref..." "" own::read_mark, "Set your place", "Kaldığın yeri belirle", "read mark 2:142";
    "read" "time" "ref..." "pace" act::read_time, "How long it takes to read aloud", "Sesli okumak ne kadar sürer", "read time yasin";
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
    "ayah" "compare" "ref..." "meal" explore::ayah_compare, "Two ayahs, their differences marked", "İki ayet, farkları işaretli", "ayah compare 2:62, 5:69";
    "ayah" "similar" "ref..." "limit meal" explore::ayah_similar, "Ayahs easily confused with it", "Onunla karışabilecek ayetler", "ayah similar 2:62";
    "ayah" "starts" "quote..." "limit in meal" explore::ayah_starts, "Ayahs that begin with these words", "Bu kelimelerle başlayan ayetler", "ayah starts 'يا أيها الناس'";
    "ayah" "ends" "quote..." "limit in meal" explore::ayah_ends, "Ayahs that end with these words", "Bu kelimelerle biten ayetler", "ayah ends 'غفور رحيم'";
    "ayah" "length" "n" "limit in meal" explore::ayah_length, "Ayahs of so many words", "Şu kadar kelimelik ayetler", "ayah length 1";
    "ayah" "spell" "ref..." "" explore::ayah_spell, "Letter by letter", "Harf harf", "ayah spell 112:1";
    "ayah" "endings" "ref..." "" explore::ayah_endings, "Last word and letter of each", "Her birinin son kelimesi ve harfi", "ayah endings 91";
    "ayah" "card" "ref..." "width meal" explore::ayah_card, "Set apart, for a screenshot", "Çerçeve içinde, ekran görüntüsü için", "ayah card 94:5-6";
    "ayah" "basmala" "" "" explore::ayah_basmala, "Where the basmala stands", "Besmele nerelerde", "ayah basmala";
    "ayah" "middle" "ref..." "meal" explore::ayah_middle, "The middle of a passage", "Bir bölümün ortası", "ayah middle all";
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
    "surah" "next" "ref..." "" explore::surah_next, "The surah after", "Sonraki sure", "surah next yasin";
    "surah" "previous" "ref..." "" explore::surah_prev, "The surah before", "Önceki sure", "surah previous yasin";
    "surah" "with" "n" "" explore::surah_with, "Surahs with so many ayahs", "Şu kadar ayeti olan sureler", "surah with 11";
    "surah" "names" "ref?..." "" explore::surah_names, "Names and meanings", "Adları ve anlamları", "surah names";
    "surah" "openings" "" "n" explore::surah_openings, "The first words of every surah", "Her surenin ilk kelimeleri", "surah openings";
    "surah" "top" "ref..." "limit min" explore::surah_top, "Its most frequent words", "En sık kelimeleri", "surah top yusuf";
    "surah" "rukus" "ref..." "" explore::surah_rukus, "Its rukus", "Rükûları", "surah rukus bakara";
    "surah" "pages" "ref..." "" explore::surah_pages, "Its pages", "Sayfaları", "surah pages yasin";
    "surah" "juz" "ref..." "" explore::surah_juz, "The juz it lies in", "Bulunduğu cüzler", "surah juz bakara";
    "surah" "similar" "ref..." "limit" explore::surah_similar, "Surahs that share its words", "Kelimeleri ona benzeyen sureler", "surah similar 113";
    "surah" "endings" "ref..." "" explore::surah_endings, "Letters its ayahs end with", "Ayetlerinin bittiği harfler", "surah endings kamer";
    "surah" "repeated" "ref?..." "limit" explore::surah_repeated, "Ayahs that come back in a surah", "Sure içinde tekrar eden ayetler", "surah repeated rahman";
    "surah" "middle" "ref..." "meal" explore::surah_middle, "Its middle ayah", "Ortasındaki ayet", "surah middle kehf";
    "surah" "earlier" "ref..." "" explore::surah_earlier, "Revealed before it", "Ondan önce inenler", "surah earlier 74";
    "surah" "later" "ref..." "" explore::surah_later, "Revealed after it", "Ondan sonra inenler", "surah later 9";
    "surah" "sajdas" "" "" explore::surah_sajdas, "Surahs with a prostration", "Secde ayeti olan sureler", "surah sajdas";
    "juz" "list" "" "limit" read::unit_list, "All juz with their borders", "Bütün cüzler, sınırlarıyla", "juz list";
    "juz" "show" "n" "meal notes" read::unit_show, "Read a juz", "Bir cüz oku", "juz show 30";
    "juz" "info" "n" "" read::unit_info, "Borders and counts", "Sınırlar ve sayılar", "juz info 30";
    "juz" "of" "ref..." "" read::unit_of, "Which juz an ayah is in", "Ayet hangi cüzde", "juz of 2:255";
    "juz" "random" "" "seed" read::unit_random, "A random juz", "Rastgele bir cüz", "juz random";
    "juz" "next" "ref..." "" explore::unit_next, "The juz after an ayah", "Bir ayetten sonraki cüz", "juz next 2:255";
    "juz" "previous" "ref..." "" explore::unit_prev, "The juz before an ayah", "Bir ayetten önceki cüz", "juz previous 4:1";
    "juz" "first" "n" "meal" explore::unit_first, "Its first ayah", "İlk ayeti", "juz first 30";
    "juz" "last" "n" "meal" explore::unit_last, "Its last ayah", "Son ayeti", "juz last 30";
    "juz" "surahs" "n" "" explore::unit_surahs, "The surahs in it", "İçindeki sureler", "juz surahs 30";
    "juz" "top" "n" "limit min" explore::unit_top, "Its most frequent words", "En sık kelimeleri", "juz top 30";
    "juz" "longest" "" "limit" explore::unit_longest, "The longest ones", "En uzunları", "juz longest";
    "juz" "shortest" "" "limit" explore::unit_shortest, "The shortest ones", "En kısaları", "juz shortest";
    "juz" "compare" "numbers..." "" explore::unit_compare, "Side by side", "Yan yana", "juz compare 1, 30";
    "hizb" "list" "" "limit" read::unit_list, "All hizbs with their borders", "Bütün hizbler, sınırlarıyla", "hizb list";
    "hizb" "show" "n" "meal notes" read::unit_show, "Read a hizb", "Bir hizb oku", "hizb show 60";
    "hizb" "info" "n" "" read::unit_info, "Borders and counts", "Sınırlar ve sayılar", "hizb info 60";
    "hizb" "of" "ref..." "" read::unit_of, "Which hizb an ayah is in", "Ayet hangi hizbde", "hizb of 2:255";
    "hizb" "random" "" "seed" read::unit_random, "A random hizb", "Rastgele bir hizb", "hizb random";
    "hizb" "next" "ref..." "" explore::unit_next, "The hizb after an ayah", "Bir ayetten sonraki hizb", "hizb next 2:255";
    "hizb" "previous" "ref..." "" explore::unit_prev, "The hizb before an ayah", "Bir ayetten önceki hizb", "hizb previous 4:1";
    "hizb" "first" "n" "meal" explore::unit_first, "Its first ayah", "İlk ayeti", "hizb first 60";
    "hizb" "last" "n" "meal" explore::unit_last, "Its last ayah", "Son ayeti", "hizb last 60";
    "hizb" "surahs" "n" "" explore::unit_surahs, "The surahs in it", "İçindeki sureler", "hizb surahs 60";
    "hizb" "top" "n" "limit min" explore::unit_top, "Its most frequent words", "En sık kelimeleri", "hizb top 60";
    "hizb" "longest" "" "limit" explore::unit_longest, "The longest ones", "En uzunları", "hizb longest";
    "hizb" "shortest" "" "limit" explore::unit_shortest, "The shortest ones", "En kısaları", "hizb shortest";
    "hizb" "compare" "numbers..." "" explore::unit_compare, "Side by side", "Yan yana", "hizb compare 1, 60";
    "quarter" "list" "" "limit" read::unit_list, "All quarters with their borders", "Bütün çeyrekler, sınırlarıyla", "quarter list";
    "quarter" "show" "n" "meal notes" read::unit_show, "Read a quarter", "Bir çeyrek oku", "quarter show 1";
    "quarter" "info" "n" "" read::unit_info, "Borders and counts", "Sınırlar ve sayılar", "quarter info 1";
    "quarter" "of" "ref..." "" read::unit_of, "Which quarter an ayah is in", "Ayet hangi çeyrekte", "quarter of 2:255";
    "quarter" "random" "" "seed" read::unit_random, "A random quarter", "Rastgele bir çeyrek", "quarter random";
    "quarter" "next" "ref..." "" explore::unit_next, "The quarter after an ayah", "Bir ayetten sonraki çeyrek", "quarter next 2:255";
    "quarter" "previous" "ref..." "" explore::unit_prev, "The quarter before an ayah", "Bir ayetten önceki çeyrek", "quarter previous 4:1";
    "quarter" "first" "n" "meal" explore::unit_first, "Its first ayah", "İlk ayeti", "quarter first 1";
    "quarter" "last" "n" "meal" explore::unit_last, "Its last ayah", "Son ayeti", "quarter last 1";
    "quarter" "surahs" "n" "" explore::unit_surahs, "The surahs in it", "İçindeki sureler", "quarter surahs 1";
    "quarter" "top" "n" "limit min" explore::unit_top, "Its most frequent words", "En sık kelimeleri", "quarter top 1";
    "quarter" "longest" "" "limit" explore::unit_longest, "The longest ones", "En uzunları", "quarter longest";
    "quarter" "shortest" "" "limit" explore::unit_shortest, "The shortest ones", "En kısaları", "quarter shortest";
    "quarter" "compare" "numbers..." "" explore::unit_compare, "Side by side", "Yan yana", "quarter compare 1, 240";
    "page" "list" "" "limit" read::unit_list, "All pages with their borders", "Bütün sayfalar, sınırlarıyla", "page list";
    "page" "show" "n" "meal notes" read::unit_show, "Read a page", "Bir sayfa oku", "page show 604";
    "page" "info" "n" "" read::unit_info, "Borders and counts", "Sınırlar ve sayılar", "page info 604";
    "page" "of" "ref..." "" read::unit_of, "Which page an ayah is in", "Ayet hangi sayfada", "page of 2:255";
    "page" "random" "" "seed" read::unit_random, "A random page", "Rastgele bir sayfa", "page random";
    "page" "next" "ref..." "" explore::unit_next, "The page after an ayah", "Bir ayetten sonraki sayfa", "page next 2:255";
    "page" "previous" "ref..." "" explore::unit_prev, "The page before an ayah", "Bir ayetten önceki sayfa", "page previous 4:1";
    "page" "first" "n" "meal" explore::unit_first, "Its first ayah", "İlk ayeti", "page first 604";
    "page" "last" "n" "meal" explore::unit_last, "Its last ayah", "Son ayeti", "page last 604";
    "page" "surahs" "n" "" explore::unit_surahs, "The surahs in it", "İçindeki sureler", "page surahs 604";
    "page" "top" "n" "limit min" explore::unit_top, "Its most frequent words", "En sık kelimeleri", "page top 604";
    "page" "longest" "" "limit" explore::unit_longest, "The longest ones", "En uzunları", "page longest";
    "page" "shortest" "" "limit" explore::unit_shortest, "The shortest ones", "En kısaları", "page shortest";
    "page" "compare" "numbers..." "" explore::unit_compare, "Side by side", "Yan yana", "page compare 1, 604";
    "manzil" "list" "" "limit" read::unit_list, "All manzils with their borders", "Bütün menziller, sınırlarıyla", "manzil list";
    "manzil" "show" "n" "meal notes" read::unit_show, "Read a manzil", "Bir menzil oku", "manzil show 7";
    "manzil" "info" "n" "" read::unit_info, "Borders and counts", "Sınırlar ve sayılar", "manzil info 7";
    "manzil" "of" "ref..." "" read::unit_of, "Which manzil an ayah is in", "Ayet hangi menzilde", "manzil of 2:255";
    "manzil" "random" "" "seed" read::unit_random, "A random manzil", "Rastgele bir menzil", "manzil random";
    "manzil" "next" "ref..." "" explore::unit_next, "The manzil after an ayah", "Bir ayetten sonraki menzil", "manzil next 2:255";
    "manzil" "previous" "ref..." "" explore::unit_prev, "The manzil before an ayah", "Bir ayetten önceki menzil", "manzil previous 10:1";
    "manzil" "first" "n" "meal" explore::unit_first, "Its first ayah", "İlk ayeti", "manzil first 7";
    "manzil" "last" "n" "meal" explore::unit_last, "Its last ayah", "Son ayeti", "manzil last 7";
    "manzil" "surahs" "n" "" explore::unit_surahs, "The surahs in it", "İçindeki sureler", "manzil surahs 7";
    "manzil" "top" "n" "limit min" explore::unit_top, "Its most frequent words", "En sık kelimeleri", "manzil top 7";
    "manzil" "longest" "" "limit" explore::unit_longest, "The longest ones", "En uzunları", "manzil longest";
    "manzil" "shortest" "" "limit" explore::unit_shortest, "The shortest ones", "En kısaları", "manzil shortest";
    "manzil" "compare" "numbers..." "" explore::unit_compare, "Side by side", "Yan yana", "manzil compare 1, 7";
    "ruku" "list" "" "limit" read::unit_list, "All rukus with their borders", "Bütün rükûlar, sınırlarıyla", "ruku list";
    "ruku" "show" "n" "meal notes" read::unit_show, "Read a ruku", "Bir rükû oku", "ruku show 1";
    "ruku" "info" "n" "" read::unit_info, "Borders and counts", "Sınırlar ve sayılar", "ruku info 1";
    "ruku" "of" "ref..." "" read::unit_of, "Which ruku an ayah is in", "Ayet hangi rükûda", "ruku of 2:255";
    "ruku" "random" "" "seed" read::unit_random, "A random ruku", "Rastgele bir rükû", "ruku random";
    "ruku" "next" "ref..." "" explore::unit_next, "The ruku after an ayah", "Bir ayetten sonraki rükû", "ruku next 2:255";
    "ruku" "previous" "ref..." "" explore::unit_prev, "The ruku before an ayah", "Bir ayetten önceki rükû", "ruku previous 4:1";
    "ruku" "first" "n" "meal" explore::unit_first, "Its first ayah", "İlk ayeti", "ruku first 1";
    "ruku" "last" "n" "meal" explore::unit_last, "Its last ayah", "Son ayeti", "ruku last 1";
    "ruku" "surahs" "n" "" explore::unit_surahs, "The surahs in it", "İçindeki sureler", "ruku surahs 1";
    "ruku" "top" "n" "limit min" explore::unit_top, "Its most frequent words", "En sık kelimeleri", "ruku top 1";
    "ruku" "longest" "" "limit" explore::unit_longest, "The longest ones", "En uzunları", "ruku longest";
    "ruku" "shortest" "" "limit" explore::unit_shortest, "The shortest ones", "En kısaları", "ruku shortest";
    "ruku" "compare" "numbers..." "" explore::unit_compare, "Side by side", "Yan yana", "ruku compare 1, 2";
    "sajda" "list" "" "" read::sajda_list, "The 15 places", "15 yer", "sajda list";
    "sajda" "show" "n?" "meal" read::sajda_show, "Read them", "Secde ayetlerini oku", "sajda show 1";
    "sajda" "next" "ref..." "meal" read::sajda_next, "The next one from an ayah on", "Bir ayetten sonraki ilk secde ayeti", "sajda next 20:1";
    "sajda" "in" "ref..." "meal" read::sajda_in, "Those within a passage", "Bir bölümün içindekiler", "sajda in 22";
    "sajda" "previous" "ref..." "meal" explore::sajda_prev, "The one before an ayah", "Bir ayetten önceki secde ayeti", "sajda previous 20:1";
    "sajda" "random" "" "seed meal" explore::sajda_random, "One of them", "İçlerinden biri", "sajda random";
    "sajda" "schools" "" "" explore::sajda_schools, "Which school counts which", "Hangi mezhep hangisini sayar", "sajda schools";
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
    "search" "without" "query..." "not meal limit in notes" seek::search_without, "With one word, without another", "Bir kelime geçsin, öteki geçmesin", "search without sabır --not namaz --meal tr";
    "search" "fuzzy" "query..." "meal limit in notes" seek::search_fuzzy, "Forgives spelling slips", "Yazım hatasını hoş görür", "search fuzzy merhmet --meal tr";
    "search" "regex" "query..." "meal limit in notes" seek::search_regex, "By pattern", "Kalıpla", "search regex 'n[iı]met(in|e)' --meal tr";
    "search" "refs" "query..." "meal in" seek::search_refs, "Only the references", "Yalnız ayet yerleri", "search refs zeytin --meal tr";
    "search" "first" "query..." "meal in notes" seek::search_first, "The first place", "İlk geçtiği yer", "search first sabır --meal tr";
    "search" "last" "query..." "meal in notes" seek::search_last, "The last place", "Son geçtiği yer", "search last sabır --meal tr";
    "search" "random" "query..." "meal in seed notes" seek::search_random, "One result by chance", "Rastgele bir sonuç", "search random rahmet --meal tr";
    "search" "juz" "query..." "meal in" seek::search_juz, "Juz by juz", "Cüz cüz", "search juz musa --meal tr";
    "search" "pages" "query..." "meal in" seek::search_pages, "Page by page", "Sayfa sayfa", "search pages zekeriya --meal tr";
    "search" "places" "query..." "meal in" seek::search_places, "Mecca and Medina", "Mekke ve Medine", "search places cihad --meal tr";
    "search" "timeline" "query..." "meal in" seek::search_timeline, "In the order of revelation", "İniş sırasına göre", "search timeline namaz --meal tr";
    "search" "compare" "query..." "meal in" seek::search_compare, "Several words side by side", "Birkaç kelime yan yana", "search compare 'cennet, cehennem' --meal tr";
    "search" "together" "query..." "meal in min limit" seek::search_together, "Words that come with it", "Onunla birlikte geçen kelimeler", "search together yetim --meal tr";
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
    "word" "first" "word..." "in meal" seek::word_first, "Its first place", "İlk geçtiği yer", "word first رمضان";
    "word" "last" "word..." "in meal" seek::word_last, "Its last place", "Son geçtiği yer", "word last الجَنّة";
    "word" "starts" "letters..." "in limit" seek::word_starts, "Words that begin this way", "Böyle başlayan kelimeler", "word starts است";
    "word" "ends" "letters..." "in limit" seek::word_ends, "Words that end this way", "Böyle biten kelimeler", "word ends ون";
    "word" "contains" "letters..." "in limit" seek::word_contains, "Words with these letters in a row", "İçinde bu harfler yan yana geçenler", "word contains رحم";
    "word" "length" "n" "in limit" seek::word_length, "Words of so many letters", "Şu kadar harfli kelimeler", "word length 10";
    "word" "family" "word..." "in limit" seek::word_family, "Words with the same consonants", "Aynı sessiz harfleri taşıyanlar", "word family رحمة";
    "word" "spellings" "word..." "in limit" seek::word_spellings, "The ways it is written and voiced", "Yazılış ve okunuş biçimleri", "word spellings كتاب";
    "word" "anagrams" "word?..." "in limit" seek::word_anagrams, "Words made of the same letters", "Aynı harflerden kurulanlar", "word anagrams";
    "word" "compare" "words..." "in" seek::word_compare, "Several words side by side", "Birkaç kelime yan yana", "word compare 'الدنيا, الآخرة'";
    "word" "juz" "word..." "in" seek::word_juz, "Juz by juz", "Cüz cüz", "word juz موسى";
    "word" "pages" "word..." "in" seek::word_pages, "Page by page", "Sayfa sayfa", "word pages يوسف";
    "word" "timeline" "word..." "in" seek::word_timeline, "In the order of revelation", "İniş sırasına göre", "word timeline الصلاة";
    "word" "density" "word..." "in limit" seek::word_density, "Where it is most at home", "En yoğun geçtiği sureler", "word density الرحمن";
    "word" "pairs" "" "in limit" seek::word_pairs, "Two words that keep together", "Birlikte gezen ikililer", "word pairs --in 2";
    "word" "phrases" "" "n in limit" seek::word_phrases, "Longer phrases that come back", "Tekrar eden uzun ifadeler", "word phrases --n 6";
    "word" "unique" "ref..." "limit" seek::word_unique, "Words found only in a passage", "Yalnız bu bölümde geçenler", "word unique yasin";
    "word" "index" "ref..." "limit" seek::word_index, "Every word with its places", "Her kelime, geçtiği yerlerle", "word index 112";
    "word" "random" "" "in seed" seek::word_random, "A random word", "Rastgele bir kelime", "word random";
    "root" "info" "root..." "in" roots::info, "How often, where, which words", "Kaç kez, nerede, hangi kelimeler", "root رحم";
    "root" "show" "root..." "meal in limit" roots::show, "Read the ayahs, the words marked", "Ayetleri oku, kelimeler işaretli", "root show رحم --in 1";
    "root" "where" "root..." "in limit" roots::wherever, "Every place", "Geçtiği her yer", "root where صبر --limit 20";
    "root" "lemmas" "root..." "in limit" roots::lemmas, "Its dictionary forms", "Sözlük biçimleri", "root lemmas علم";
    "root" "forms" "root..." "in limit" roots::forms, "Every way it is written", "Yazıldığı bütün biçimler", "root forms علم --limit 20";
    "root" "verbs" "root..." "in" roots::verbs, "Verb forms I to X, and tenses", "Fiil bâbları (I-X) ve zamanlar", "root verbs علم";
    "root" "surahs" "root..." "in" roots::surahs, "Surah by surah", "Sure sure", "root surahs رحم";
    "root" "of" "ref..." "" roots::of, "The root of every word in a passage", "Bir bölümdeki her kelimenin kökü", "root of 1";
    "root" "list" "" "in limit" roots::list, "The most frequent roots", "En sık kökler", "root list --in 18";
    "root" "with" "letters..." "in limit" roots::with, "Roots with these letters; a dot is any letter", "Bu harfleri taşıyan kökler; nokta her harfin yerini tutar", "root with ر.م";
    "root" "once" "" "in limit" roots::once, "Roots that occur a single time", "Yalnız bir kez geçen kökler", "root once";
    "root" "together" "roots..." "meal in limit" roots::together, "Ayahs with both roots", "İki kökün birlikte geçtiği ayetler", "root together صبر, صلو";
    "root" "compare" "roots..." "in" roots::compare, "Several roots side by side", "Birkaç kök yan yana", "root compare رحم, غفر";
    "root" "shared" "ref..." "limit" roots::shared, "Roots two passages share", "İki bölümün ortak kökleri", "root shared 93, 94";
    "root" "random" "" "in seed" roots::random, "A random root", "Rastgele bir kök", "root random";
    "root" "get" "" "" roots::get, "Fetch the roots, once (6 MB)", "Kökleri bir kez indir (6 MB)", "root get";
    "root" "remove" "" "" roots::remove, "Remove them again", "Yeniden kaldır", "root remove";
    "grammar" "of" "ref..." "" grammar::of, "Every part of every word", "Her kelimenin her parçası", "grammar of 1:5";
    "grammar" "kinds" "" "in" grammar::kinds, "All terms, and how often they occur", "Bütün terimler, kaç kez geçtikleri", "grammar kinds --in 1";
    "grammar" "find" "kinds..." "meal in limit" grammar::find, "Ayahs with words of a kind", "O türden kelime geçen ayetler", "grammar find 'command plural' --in 2 --limit 3";
    "grammar" "words" "kinds..." "in limit" grammar::words, "Which words are of a kind", "O türden kelimeler", "grammar words 'verb passive' --limit 10";
    "grammar" "surahs" "kinds..." "in" grammar::surahs, "A kind, surah by surah", "Bir tür, sure sure", "grammar surahs command";
    "grammar" "stats" "ref?..." "" grammar::stats, "Nouns, verbs, tenses, persons in a passage", "Bir bölümde isim, fiil, zaman, şahıs", "grammar stats yasin";
    "grammar" "conjugate" "verb..." "in" grammar::conjugate, "The forms of a verb that occur", "Bir fiilin geçen çekimleri", "grammar conjugate علم";
    "grammar" "random" "" "in seed" grammar::random, "A random word, explained", "Rastgele bir kelime, açıklamalı", "grammar random";
    "grammar" "get" "" "" grammar::get, "Fetch the grammar, once (6 MB)", "Dilbilgisi verisini bir kez indir (6 MB)", "grammar get";
    "grammar" "remove" "" "" grammar::remove, "Remove it again", "Yeniden kaldır", "grammar remove";
    "letter" "info" "letter" "in" find::letter_info, "How often a letter occurs", "Bir harf kaç kez geçer", "letter ق --in 50";
    "letter" "list" "" "in" find::letter_list, "All letters by frequency", "Sıklığa göre bütün harfler", "letter list --in 36";
    "letter" "surahs" "letter" "" find::letter_surahs, "Surah by surah", "Sure sure", "letter surahs ن";
    "letter" "missing" "ref..." "" find::letter_missing, "Letters a passage does not use", "Bir bölümde geçmeyen harfler", "letter missing 1";
    "letter" "all" "" "in meal" find::letter_all, "Ayahs with all 28 letters", "28 harfin hepsini taşıyan ayetler", "letter all";
    "letter" "names" "" "" count::letter_names, "The alphabet: names, sun letters, values", "Alfabe: adlar, şemsî harfler, değerler", "letter names";
    "letter" "words" "letter" "in limit" count::letter_words, "Words that use it", "Onu taşıyan kelimeler", "letter words ظ";
    "letter" "compare" "letters..." "in" count::letter_compare, "Several letters side by side", "Birkaç harf yan yana", "letter compare صضطظ";
    "letter" "starts" "" "in" count::letter_starts, "Letters ayahs begin with", "Ayetlerin başladığı harfler", "letter starts";
    "letter" "ends" "" "in" count::letter_ends, "Letters ayahs end with", "Ayetlerin bittiği harfler", "letter ends --in 54";
    "letter" "without" "letter" "in limit meal" count::letter_without, "Long ayahs that never use it", "Onu hiç taşımayan uzun ayetler", "letter without ا";
    "letter" "pairs" "" "in limit" count::letter_pairs, "Letters that stand together", "Yan yana gelen harfler", "letter pairs";
    "letter" "juz" "letter" "" count::letter_juz, "Juz by juz", "Cüz cüz", "letter juz ض";
    "sign" "list" "" "in" count::sign_list, "All signs by frequency", "Sıklığa göre bütün işaretler", "sign list --in 1";
    "sign" "info" "sign..." "in" count::sign_info, "How often one occurs", "Biri kaç kez geçer", "sign info şedde";
    "sign" "find" "sign..." "in limit" count::sign_find, "Where it stands", "Nerelerde durur", "sign find iki üstün --in 78";
    "sign" "surahs" "sign..." "" count::sign_surahs, "Surah by surah", "Sure sure", "sign surahs fatha";
    "abjad" "of" "text..." "" count::abjad_of, "Value of a word or text", "Bir kelimenin ya da metnin değeri", "abjad of 'بسم الله الرحمن الرحيم'";
    "abjad" "ayah" "ref..." "" count::abjad_ayah, "Value of ayahs", "Ayetlerin değeri", "abjad ayah 112";
    "abjad" "surahs" "" "" count::abjad_surahs, "Value of every surah", "Her surenin değeri", "abjad surahs";
    "abjad" "find" "n" "in limit" count::abjad_find, "Words with this value", "Değeri bu olan kelimeler", "abjad find 66";
    "abjad" "ayahs" "n" "in limit meal" count::abjad_ayahs, "Ayahs with this value", "Değeri bu olan ayetler", "abjad ayahs 786";
    "abjad" "table" "" "" count::abjad_table, "Letters and values", "Harfler ve değerleri", "abjad table";
    "name" "list" "" "kind" names::list, "All names, how often and where first", "Bütün adlar, kaç kez ve ilk nerede", "name list --kind prophet";
    "name" "kinds" "" "" names::kinds, "The kinds of names", "Ad türleri", "name kinds";
    "name" "info" "name..." "" names::info, "About one name", "Bir ad hakkında", "name info musa";
    "name" "show" "name..." "meal limit" names::show, "Read the ayahs that name it", "Adın geçtiği ayetleri oku", "name show zülkarneyn";
    "name" "where" "name..." "limit" names::places_of, "Every place", "Geçtiği her yer", "name where meryem";
    "name" "surahs" "name..." "" names::surahs, "Surah by surah", "Sure sure", "name surahs ibrahim";
    "name" "in" "ref..." "" names::within, "The names in a passage", "Bir bölümde geçen adlar", "name in 19";
    "name" "together" "names..." "meal limit" names::together, "Ayahs that name them both", "İkisinin birlikte geçtiği ayetler", "name together musa, harun";
    "name" "compare" "names..." "" names::compare, "Several names side by side", "Birkaç ad yan yana", "name compare musa, isa, ibrahim";
    "name" "random" "" "kind seed" names::random, "A random name", "Rastgele bir ad", "name random";
    "meal" "list" "" "language" read::meal_list, "All translations", "Bütün mealler", "meal list --language tr";
    "meal" "languages" "" "" read::meal_languages, "By language", "Dillere göre", "meal languages";
    "meal" "info" "id" "" read::meal_info, "Publisher, version, source", "Yayıncı, sürüm, kaynak", "meal info tr-ozek";
    "meal" "show" "ref..." "meal notes" read::meal_show, "The translation without the Arabic", "Arapçasız, yalnız meal", "meal show 93 --meal tr";
    "meal" "compare" "ref..." "meal notes" read::meal_show, "Translations one under the other", "Mealler alt alta", "meal compare 1:5 --meal tr,en";
    "meal" "available" "" "language" act::meal_available, "Translations you can fetch", "İndirilebilen mealler", "meal available --language de";
    "meal" "get" "id" "" act::meal_get, "Fetch one, once", "Birini bir kez indir", "meal get de-rwwad";
    "meal" "add" "id text..." "language label" act::meal_add, "Bring your own: qn meal add my - < file", "Kendininkini ekle: qn meal add benim - < dosya", "meal add my-own - --language tr";
    "meal" "own" "" "" act::meal_own, "Those you fetched or brought", "İndirdiklerin ve eklediklerin", "meal own";
    "meal" "remove" "id" "" act::meal_remove, "Remove one of those", "Onlardan birini kaldır", "meal remove my-own";
    "meal" "diff" "ref..." "meal" explore::meal_diff, "Two translations, differences marked", "İki meal, farkları işaretli", "meal diff 103 --meal en-rwwad,en-saheeh";
    "meal" "stats" "" "meal in" explore::meal_stats, "Words, length, notes", "Kelime, uzunluk, dipnot", "meal stats --meal tr";
    "meal" "top" "" "meal in min limit" explore::meal_top, "Its most frequent words", "En sık kelimeleri", "meal top --meal tr";
    "meal" "longest" "" "meal in limit" explore::meal_longest, "Where it needs most words", "En uzun anlattığı ayetler", "meal longest --meal tr";
    "meal" "shortest" "" "meal in limit" explore::meal_shortest, "Where it needs fewest", "En kısa anlattığı ayetler", "meal shortest --meal tr";
    "meal" "random" "" "meal in seed" explore::meal_random, "A random ayah in translation", "Rastgele bir ayetin meali", "meal random";
    "tafsir" "show" "ref..." "tafsir" tafsir::show, "What a commentary says", "Tefsir ne diyor", "tafsir 112 --tafsir jalalayn";
    "tafsir" "brief" "ref..." "tafsir n" tafsir::brief, "Only the beginnings, for several at once", "Yalnız başları, birkaçı bir arada", "tafsir brief 112:1 --tafsir jalalayn --n 20";
    "tafsir" "lengths" "ref..." "tafsir" tafsir::lengths, "How much each says", "Hangisi ne kadar yazmış", "tafsir lengths 112 --tafsir jalalayn";
    "tafsir" "cite" "ref..." "tafsir n" tafsir::cite, "A quotation with its source", "Kaynağıyla alıntı", "tafsir cite 112:1";
    "tafsir" "search" "query..." "tafsir in limit" tafsir::search, "Search those that are here", "İndirilenlerde ara", "tafsir search الصمد --in 112";
    "tafsir" "random" "" "tafsir in seed" tafsir::random, "A random remark", "Rastgele bir açıklama", "tafsir random --in 112";
    "tafsir" "list" "" "" tafsir::list, "All 34, with their authors", "34 tefsirin hepsi", "tafsir list";
    "tafsir" "info" "id" "" tafsir::info, "Author, year, surahs, source", "Müellif, yıl, sureler, kaynak", "tafsir info tabari";
    "tafsir" "own" "" "" tafsir::own, "What is here", "Buradakiler", "tafsir own";
    "tafsir" "get" "id ref?..." "" tafsir::get, "Fetch a whole one, or some surahs", "Tamamını ya da birkaç sureyi indir", "tafsir get jalalayn 112";
    "tafsir" "remove" "id" "" tafsir::remove, "Remove one", "Birini kaldır", "tafsir remove jalalayn";
    "reading" "list" "" "" readings::list, "All readings, and which are here", "Bütün kıraatler, hangileri burada", "reading list";
    "reading" "get" "id" "" readings::get, "Fetch one, once", "Birini bir kez indir", "reading get warsh";
    "reading" "show" "ref..." "reading" readings::show, "Read in another reading", "Başka bir kıraatte oku", "reading show 1 --reading warsh";
    "reading" "compare" "ref..." "reading" readings::compare, "Under the text of Hafs", "Hafs metninin altında", "reading compare 1:4 --reading warsh";
    "reading" "diff" "ref..." "reading limit" readings::diff, "Words written with other letters", "Başka harflerle yazılan kelimeler", "reading diff 1 --reading warsh";
    "reading" "stats" "" "reading" readings::stats, "How many such places", "Böyle kaç yer var", "reading stats --reading warsh";
    "reading" "numbers" "" "reading" readings::numbers, "Surahs whose ayahs are counted differently", "Ayetleri farklı sayılan sureler", "reading numbers --reading warsh";
    "reading" "number" "ref..." "reading" readings::place, "The number of an ayah in the other mushafs", "Bir ayetin öbür mushaflardaki numarası", "reading number 2:255 --reading warsh";
    "reading" "search" "query..." "reading in limit" readings::search, "Search its Arabic text", "Arapça metninde ara", "reading search ملك --reading warsh";
    "reading" "info" "id" "" readings::info, "Source, version, ayahs", "Kaynak, sürüm, ayet sayısı", "reading info warsh";
    "reading" "remove" "id" "" readings::remove, "Remove one", "Birini kaldır", "reading remove warsh";
    "tajweed" "show" "ref..." "" plan::tajweed_show, "The text in colours", "Renkli metin", "tajweed 112";
    "tajweed" "list" "ref..." "" plan::tajweed_list, "Every rule, word by word", "Her kural, kelime kelime", "tajweed list 1:7";
    "tajweed" "rules" "" "" plan::tajweed_rules, "The 18 rules", "18 kural", "tajweed rules";
    "tajweed" "rule" "rule..." "" plan::tajweed_rule, "One rule with examples", "Bir kural, örnekleriyle", "tajweed rule iqlab";
    "tajweed" "find" "rule..." "in limit" plan::tajweed_find, "Where a rule occurs", "Bir kural nerelerde geçer", "tajweed find iqlab --in 2";
    "tajweed" "stats" "" "in" plan::tajweed_stats, "How often each rule occurs", "Her kural kaç kez geçer", "tajweed stats --in 36";
    "tajweed" "count" "ref..." "" count::tajweed_count, "The rules in a passage, counted", "Bir bölümdeki kurallar, sayılı", "tajweed count 67";
    "tajweed" "compare" "ref..." "" count::tajweed_compare, "Passages side by side", "Bölümler yan yana", "tajweed compare 36, 67";
    "tajweed" "at" "at..." "" count::tajweed_at, "The rules on one word", "Bir kelimedeki kurallar", "tajweed at 1:7:9";
    "tajweed" "densest" "" "in limit" count::tajweed_densest, "Ayahs with the most marks", "En çok işaret taşıyan ayetler", "tajweed densest --in 30";
    "tajweed" "surahs" "rule..." "" count::tajweed_surahs, "One rule, surah by surah", "Bir kural, sure sure", "tajweed surahs iqlab";
    "tajweed" "juz" "rule..." "" count::tajweed_juz, "One rule, juz by juz", "Bir kural, cüz cüz", "tajweed juz iqlab";
    "tajweed" "words" "rule..." "in limit" count::tajweed_words, "Words it falls on most", "En çok geldiği kelimeler", "tajweed words iqlab";
    "tajweed" "without" "rule..." "in limit meal" count::tajweed_without, "Long ayahs free of it", "Onu taşımayan uzun ayetler", "tajweed without qalqalah --in 2";
    "stats" "quran" "" "" plan::stats_quran, "The whole Qur'an", "Kur'an'ın tamamı", "stats";
    "stats" "of" "ref..." "" plan::stats_of, "One passage", "Bir bölüm", "stats of juz 30";
    "stats" "compare" "ref..." "" plan::stats_compare, "Passages side by side", "Bölümler yan yana", "stats compare 2, 3, juz 30";
    "stats" "surahs" "" "" plan::stats_surahs, "All surahs", "Bütün sureler", "stats surahs";
    "stats" "juz" "" "" plan::stats_juz, "All juz", "Bütün cüzler", "stats juz";
    "stats" "places" "" "" plan::stats_places, "Mecca and Medina", "Mekke ve Medine", "stats places";
    "stats" "lengths" "" "in" plan::stats_lengths, "Ayahs by length", "Uzunluğa göre ayetler", "stats lengths";
    "stats" "hizb" "" "" count::stats_unit, "All hizbs", "Bütün hizbler", "stats hizb";
    "stats" "quarter" "" "" count::stats_unit, "All quarters", "Bütün çeyrekler", "stats quarter";
    "stats" "page" "" "" count::stats_unit, "All pages", "Bütün sayfalar", "stats page";
    "stats" "manzil" "" "" count::stats_unit, "All manzils", "Bütün menziller", "stats manzil";
    "stats" "ruku" "" "" count::stats_unit, "All rukus", "Bütün rükûlar", "stats ruku";
    "stats" "words" "" "in" count::stats_words, "Words by length", "Uzunluğa göre kelimeler", "stats words";
    "stats" "records" "" "" count::stats_records, "Longest, shortest, most frequent", "En uzun, en kısa, en sık", "stats records";
    "stats" "growth" "" "" count::stats_growth, "New words in every juz", "Her cüzde ilk kez geçen kelimeler", "stats growth";
    "stats" "coverage" "" "in" count::stats_coverage, "How far the frequent words carry you", "Sık kelimeler metnin ne kadarını tanıtır", "stats coverage";
    "chart" "surahs" "" "" count::chart_surahs, "Length of the surahs", "Surelerin uzunluğu", "chart surahs";
    "chart" "order" "" "" count::chart_order, "Ayahs in the order of revelation", "İniş sırasına göre ayet sayısı", "chart order";
    "chart" "juz" "" "" count::chart_juz, "Ayahs in every juz", "Her cüzün ayet sayısı", "chart juz";
    "chart" "places" "" "" count::chart_places, "Mecca and Medina", "Mekke ve Medine", "chart places";
    "chart" "lengths" "" "in" count::chart_lengths, "Ayahs by length", "Uzunluğa göre ayetler", "chart lengths --in 26";
    "chart" "letters" "" "in" count::chart_letters, "Letters", "Harfler", "chart letters";
    "chart" "signs" "" "in" count::chart_signs, "Vowel signs", "Harekeler", "chart signs";
    "chart" "tajweed" "" "in" count::chart_tajweed, "Tajweed rules", "Tecvid kuralları", "chart tajweed";
    "chart" "word" "word..." "in" count::chart_word, "A word over the surahs", "Bir kelimenin surelere dağılımı", "chart word الرحمن";
    "chart" "search" "query..." "meal in" count::chart_search, "A search over the surahs", "Bir aramanın surelere dağılımı", "chart search sabır --meal tr";
    "chart" "root" "root..." "in" count::chart_root, "A root over the surahs", "Bir kökün surelere dağılımı", "chart root رحم";
    "chart" "name" "name..." "" count::chart_name, "A name over the surahs", "Bir adın surelere dağılımı", "chart name musa";
    "text" "find" "quote..." "limit" find::text_find, "Which ayah is this?", "Bu hangi ayet?", "text find 'ان مع العسر يسرا'";
    "text" "verify" "ref quote..." "" find::text_verify, "Check a quotation against the ayah", "Alıntıyı ayetle karşılaştır", "text verify 94:6 'ان مع العسر يسرا'";
    "text" "strip" "text..." "" tools::text_strip, "Remove vowel marks", "Harekeleri kaldır", "text strip 'بِسْمِ ٱللَّهِ'";
    "text" "fold" "text..." "" tools::text_fold, "The form used for searching", "Aramada kullanılan biçim", "text fold 'Âl-i İmrân'";
    "text" "digits" "text..." "" tools::text_digits, "2:255 to ٢:٢٥٥ and back", "2:255 ile ٢:٢٥٥ arasında çevir", "text digits 2:255";
    "text" "marks" "text..." "" tools::text_marks, "Every sign with its Unicode number", "Her işaret, Unicode numarasıyla", "text marks 'ٱللَّهِ'";
    "text" "checksum" "" "" tools::text_checksum, "Prove that the text is unaltered", "Metnin değişmediğini kanıtla", "text checksum";
    "text" "scan" "text..." "min" quote::scan, "Check every quotation in an article: qn text scan - < file", "Bir yazıdaki bütün alıntıları denetle: qn text scan - < dosya", "text scan 'قال تعالى: إن مع العسر يسرا'";
    "text" "refs" "text..." "" quote::references, "References written in a text", "Bir metinde geçen ayet yerleri", "text refs 'Bakara 255 ve Nisâ 4/59'";
    "text" "arabic" "text..." "" quote::arabic, "Only the Arabic of a text", "Metnin yalnız Arapçası", "text arabic 'dedi ki: الحمد لله'";
    "text" "count" "text..." "" quote::count, "Words, letters, marks", "Kelime, harf, hareke", "text count 'بِسْمِ ٱللَّهِ'";
    "text" "words" "text..." "limit" quote::words, "Its words by frequency", "Sıklığa göre kelimeleri", "text words 'bir bir daha iki'";
    "text" "diff" "text..." "" quote::diff, "Two texts word by word: a / b", "İki metin, kelime kelime: a / b", "text diff 'قل هو الله أحد / قل الله أحد'";
    "text" "normalize" "text..." "" quote::normalize, "One spelling, single spaces", "Tek yazım, tek boşluk", "text normalize 'الحـــمد  لله'";
    "text" "buckwalter" "text..." "" quote::to_buckwalter, "Arabic to Buckwalter letters", "Arapçadan Buckwalter harflerine", "text buckwalter 'بسم الله'";
    "text" "from-buckwalter" "text..." "" quote::from_buckwalter, "Buckwalter letters to Arabic", "Buckwalter harflerinden Arapçaya", "text from-buckwalter 'bsm Allh'";
    "text" "nfc" "text..." "" quote::nfc, "Unicode NFC", "Unicode NFC", "text nfc 'بِسْمِ'";
    "text" "nfd" "text..." "" quote::nfd, "Unicode NFD", "Unicode NFD", "text nfd 'أ'";
    "ref" "parse" "ref..." "" tools::ref_parse, "What a reference means", "Bir yer yazımı ne anlama gelir", "ref 'yasin 1-12, juz 30'";
    "ref" "expand" "ref..." "" tools::ref_expand, "Every ayah in it", "İçindeki her ayet", "ref expand 112";
    "ref" "id" "ref..." "" tools::ref_id, "Its number from 1 to 6236", "1 ile 6236 arasındaki numarası", "ref id 2:255";
    "ref" "from-id" "id" "" tools::ref_from_id, "The ayah with this number", "Bu numaradaki ayet", "ref from-id 262";
    "ref" "distance" "ref..." "" tools::ref_distance, "How far apart two ayahs are", "İki ayet arası ne kadar", "ref distance 2:255, 3:18";
    "ref" "link" "ref..." "" tools::ref_link, "Links to websites", "Sitelerdeki bağlantıları", "ref link 2:255";
    "ref" "random" "" "in seed" tools::ref_random, "A random reference", "Rastgele bir yer", "ref random";
    "ref" "next" "ref..." "n" explore::ref_next, "So many ayahs on", "Şu kadar ayet sonrası", "ref next 2:286";
    "ref" "previous" "ref..." "n" explore::ref_prev, "So many ayahs back", "Şu kadar ayet öncesi", "ref previous 3:1";
    "ref" "merge" "ref..." "" explore::ref_merge, "In order, overlaps joined", "Sıraya koy, çakışanları birleştir", "ref merge 2:5-9, 2:1-6, 1";
    "ref" "invert" "ref..." "" explore::ref_invert, "Everything else", "Geri kalan her yer", "ref invert juz 1-29";
    "ref" "common" "ref..." "" explore::ref_common, "What two passages share: a / b", "İki bölümün ortak yeri: a / b", "ref common 'juz 1 / 2'";
    "ref" "minus" "ref..." "" explore::ref_minus, "The first without the second: a / b", "İlkinden ikinciyi çıkar: a / b", "ref minus '2 / juz 1'";
    "ref" "contains" "ref..." "" explore::ref_contains, "Does the first hold the second: a / b", "İlki ikinciyi içerir mi: a / b", "ref contains 'juz 3 / 2:255'";
    "ref" "count" "ref..." "" explore::ref_count, "Ayahs, words, letters, pages", "Ayet, kelime, harf, sayfa", "ref count yasin, mulk";
    "ref" "split" "parts ref..." "" explore::ref_split, "Into equal portions", "Eşit paylara böl", "ref split 7 bakara";
    "ref" "format" "ref..." "" explore::ref_format, "The ways to write it", "Yazılış biçimleri", "ref format 2:255-257";
    "ref" "surahs" "ref..." "" explore::ref_surahs, "The surahs it touches", "Dokunduğu sureler", "ref surahs juz 30";
    "ref" "where" "ref..." "" explore::ref_where, "Its juz, pages, rukus", "Cüzleri, sayfaları, rükûları", "ref where 2:140-3:20";
    "ref" "sample" "" "n in seed" explore::ref_sample, "Several at random", "Rastgele birkaç yer", "ref sample --n 5";
    "ref" "open" "ref..." "site" act::ref_open, "Open it in the browser", "Tarayıcıda aç", "ref open 2:255";
    "khatm" "plan" "" "days start from" plan::khatm_plan, "Page by page, day by day", "Sayfa sayfa, gün gün", "khatm plan --days 30 --start 2027-02-08";
    "khatm" "day" "day" "days start from meal" plan::khatm_day, "Read the portion of a day", "Bir günün payını oku", "khatm day 5 --days 30";
    "khatm" "progress" "ref..." "" plan::khatm_progress, "How much is read, how much is left", "Ne kadarı okundu, ne kadarı kaldı", "khatm progress 18:110";
    "khatm" "pace" "pages" "start from" plan::khatm_pace, "When it ends at so many pages a day", "Günde şu kadar sayfayla ne zaman biter", "khatm pace 5";
    "khatm" "group" "people..." "" plan::khatm_group, "Share the 30 juz among people", "30 cüzü kişilere dağıt", "khatm group 'Ayşe, Ali, Zeynep'";
    "khatm" "week" "" "start" act::khatm_week, "In seven days, by manzil", "Yedi günde, menzil menzil", "khatm week";
    "khatm" "prayers" "" "days start" act::khatm_prayers, "Five portions a day", "Günde beş pay, her namazdan sonra", "khatm prayers --days 30";
    "khatm" "ramadan" "" "year" act::khatm_ramadan, "Through the next Ramadan", "Gelecek Ramazan boyunca", "khatm ramadan";
    "khatm" "calendar" "" "days start from" act::khatm_calendar, "For your calendar: --out khatm.ics", "Takvimin için: --out hatim.ics", "khatm calendar --days 30";
    "khatm" "start" "" "days start from yes" own::khatm_start, "Begin one and let qn keep it", "Başlat, takibini qn yapsın", "khatm start --days 30 --yes";
    "khatm" "status" "" "" own::khatm_status, "How it stands", "Ne durumda", "khatm status";
    "khatm" "today" "" "meal" own::khatm_today, "Read today's portion", "Bugünün payını oku", "khatm today";
    "khatm" "done" "ref?..." "" own::khatm_done, "Today is read, or up to an ayah", "Bugün okundu, ya da bir ayete kadar", "khatm done 2:141";
    "khatm" "history" "" "" own::khatm_history, "Finished ones", "Bitenler", "khatm history";
    "khatm" "cancel" "" "yes" own::khatm_cancel, "Drop it", "Bırak", "khatm cancel --yes";
    "hifz" "blanks" "ref..." "percent seed" plan::hifz_blanks, "Hide some words", "Bazı kelimeleri gizle", "hifz blanks 67:1-5 --percent 40";
    "hifz" "initials" "ref..." "" plan::hifz_initials, "First letters only", "Yalnız ilk harfler", "hifz initials 112";
    "hifz" "openings" "ref..." "n" plan::hifz_openings, "How each ayah begins", "Her ayetin başı", "hifz openings 78:1-10";
    "hifz" "steps" "ref..." "times" plan::hifz_steps, "Learn, join, repeat", "Öğren, ekle, tekrarla", "hifz steps 112";
    "hifz" "plan" "ref..." "ayahs start" plan::hifz_plan, "New ayahs and repetitions by day", "Güne göre yeni ayet ve tekrar", "hifz plan 67 --ayahs 3";
    "hifz" "add" "ref..." "ayahs" own::hifz_add, "Memorise it, repeated on time", "Ezberle, zamanı gelince tekrar et", "hifz add mülk --ayahs 5";
    "hifz" "due" "" "" own::hifz_due, "What is due today", "Bugün tekrar edilecekler", "hifz due";
    "hifz" "review" "" "" session::hifz_review, "Go through it, one by one", "Tek tek tekrar et", "hifz review";
    "hifz" "list" "" "" own::hifz_list, "Everything you memorise", "Ezberlediklerin", "hifz list";
    "hifz" "grade" "n" "grade" own::hifz_grade, "Grade one yourself", "Birine kendin not ver", "hifz grade 1 --grade good";
    "hifz" "remove" "n" "" own::hifz_remove, "Take one out", "Birini çıkar", "hifz remove 1";
    "hifz" "stats" "" "" own::hifz_stats, "Levels and slips", "Düzeyler ve yanılmalar", "hifz stats";
    "hifz" "forecast" "" "days" own::hifz_forecast, "What the coming days bring", "Önündeki günlerin tekrarı", "hifz forecast";
    "hifz" "joins" "ref..." "n" act::hifz_joins, "The end of one ayah with the start of the next", "Bir ayetin sonu, ötekinin başı", "hifz joins 67:1-6";
    "hifz" "endings" "ref..." "n" act::hifz_endings, "How each ayah ends", "Her ayetin sonu", "hifz endings 78:1-10";
    "hifz" "shuffle" "ref..." "seed answer" act::hifz_shuffle, "Put the ayahs in order", "Ayetleri sıraya koy", "hifz shuffle 91:1-6";
    "hifz" "cards" "ref..." "" act::hifz_cards, "Front and back: an ayah and the next", "Ön ve arka yüz: ayet ve ardındaki", "hifz cards 91";
    "ask" "find" "query..." "meal limit" ask::ask_find, "Ask in your own words", "Kendi sözünle sor", "ask which surah has no basmala";
    "ask" "day" "" "date answer" ask::ask_day, "The question of the day", "Günün sorusu", "ask day";
    "ask" "random" "" "topic level seed answer" ask::ask_random, "A question by chance", "Rastgele bir soru", "ask random --topic duas";
    "ask" "play" "" "topic level n seed" session::ask_play, "Ten questions with their answers and ayahs", "On soru, cevapları ve ayetleriyle", "ask play --level easy";
    "ask" "review" "" "topic level n seed" session::ask_review, "Those you missed, when they are due", "Bilemediklerin, zamanı gelince", "ask review";
    "ask" "list" "" "topic level limit" ask::ask_list, "Read them with their answers", "Cevaplarıyla oku", "ask list --topic stories";
    "ask" "show" "id" "meal" ask::ask_show, "One of them, with its ayah", "Biri, ayetiyle", "ask show no-basmala";
    "ask" "topics" "" "" ask::ask_topics, "The topics", "Konular", "ask topics";
    "ask" "stats" "" "" ask::ask_stats, "How many you know", "Kaçını biliyorsun", "ask stats";
    "ask" "reset" "" "yes" ask::ask_reset, "Forget how it went", "Kaydı sıfırla", "ask reset --yes";
    "quiz" "next" "" "in seed answer" plan::quiz_next, "Which ayah comes next?", "Hangi ayet gelir?", "quiz next --in \"juz 30\"";
    "quiz" "surah" "" "in seed answer" plan::quiz_surah, "Which surah is it from?", "Hangi sureden?", "quiz surah --in \"juz 30\"";
    "quiz" "missing" "" "in seed answer" plan::quiz_missing, "Which word is missing?", "Hangi kelime eksik?", "quiz missing --in \"juz 30\"";
    "quiz" "meal" "" "in seed answer meal" plan::quiz_meal, "What does it mean?", "Meali hangisi?", "quiz meal --in \"juz 30\"";
    "quiz" "juz" "" "in seed answer" plan::quiz_juz, "Which juz is it in?", "Hangi cüzde?", "quiz juz --in \"juz 30\"";
    "quiz" "play" "" "kind n in seed meal" session::quiz_play, "Ten questions with a score", "On soru, puanlı", "quiz play --n 5";
    "quiz" "previous" "" "in seed answer" act::quiz_previous, "Which ayah comes before?", "Önce hangi ayet gelir?", "quiz previous --in \"juz 30\"";
    "quiz" "tajweed" "" "in seed answer" act::quiz_tajweed, "Which rule is this?", "Bu hangi kural?", "quiz tajweed --in \"juz 30\"";
    "quiz" "page" "" "in seed answer" act::quiz_page, "On which page?", "Hangi sayfada?", "quiz page --in \"juz 30\"";
    "quiz" "place" "" "in seed answer" act::quiz_place, "Mecca or Medina?", "Mekke mi, Medine mi?", "quiz place --in \"juz 30\"";
    "quiz" "count" "" "in seed answer" act::quiz_count, "How many ayahs?", "Kaç ayet?", "quiz count --in \"juz 30\"";
    "quiz" "first" "" "in seed answer" act::quiz_first, "How does it begin?", "Nasıl başlar?", "quiz first --in \"juz 30\"";
    "quiz" "grammar" "" "in seed answer" grammar::quiz, "What is this word?", "Bu kelime nedir?", "quiz grammar --in \"juz 30\"";
    "quiz" "root" "" "in seed answer" roots::quiz, "Which root is it from?", "Hangi kökten?", "quiz root --in \"juz 30\"";
    "quiz" "name" "" "in seed answer" act::quiz_name, "What does the name mean?", "Adı ne demek?", "quiz name --in \"juz 30\"";
    "quiz" "order" "" "in seed answer" act::quiz_order, "Which came first?", "Hangisi önce indi?", "quiz order --in \"juz 30\"";
    "log" "today" "" "" own::log_today, "Today, your goal and streak", "Bugün, hedefin ve serin", "log today";
    "log" "add" "ref..." "date" own::log_add, "Write down what you read", "Okuduğunu yaz", "log add 2:1-20";
    "log" "list" "" "limit" own::log_list, "The entries", "Kayıtlar", "log list";
    "log" "week" "" "" own::log_week, "The last 7 days", "Son 7 gün", "log week";
    "log" "month" "" "" own::log_month, "The last 30 days", "Son 30 gün", "log month";
    "log" "year" "" "" own::log_year, "A year at a glance", "Bir yıl bir bakışta", "log year";
    "log" "streak" "" "" own::log_streak, "Days in a row", "Üst üste günler", "log streak";
    "log" "goal" "ayahs?" "" own::log_goal, "Ayahs a day", "Günlük ayet hedefi", "log goal 20";
    "log" "stats" "" "" own::log_stats, "Everything so far", "Bugüne kadar", "log stats";
    "log" "left" "" "" own::log_left, "What you have not read yet", "Henüz okumadıkların", "log left";
    "log" "undo" "" "" own::log_undo, "Take back the last entry", "Son kaydı geri al", "log undo";
    "log" "clear" "" "yes" own::log_clear, "Delete the log", "Günlüğü sil", "log clear --yes";
    "bookmark" "list" "" "" own::bookmark_list, "All of them", "Hepsi", "bookmark list";
    "bookmark" "add" "ref..." "label" own::bookmark_add, "Add one", "Ekle", "bookmark add 2:255 --label dua";
    "bookmark" "show" "n" "meal" own::bookmark_show, "Read one", "Birini oku", "bookmark show 1";
    "bookmark" "find" "query..." "" own::bookmark_find, "By label or surah", "Etikete ya da sureye göre bul", "bookmark find dua";
    "bookmark" "label" "n text..." "" own::bookmark_label, "Name one", "Birine ad ver", "bookmark label 1 sabah";
    "bookmark" "random" "" "seed meal" own::bookmark_random, "One by chance", "Rastgele biri", "bookmark random";
    "bookmark" "remove" "n" "" own::bookmark_remove, "Remove one", "Birini sil", "bookmark remove 1";
    "bookmark" "clear" "" "yes" own::bookmark_clear, "Remove all", "Hepsini sil", "bookmark clear --yes";
    "note" "list" "" "" own::note_list, "All of them", "Hepsi", "note list";
    "note" "add" "ref text..." "" own::note_add, "Write one", "Yaz", "note add 94:5 'zorlukla beraber kolaylık'";
    "note" "show" "n" "meal" own::note_show, "One, with its ayah", "Biri, ayetiyle", "note show 1";
    "note" "on" "ref..." "" own::note_on, "Those on a passage", "Bir bölümdekiler", "note on 94";
    "note" "find" "query..." "" own::note_find, "Search them", "İçlerinde ara", "note find kolaylık";
    "note" "edit" "n text..." "" own::note_edit, "Change one", "Birini değiştir", "note edit 1 'yeni metin'";
    "note" "export" "" "" own::note_export, "As Markdown", "Markdown olarak", "note export";
    "note" "remove" "n" "" own::note_remove, "Delete one", "Birini sil", "note remove 1";
    "note" "clear" "" "yes" own::note_clear, "Delete all", "Hepsini sil", "note clear --yes";
    "collection" "list" "" "" own::collection_list, "All of them", "Hepsi", "collection list";
    "collection" "add" "name ref..." "" own::collection_add, "Put ayahs in, make it if new", "Ayet koy, yoksa oluştur", "collection add dua 2:201, 3:8";
    "collection" "show" "name" "meal" own::collection_show, "Read one", "Birini oku", "collection show dua";
    "collection" "remove" "name ref..." "" own::collection_remove, "Take ayahs out", "Ayet çıkar", "collection remove dua 3:8";
    "collection" "rename" "name to" "" own::collection_rename, "Give it another name", "Adını değiştir", "collection rename dua dualar";
    "collection" "delete" "name" "" own::collection_delete, "Delete one", "Birini sil", "collection delete dua";
    "audio" "url" "ref..." "reciter" tools::audio_url, "A link for each ayah", "Her ayet için bağlantı", "audio url 112 --reciter husary";
    "audio" "playlist" "ref..." "reciter" tools::audio_playlist, "An M3U playlist", "M3U çalma listesi", "audio playlist 36";
    "audio" "reciters" "query?..." "" tools::audio_reciters, "All reciters", "Bütün okuyucular", "audio reciters husary";
    "audio" "play" "ref..." "reciter times" act::audio_play, "Listen now", "Şimdi dinle", "audio play 112";
    "audio" "repeat" "ref..." "reciter times" act::audio_repeat, "Each ayah several times", "Her ayeti birkaç kez", "audio repeat 112 --times 3";
    "audio" "download" "ref..." "reciter dir" act::audio_download, "Keep the files", "Dosyaları indir", "audio download 112 --dir ses";
    "audio" "open" "ref..." "reciter" act::audio_open, "In the browser", "Tarayıcıda", "audio open 1:1";
    "export" "markdown" "ref..." "meal" tools::export_markdown, "Markdown", "Markdown", "export markdown 112 --meal tr";
    "export" "text" "ref..." "meal" tools::export_text, "Plain lines", "Düz satırlar", "export text 112 --meal tr";
    "export" "json" "ref..." "meal" tools::export_json, "JSON", "JSON", "export json 112 --meal tr";
    "export" "csv" "ref..." "meal" tools::export_csv, "CSV", "CSV", "export csv 112 --meal tr";
    "export" "tsv" "ref..." "meal" tools::export_tsv, "TSV", "TSV", "export tsv 112 --meal tr";
    "export" "html" "ref..." "meal" tools::export_html, "HTML", "HTML", "export html 112 --meal tr";
    "export" "jsonl" "ref..." "meal" act::export_jsonl, "JSON, one ayah to a line", "JSON, her satırda bir ayet", "export jsonl 112 --meal tr";
    "export" "yaml" "ref..." "meal" act::export_yaml, "YAML", "YAML", "export yaml 112 --meal tr";
    "export" "xml" "ref..." "meal" act::export_xml, "XML", "XML", "export xml 112 --meal tr";
    "export" "sql" "ref..." "meal" act::export_sql, "SQL, for SQLite and others", "SQL, SQLite ve başkaları için", "export sql 112 --meal tr";
    "export" "latex" "ref..." "meal" act::export_latex, "LaTeX", "LaTeX", "export latex 112 --meal tr";
    "export" "typst" "ref..." "meal" act::export_typst, "Typst", "Typst", "export typst 112 --meal tr";
    "export" "org" "ref..." "meal" act::export_org, "Org mode", "Org mode", "export org 112 --meal tr";
    "export" "rst" "ref..." "meal" act::export_rst, "reStructuredText", "reStructuredText", "export rst 112 --meal tr";
    "export" "anki" "ref..." "meal" act::export_anki, "Cards for Anki", "Anki kartları", "export anki 112 --meal tr";
    "export" "tajweed" "ref..." "meal" act::export_tajweed, "A web page in tajweed colours", "Tecvid renkli web sayfası", "export tajweed 112 --meal tr";
    "date" "today" "" "date" date::today, "Today in both calendars", "Bugün, iki takvimde", "date today";
    "date" "gregorian" "hijri..." "" date::to_gregorian, "From Hijri", "Hicrîden çevir", "date gregorian 1 Ramazan 1448";
    "date" "ramadan" "" "year" date::ramadan, "The next Ramadan", "Gelecek Ramazan", "date ramadan";
    "date" "special" "" "year" date::special, "Holy nights and feasts", "Kandiller ve bayramlar", "date special --year 1448";
    "date" "month" "" "date" date::month_days, "The days of this Hijri month", "Bu hicrî ayın günleri", "date month";
    "date" "months" "" "year" date::months, "The months of a Hijri year", "Bir hicrî yılın ayları", "date months --year 1448";
    "date" "friday" "" "date" date::friday, "The next Friday", "Gelecek cuma", "date friday";
    "date" "between" "dates..." "" date::between, "Days between two dates", "İki tarih arası", "date between 2027-02-08, 2027-03-09";
    "info" "about" "" "" tools::info_about, "Version and size", "Sürüm ve kapsam", "info";
    "info" "sources" "" "" tools::info_sources, "Where everything comes from", "Her şeyin kaynağı", "info sources";
    "info" "review" "" "kind" tools::info_review, "Every text written by hand here, for a scholar to check", "Burada elle yazılmış bütün metinler, bir hocanın denetlemesi için", "info review --kind tajweed";
    "info" "update" "" "check" tools::info_update, "Bring the newest version; short: qn update", "En yeni sürümü kur; kısası: qn update", "info update --check";
    "info" "commands" "group?" "" tools::info_commands, "Every command", "Bütün komutlar", "info commands search";
    "info" "find" "query..." "" tools::info_find, "Find a command by what it does", "Ne yaptığına göre komut bul", "info find memorise";
    "info" "groups" "" "" tools::info_groups, "The groups of commands", "Komut grupları", "info groups";
    "info" "options" "" "" tools::info_options, "Every option", "Bütün seçenekler", "info options";
    "info" "examples" "group?" "" tools::info_examples, "An example for every command", "Her komuta bir örnek", "info examples khatm";
    "info" "refs" "" "" tools::info_refs, "How to write a place", "Ayet yeri nasıl yazılır", "info refs";
    "info" "tip" "" "seed" tools::info_tip, "Something to try", "Denenecek bir şey", "info tip";
    "info" "doctor" "" "" tools::info_doctor, "Is everything in order?", "Her şey yolunda mı?", "info doctor";
    "info" "man" "" "" tools::info_man, "The manual page", "El kitabı sayfası", "info man";
    "config" "list" "" "" own::config_list, "All settings", "Bütün ayarlar", "config list";
    "config" "get" "key" "" own::config_get, "One setting", "Bir ayar", "config get meal";
    "config" "set" "key value..." "" own::config_set, "Change one: meal, lang, reciter …", "Birini değiştir: meal, lang, reciter …", "config set meal tr-ozek,en";
    "config" "unset" "key" "" own::config_unset, "Back to the beginning", "Başlangıca döndür", "config unset meal";
    "config" "path" "" "" own::config_path, "Where your records are", "Kayıtların nerede", "config path";
    "config" "export" "" "" own::config_export, "Back up everything: --out file", "Hepsini yedekle: --out dosya", "config export";
    "config" "import" "text..." "yes" own::config_import, "Bring it back: qn config import - < file", "Geri yükle: qn config import - < dosya", "config import '{\"v\":1}' --yes";
    "config" "reset" "" "yes" own::config_reset, "Forget the settings", "Ayarları unut", "config reset --yes";
    "alias" "list" "" "" own::alias_list, "All of them", "Hepsi", "alias list";
    "alias" "add" "name line..." "" own::alias_add, "Make one", "Ekle", "alias add sabah 'read next --n 10'";
    "alias" "remove" "name" "" own::alias_remove, "Remove one", "Birini sil", "alias remove sabah";
    "shell" "start" "" "" session::shell_start, "Type commands without qn", "Komutları qn olmadan yaz", "shell start";
    "shell" "run" "text..." "" tools::shell_run, "Many commands from a file: qn shell run - < file", "Dosyadan çok komut: qn shell run - < dosya", "shell run 'ref id 2:255'";
    "serve" "http" "" "port" serve::http, "Answer other programs on this computer", "Bu bilgisayardaki programlara cevap ver", "serve http --port 8114";
    "serve" "mcp" "" "" serve::mcp, "For AI assistants, over MCP", "Yapay zekâ asistanları için, MCP ile", "serve mcp";
    "serve" "setup" "" "" serve::setup, "What to paste into the assistant", "Asistana yapıştırılacak ayar", "serve setup";
    "completion" "bash" "" "" tools::completion, "For Bash", "Bash için", "completion bash";
    "completion" "zsh" "" "" tools::completion, "For Zsh", "Zsh için", "completion zsh";
    "completion" "fish" "" "" tools::completion, "For fish", "fish için", "completion fish";
    "completion" "powershell" "" "" tools::completion, "For PowerShell", "PowerShell için", "completion powershell";
    "completion" "suggest" "line?..." "" serve::suggest, "What may come next; the scripts ask this", "Sırada ne olabilir; betikler bunu sorar", "completion suggest 'qn sur'";
}
