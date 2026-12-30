#!/usr/bin/env python3
"""Lists the commentaries of the Open Islamic Repo that are divided by ayahs.

  python3 tools/build_tafsirs.py CACHE [COMMIT]

Writes data/tafsirs.json (one row for a commentary) and data/tafsirs.bin (the git object id of
every surah file, 20 bytes each, zeros where a commentary has nothing on a surah). The texts
themselves are fetched surah by surah when somebody reads them. COMMIT is the one in
rust/packs.rs when left out.
"""
import json, os, re, sys

from oir import Oir

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
# folder: our id, title and author in Turkish, title and author in English
NAMES = {
    "ar-tafsir-al-jalalayn": ("jalalayn", "Tefsîru'l-Celâleyn", "Celâleddin el-Mahallî, Celâleddin es-Süyûtî", "Tafsir al-Jalalayn", "Jalal al-Din al-Mahalli, Jalal al-Din al-Suyuti"),
    "ar-tafsir-ibn-kathir": ("ibn-kathir", "Tefsîru'l-Kur'âni'l-azîm", "İbn Kesîr", "Tafsir Ibn Kathir", "Ibn Kathir"),
    "ar-tafsir-al-tabari": ("tabari", "Câmiu'l-beyân", "Taberî", "Jami al-Bayan", "al-Tabari"),
    "ar-tafseer-al-qurtubi": ("qurtubi", "el-Câmi' li-ahkâmi'l-Kur'ân", "Kurtubî", "al-Jami li-Ahkam al-Quran", "al-Qurtubi"),
    "ar-tafsir-al-baghawi": ("baghawi", "Meâlimü't-tenzîl", "Begavî", "Maalim al-Tanzil", "al-Baghawi"),
    "tafsir-al-baydawi": ("baydawi", "Envârü't-tenzîl", "Kâdî Beyzâvî", "Anwar al-Tanzil", "al-Baydawi"),
    "tafsir-al-nasafi": ("nasafi", "Medârikü't-tenzîl", "Ebü'l-Berekât en-Nesefî", "Madarik al-Tanzil", "Abu al-Barakat al-Nasafi"),
    "al-kashshaf-al-zamakhshari": ("zamakhshari", "el-Keşşâf", "Zemahşerî", "al-Kashshaf", "al-Zamakhshari"),
    "tafsir-al-razi": ("razi", "Mefâtîhu'l-gayb", "Fahreddin er-Râzî", "Mafatih al-Ghayb", "Fakhr al-Din al-Razi"),
    "tafsir-abi-al-su-ood": ("ebussuud", "İrşâdü'l-akli's-selîm", "Ebüssuûd Efendi", "Irshad al-Aql al-Salim", "Abu al-Suud"),
    "tafsir-al-alusi": ("alusi", "Rûhu'l-meânî", "Âlûsî", "Ruh al-Maani", "al-Alusi"),
    "tafsir-al-samarqandi": ("samarqandi", "Bahrü'l-ulûm", "Ebü'l-Leys es-Semerkandî", "Bahr al-Ulum", "Abu al-Layth al-Samarqandi"),
    "tafsir-al-mawardi": ("mawardi", "en-Nüket ve'l-uyûn", "Mâverdî", "al-Nukat wa al-Uyun", "al-Mawardi"),
    "tafsir-ibn-abi-hatim": ("ibn-abi-hatim", "Tefsîru'l-Kur'âni'l-azîm", "İbn Ebû Hâtim er-Râzî", "Tafsir Ibn Abi Hatim", "Ibn Abi Hatim al-Razi"),
    "tafsir-ibn-abi-zamanin": ("ibn-abi-zamanin", "Tefsîru'l-Kur'âni'l-azîz", "İbn Ebû Zemenîn", "Tafsir Ibn Abi Zamanin", "Ibn Abi Zamanin"),
    "ar-tafsir-al-tha-alibi": ("thalabi", "el-Keşf ve'l-beyân", "Sa'lebî", "al-Kashf wa al-Bayan", "al-Thalabi"),
    "tafsir-makhi": ("makki", "el-Hidâye ilâ bulûği'n-nihâye", "Mekkî b. Ebû Tâlib", "al-Hidaya ila Bulugh al-Nihaya", "Makki ibn Abi Talib"),
    "al-basit": ("wahidi-basit", "et-Tefsîrü'l-basît", "Vâhidî", "al-Tafsir al-Basit", "al-Wahidi"),
    "al-wajiz-wahidi": ("wahidi-wajiz", "el-Vecîz", "Vâhidî", "al-Wajiz", "al-Wahidi"),
    "tafsir-al-sam-ani": ("samani", "Tefsîru'l-Kur'ân", "Ebü'l-Muzaffer es-Sem'ânî", "Tafsir al-Samani", "Abu al-Muzaffar al-Samani"),
    "al-muharrar-al-wajiz-ibn-atiyyah": ("ibn-atiyya", "el-Muharrerü'l-vecîz", "İbn Atıyye el-Endelüsî", "al-Muharrar al-Wajiz", "Ibn Atiyya"),
    "tafsir-ibn-al-jawzi": ("ibn-al-jawzi", "Zâdü'l-mesîr", "Ebü'l-Ferec İbnü'l-Cevzî", "Zad al-Masir", "Ibn al-Jawzi"),
    "tafsir-ibn-juzay": ("ibn-juzayy", "et-Teshîl li-ulûmi't-tenzîl", "İbn Cüzey", "al-Tashil li-Ulum al-Tanzil", "Ibn Juzayy"),
    "al-bahr-al-muhit": ("abu-hayyan", "el-Bahrü'l-muhît", "Ebû Hayyân el-Endelüsî", "al-Bahr al-Muhit", "Abu Hayyan al-Gharnati"),
    "al-dur-al-masun-lil-samin-al-halabi": ("samin", "ed-Dürrü'l-masûn", "Semîn el-Halebî", "al-Durr al-Masun", "al-Samin al-Halabi"),
    "al-lubab-fi-ulum-al-kitab": ("ibn-adil", "el-Lübâb fî ulûmi'l-kitâb", "İbn Âdil", "al-Lubab fi Ulum al-Kitab", "Ibn Adil"),
    "al-nashr-li-ibn-al-jazari": ("ibn-al-jazari", "en-Neşr fi'l-kırââti'l-aşr", "İbnü'l-Cezerî", "al-Nashr fi al-Qiraat al-Ashr", "Ibn al-Jazari"),
    "ar-tafsir-al-tha-alibi-527": ("thaalibi", "el-Cevâhirü'l-hisân", "Seâlibî", "al-Jawahir al-Hisan", "al-Thaalibi"),
    "nazam-al-durar-al-biqa-i": ("biqai", "Nazmü'd-dürer", "Bikāî", "Nazm al-Durar", "al-Biqai"),
    "jamia-al-bayan-aliji": ("iji", "Câmiu'l-beyân", "Muînüddin el-Îcî", "Jami al-Bayan", "Muin al-Din al-Iji"),
    "al-durr-al-manthur": ("suyuti", "ed-Dürrü'l-mensûr", "Celâleddin es-Süyûtî", "al-Durr al-Manthur", "Jalal al-Din al-Suyuti"),
    "fath-al-qadir-al-shawkani": ("shawkani", "Fethu'l-kadîr", "Şevkânî", "Fath al-Qadir", "al-Shawkani"),
    "fath-al-bayan-li-al-qanuji": ("qannuji", "Fethu'l-beyân", "Sıddîk Hasan Han", "Fath al-Bayan", "Siddiq Hasan Khan"),
    "mahasin-al-ta-wil-al-qasimi": ("qasimi", "Mehâsinü't-te'vîl", "Cemâleddin el-Kāsımî", "Mahasin al-Tawil", "Jamal al-Din al-Qasimi"),
}
FOLDER = "text/tafsir-api"
NOTHING = "fe51488c7066f6687ef680d6bfaa4f7768ef205c"  # a file that holds only []


