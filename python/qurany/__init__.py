"""The Qur'an as a library.

    import qurany
    qurany.ayah.show("2:255", meal="tr,en")
    qurany.search.text("mercy", limit=5)
    qurany.run("khatm.plan", days=30)

Groups and commands have the names they have on the command line; `qurany.info.commands()` lists them.
"""
import json as _json

from qurany import _engine

__version__ = "0.0.1"
__all__ = ["run", "cli", "add_meal", "QuranyError"]


class QuranyError(ValueError):
    """`code` says what kind of mistake it is, the message says it in words."""

    def __init__(self, error):
        super().__init__(error["message"])
        self.code = error["code"]


def _ask(request):
    answer = _json.loads(_engine.call(_json.dumps(request)))
    if "error" in answer:
        raise QuranyError(answer["error"])
    return answer["ok"]


def _tidy(options):
    # `in` and `from` are Python keywords: in_="juz 30", from_="2:255"
    return {k.rstrip("_"): v for k, v in options.items() if v is not None}


def run(name, **options):
    """Run a command by name, "search.text", and get its answer as a dict."""
    return _ask({"run": name, "with": _tidy(options)})


def cli(args, lang="en", color=False):
    """The command line as a function: {"code": 0, "text": "..."}."""
    return _ask({"cli": list(args), "lang": lang, "color": color})


def add_meal(id, lang, name, text, notes=None, source="", version="", url=""):
    """Add a translation of your own: `text` holds 6236 strings in mushaf order."""
    return _ask({"add_meal": {"id": id, "lang": lang, "name": name, "text": list(text), "source": source, "version": version, "url": url,
                              "notes": {str(k): v for k, v in (notes or {}).items()}}})


class _Group:
    def __init__(self, name):
        self._name = name

    def __getattr__(self, command):
        if command.startswith("_"):
            raise AttributeError(command)
        path = f"{self._name}.{command.rstrip('_').replace('_', '-')}"

        def call(*first, **options):
            if len(first) > 1:
                raise TypeError(f"{path} takes one positional argument; name the others")
            with_ = _tidy(options)
            if first:
                with_[""] = first[0]
            return _ask({"run": path, "with": with_})

        call.__name__ = command
        return call

    def __repr__(self):
        return f"<qurany.{self._name}>"


_groups = {c["command"].split(" ")[0] for c in run("info.commands")["commands"]}
globals().update({g: _Group(g) for g in _groups})
__all__ += sorted(_groups)
