"""What the engine does not do itself: keep the reader's records, download, start programs."""
import json
import os
import shutil
import subprocess
import sys
from pathlib import Path

from qurany import _engine

SYSTEM = {"darwin": "macos", "win32": "windows"}.get(sys.platform, "linux")


class QuranyError(ValueError):
    """`code` says what kind of mistake it is, the message says it in words."""

    def __init__(self, error):
        super().__init__(error["message"])
        self.code = error["code"]
        self.meal = error.get("meal")


def home():
    """The folder with the reader's records; `QURANY_HOME` chooses another."""
    env = os.environ.get
    if env("QURANY_HOME"):
        return Path(env("QURANY_HOME"))
    if SYSTEM == "windows":
        return Path(env("APPDATA") or Path.home()) / "qurany"
    if SYSTEM == "macos":
        return Path.home() / "Library/Application Support/qurany"
    return Path(env("XDG_DATA_HOME") or Path.home() / ".local/share") / "qurany"


def _fail(message):
    raise QuranyError({"code": "host", "message": message})


def state():
    path = home() / "state.json"
    try:
        found = json.loads(path.read_text("utf-8"))
        if not isinstance(found, dict):
            raise ValueError
        return found
    except FileNotFoundError:
        return {"v": 1}
    except (ValueError, OSError):
        _fail(f"{path}: not readable as JSON. Repair or move it; nothing was changed.")


def _save(path, text):
    # beside the file first, so that a full disk never leaves half a file
    path.parent.mkdir(parents=True, exist_ok=True)
    near = path.with_suffix(".new")
    near.write_text(text, encoding="utf-8", newline="")
    near.replace(path)


def upgrade():
    """The command that brings a newer version, for the way this one was installed."""
    here, prefix = Path(__file__).resolve(), Path(sys.prefix).as_posix()
    if "/pipx/venvs/" in prefix:
        return ["pipx", "upgrade", "qurany"]
    if "/uv/tools/" in prefix:
        return ["uv", "tool", "upgrade", "qurany"]
    command = [sys.executable, "-m", "pip", "install", "--upgrade"]
    if sys.prefix == sys.base_prefix:
        import site
        import sysconfig

        if site.ENABLE_USER_SITE and Path(site.getusersitepackages()).resolve() in here.parents:
            command.append("--user")
            # the system's own packages are not touched: this copy lies in the reader's folder
            if (Path(sysconfig.get_path("stdlib")) / "EXTERNALLY-MANAGED").exists():
                command.append("--break-system-packages")
    return [*command, "qurany"]


def _load(meal):
    try:
        text = (home() / "meals" / f"{meal}.json").read_text("utf-8")
    except OSError:
        return False
    return "ok" in json.loads(_engine.call('{"add_meal":' + text + "}"))


def _download(url):
    if shutil.which("curl"):
        got = subprocess.run(["curl", "-fsSL", "--retry", "2", url], capture_output=True)
        if got.returncode:
            _fail(got.stderr.decode("utf-8", "replace").strip())
        return got.stdout.decode("utf-8")
    from urllib.request import urlopen

    try:
        with urlopen(url, timeout=60) as r:
            return r.read().decode("utf-8")
    except OSError as e:
        _fail(f"{url}: {e}")


def ask(request, records=False, say=None):
    """One question. Translations and downloads the engine needs are handed over, then it is asked again.

    Without `records` the reader's records are only read for the commands that cannot do without them.
    """
    request = {"os": SYSTEM, "via": "pip", **request}
    while True:
        if records:
            request.update(state=state(), home=str(home()))
        answer = json.loads(_engine.call(json.dumps(request)))
        error = answer.get("error")
        if error:
            if error["code"] == "meal_not_loaded" and _load(error["meal"]):
                continue
            if error["code"] in ("state", "meal", "meal_not_loaded") and not records:
                records = True
                continue
            raise QuranyError(error)
        if "fetch" in answer:
            # several files may follow each other; what has arrived is kept first
            act({k: answer[k] for k in ("write", "save") if k in answer})
            if say:
                say(answer["ok"])
            request["fetched"] = _download(answer["fetch"])
            continue
        return answer


def act(answer):
    """Does what the answer asks for: records, files, programs."""
    for path, text in answer.get("write", []):
        own = path.startswith("~qurany/")
        p = home() / path[8:] if own else Path(path)
        try:
            if text or not own:
                _save(p, text)
            else:
                p.unlink(missing_ok=True)
        except OSError as e:
            _fail(f"{p}: {e.strerror}")
    if "save" in answer:
        try:
            _save(home() / "state.json", json.dumps(answer["save"], ensure_ascii=False, separators=(",", ":")))
        except OSError as e:
            _fail(f"{home() / 'state.json'}: {e.strerror}")
    programs = answer.get("run", [])
    for program, *args in programs:
        found = shutil.which(program)
        if found:
            feed = answer.get("feed")
            subprocess.run([found, *args], input=None if feed is None else feed.encode("utf-8"))
            return
    if programs:
        _fail("None of these programs is installed: " + ", ".join(p[0] for p in programs))