def main():
    with open(os.path.join(ROOT, "rust", "packs.rs"), encoding="utf-8") as f:
        packs = f.read()
    pinned = re.search(r"openislamicrepo/openislamicrepo/([0-9a-f]{40})/", packs)[1]
    commit = sys.argv[2] if len(sys.argv) > 2 else pinned
    assert commit == pinned, "run tools/build_meals.py with this commit first"
    oir = Oir(commit, sys.argv[1])
    blobs = oir.blobs(FOLDER)
    found = {p.split("/")[2] for p in blobs}
    assert found == set(NAMES), f"new or missing: {found ^ set(NAMES)}"
    with open(os.path.join(ROOT, "data", "tafsirs.json"), encoding="utf-8") as f:
        works = {r["folder"]: r["oir"].rsplit(".", 2)[0] for r in json.load(f)}
    rows, ids = [], b""
    for folder, (key, tr, author_tr, en, author_en) in NAMES.items():
        w = oir.record(works[folder])
        (s,) = [s for s in w["sources"] if s["path"] == f"{FOLDER}/{folder}"]
        mine = [blobs[f"{FOLDER}/{folder}/{n}.json"] for n in range(1, 115)]
        ids += b"".join(bytes(20) if b == NOTHING else bytes.fromhex(b) for b in mine)
        rows.append({"id": key, "tr": tr, "author_tr": author_tr, "en": en, "author_en": author_en, "ar": w["title"]["ar"],
                     "died": w["author_death_hijri"], "died_ce": w["author_death_ce"], "folder": folder, "oir": s["id"], "kb": round(s["size_bytes"] / 1024)})
    with open(os.path.join(ROOT, "data", "tafsirs.json"), "w", encoding="utf-8", newline="\n") as f:
        f.write("[\n" + ",\n".join(json.dumps(r, ensure_ascii=False) for r in rows) + "\n]\n")
    with open(os.path.join(ROOT, "data", "tafsirs.bin"), "wb") as f:
        f.write(ids)
    print(len(rows), "commentaries,", len(ids) // 20, "surah files")


main()
