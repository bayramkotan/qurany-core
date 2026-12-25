import json
import os
import subprocess
import sys

import pytest

import qurany


def test_commands():
    assert qurany.info.about()["version"] == qurany.__version__
    assert len(qurany.ayah.show("112", meal="tr")["ayahs"][0]["meals"]) == 3
    assert qurany.search.text("niyet", meal="tr-ozek")["total"] == 3
    assert qurany.search.text("الصبر", in_="2")["total"] == 2
    assert qurany.ref.from_id(262)["ref"] == "2:255"
    assert qurany.text.verify(ref="94:6", quote="ان مع العسر يسرا")["correct"] is True
    assert qurany.run("khatm.plan", days=10, from_="2:255")["rows"][0]["pages"].startswith("42")


def test_hits_are_string_positions():
    ayah = qurany.search.text("mercy", limit=1)["ayahs"][0]["meals"][0]
    start, end = ayah["hits"][0]
    assert ayah["text"][start:end].lower().startswith("merc")


def test_errors():
    with pytest.raises(qurany.QuranyError) as e:
        qurany.ayah.show("bakra 5", lang="tr")
    assert e.value.code == "ref" and "Bakara" in str(e.value)
    with pytest.raises(qurany.QuranyError):
        qurany.ayah.show("1", mael="tr")


def test_own_translation():
    qurany.add_meal("x-mine", "x", "Mine", (f"text {i}" for i in range(6236)), notes={0: "a note"})
    ayah = qurany.ayah.show("1:1", meal="x-mine", notes=True)["ayahs"][0]
    assert (ayah["meals"][0]["text"], ayah["meals"][0]["notes"]) == ("text 0", "a note")


def test_command_line():
    def run(*args):
        return subprocess.run([sys.executable, "-m", "qurany", *args], capture_output=True, encoding="utf-8", env={**os.environ, "LC_ALL": "tr_TR.UTF-8", "PYTHONUTF8": "1"})

    assert "Bakara 2:255" in run("2:255").stdout
    assert json.loads(run("ref", "id", "2:255", "--json").stdout) == {"ref": "2:255", "id": 262}
    wrong = run("page", "700")
    assert wrong.returncode == 1 and "604" in wrong.stderr
