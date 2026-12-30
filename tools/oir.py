"""Reads records and files of the Open Islamic Repo at one commit."""
import hashlib, json, os, subprocess, time, urllib.request

REPO = "openislamicrepo/openislamicrepo"


def newest():
    return subprocess.run(["git", "ls-remote", f"https://github.com/{REPO}.git", "HEAD"], capture_output=True, text=True, check=True).stdout[:40]


class Oir:
    def __init__(self, commit, cache):
        self.commit, self.cache = commit, os.path.abspath(cache)
        os.makedirs(self.cache, exist_ok=True)

    def _get(self, path):
        for wait in (1, 3, 9, 0):
            try:
                with urllib.request.urlopen(f"https://raw.githubusercontent.com/{REPO}/{self.commit}/{path}", timeout=120) as r:
                    return r.read()
            except OSError:
                if not wait:
                    raise
                time.sleep(wait)

    def record(self, work):
        """A work with its editions."""
        return json.loads(self._get(f"catalog/works/{int(work[4:]) // 1000:03}/{work}.json"))

    def file(self, edition):
        """The file of an edition, compared with the checksum of its record."""
        path = os.path.join(self.cache, edition["checksum_sha256"])
        if not os.path.exists(path):
            raw = self._get(edition["path"])
            assert hashlib.sha256(raw).hexdigest() == edition["checksum_sha256"], edition["path"]
            with open(path, "wb") as f:
                f.write(raw)
        with open(path, encoding="utf-8") as f:
            return f.read()

    def blobs(self, folder):
        """Git object ids of all files in a folder, without their contents."""
        clone = os.path.join(self.cache, "git")
        if not os.path.exists(clone):
            subprocess.run(["git", "init", "-q", clone], check=True)
        git = ["git", "-C", clone]
        subprocess.run([*git, "fetch", "-q", "--depth", "1", "--filter=blob:none", f"https://github.com/{REPO}.git", self.commit], check=True)
        out = subprocess.run([*git, "ls-tree", "-r", self.commit, folder], capture_output=True, text=True, check=True).stdout
        return {path: meta.split()[2] for meta, path in (line.split("\t") for line in out.splitlines())}
