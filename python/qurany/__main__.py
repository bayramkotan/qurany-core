"""`qn` and `qurany` in the terminal."""
import locale
import os
import sys

from qurany import cli


def _turkish():
    name = os.environ.get("LC_ALL") or os.environ.get("LC_MESSAGES") or os.environ.get("LANG") or ""
    if not name:
        try:
            name = locale.getlocale()[0] or ""
        except ValueError:
            pass
    return name.lower().startswith(("tr", "turkish"))


def main(argv=None):
    for stream in (sys.stdout, sys.stderr):
        if hasattr(stream, "reconfigure"):
            stream.reconfigure(encoding="utf-8", errors="replace")
    color = sys.stdout.isatty() and not os.environ.get("NO_COLOR")
    if color and os.name == "nt":
        os.system("")  # turns colours on in the old Windows console
    answer = cli(sys.argv[1:] if argv is None else argv, "tr" if _turkish() else "en", color)
    try:
        print(answer["text"], file=sys.stderr if answer["code"] else sys.stdout, flush=True)
    except BrokenPipeError:  # qn ... | head
        os.dup2(os.open(os.devnull, os.O_WRONLY), sys.stdout.fileno())
    return answer["code"]


if __name__ == "__main__":
    sys.exit(main())
