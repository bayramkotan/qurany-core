import json
import os
import subprocess
import sys

import pytest

import qurany


@pytest.fixture(autouse=True)
def home(tmp_path, monkeypatch):
    monkeypatch.setenv("QURANY_HOME", str(tmp_path))  # never the reader's own records


def qn(*args, input=None, lang="en_US.UTF-8"):
    return subprocess.run([sys.executable, "-m", "qurany", *args], input=input, capture_output=True, encoding="utf-8", env={**os.environ, "LC_ALL": lang, "PYTHONUTF8": "1"})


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
    assert "Bakara 2:255" in qn("2:255", lang="tr_TR.UTF-8").stdout
    assert json.loads(qn("ref", "id", "2:255", "--json").stdout) == {"ref": "2:255", "id": 262}
    wrong = qn("page", "700")
    assert wrong.returncode == 1 and "604" in wrong.stderr


def test_records_are_shared():
    qurany.bookmark.add("2:255", label="throne")
    assert "throne" in qn("bookmark", "list").stdout
    assert "Al-Baqara 2:255" in qn("@bookmarks", "--meal", "none").stdout
    assert qn("meal", "add", "y-mine", "-", "--language", "y", input="\n".join(f"line {i}" for i in range(1, 6237))).returncode == 0
    assert qurany.ayah.show("114:6", meal="y-mine")["ayahs"][0]["meals"][0]["text"] == "line 6236"
    assert "y-mine" in qn("meal", "own").stdout
    qurany.meal.remove("y-mine")
    assert "y-mine" not in qn("meal", "own").stdout


def test_fetched_files_are_opened_when_needed(tmp_path):
    with pytest.raises(qurany.QuranyError, match="qn reading get susi"):
        qurany.reading.show("1", reading="susi")
    whole = qurany.ayah.show("all", meal="none")["ayahs"]
    (tmp_path / "meals").mkdir()
    (tmp_path / "meals" / "reading.susi.json").write_text(json.dumps({"kind": "reading", "id": "reading.susi", "ayahs": [[a["surah"], a["ayah"], a["text"], [i]] for i, a in enumerate(whole)]}), "utf-8")
    assert "112:4  susi" in qn("reading", "show", "112", "--reading", "susi").stdout
    ask = {"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": "run", "arguments": {"command": "reading.show", "with": {"ref": "112", "reading": "susi"}}}}
    assert json.loads(qn("serve", "mcp", input=json.dumps(ask)).stdout)["result"]["isError"] is False
    # one that is not there is an answer too, not silence
    ask["params"]["arguments"]["with"]["reading"] = "duri"
    assert "qn reading get duri" in json.loads(qn("serve", "mcp", input=json.dumps(ask)).stdout)["result"]["content"][0]["text"]


def test_broken_records_are_left_alone(tmp_path):
    (tmp_path / "state.json").write_text("{oops")
    answer = qn("bookmark", "add", "1:1")
    assert answer.returncode == 1 and "state.json" in answer.stderr
    assert (tmp_path / "state.json").read_text() == "{oops"


def test_conversations(tmp_path):
    out = qn("quiz", "play", "--n", "2", input="1\n1\n").stdout
    assert "2/2" in out and "of 2" in out
    out = qn("ask", "play", "--n", "2", input="1\n1\n").stdout
    assert "2/2" in out and "of 2" in out
    assert "Yaseen" in qn("shell", input="surah info 36\nq\n").stdout
    qn("112", "--format", "csv", "--out", str(tmp_path / "x.csv"))
    assert (tmp_path / "x.csv").read_text("utf-8").count("\n") == 5


def test_mcp():
    ask = [{"id": 1, "method": "initialize", "params": {}}, {"method": "notifications/initialized"}, {"id": 2, "method": "tools/list"}]
    out = [json.loads(line) for line in qn("serve", "mcp", input="\n".join(json.dumps({"jsonrpc": "2.0", **a}) for a in ask)).stdout.splitlines()]
    assert [a["id"] for a in out] == [1, 2] and any(t["name"] == "read" for t in out[1]["result"]["tools"])
