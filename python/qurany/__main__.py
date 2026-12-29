"""`qn` and `qurany` in the terminal."""
import json
import locale
import os
import sys

from qurany import _engine, _host


def _turkish():
    name = os.environ.get("LC_ALL") or os.environ.get("LC_MESSAGES") or os.environ.get("LANG") or ""
    if not name:
        try:
            name = locale.getlocale()[0] or ""
        except ValueError:
            pass
    return name.lower().startswith(("tr", "turkish"))


def _print(answer):
    if answer["text"]:
        print(answer["text"], file=sys.stderr if answer["code"] else sys.stdout, flush=True)


def _finish(answer):
    ok = answer["ok"]
    if ok["code"]:
        _print(ok)
    elif "feed" in answer:  # "Copied." is only said once it is
        _host.act(answer)
        _print(ok)
    else:
        _print(ok)
        _host.act(answer)


def _served(request):
    """HTTP and MCP answer from what is loaded; a translation of the reader's own is loaded on demand."""
    while True:
        answer = json.loads(_engine.call(json.dumps(request)))["ok"]
        if not (answer.get("meal") and _host._load(answer["meal"])):
            return answer


def _http(port):
    from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

    class Handler(BaseHTTPRequestHandler):
        def do_GET(self):
            answer = _served({"http": self.path})
            body = answer.get("body", "{}").encode("utf-8")
            self.send_response(answer.get("status", 500))
            self.send_header("Content-Type", "application/json; charset=utf-8")
            self.send_header("Access-Control-Allow-Origin", "*")
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)

        def log_message(self, *_):
            pass

    ThreadingHTTPServer(("127.0.0.1", port), Handler).serve_forever()


def _mcp():
    for line in sys.stdin:
        if line.strip():
            answer = _served({"mcp": line})
            if answer.get("line"):
                print(answer["line"], flush=True)


def _line(prompt):
    print("\n" + prompt, end="", flush=True)
    line = sys.stdin.readline()
    if not line:
        print()
        return None
    return line.rstrip("\r\n")


def _run(args):
    color = sys.stdout.isatty() and not os.environ.get("NO_COLOR")
    if color and os.name == "nt":
        os.system("")  # turns colours on in the old Windows console
    request = {"cli": args, "lang": "tr" if _turkish() else "en", "color": color, "upgrade": _host.upgrade()}
    if sys.stdout.isatty():
        request["width"] = os.get_terminal_size(sys.stdout.fileno()).columns
    if "-" in args:
        request["stdin"] = sys.stdin.read()

    def say(ok):
        print(ok["text"], file=sys.stderr, flush=True)

    answer = _host.ask(request, True, say)
    serve = answer.get("serve", {})
    if serve.get("mcp"):
        _mcp()
        return 0
    _finish(answer)
    if "http" in serve:
        _http(serve["http"])
    request.pop("stdin", None)
    while "ask" in answer:
        line = _line(answer["ask"]["prompt"])
        answer = _host.ask({**request, "cli": [], "session": answer["ask"]["session"], "reply": line}, True, say)
        _finish(answer)
    return answer["ok"]["code"]


def main(argv=None):
    for stream in (sys.stdin, sys.stdout, sys.stderr):
        if hasattr(stream, "reconfigure"):
            stream.reconfigure(encoding="utf-8", errors="replace")
    try:
        return _run(list(sys.argv[1:] if argv is None else argv))
    except _host.QuranyError as e:
        print(e, file=sys.stderr)
        return 1
    except KeyboardInterrupt:
        print()
        return 130
    except BrokenPipeError:  # qn ... | head
        os.dup2(os.open(os.devnull, os.O_WRONLY), sys.stdout.fileno())
        return 0


if __name__ == "__main__":
    sys.exit(main())
