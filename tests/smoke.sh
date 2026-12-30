#!/usr/bin/env bash
# Tries the finished program the way a reader uses it: bash tests/smoke.sh path/to/qn [version]
set -eu
qn=$1
export QURANY_HOME="$(mktemp -d)" LC_ALL=C.UTF-8 PYTHONUTF8=1
want() { # what is expected, then what came
  case "$2" in *"$1"*) ;; *) echo "expected \"$1\", got: $2" >&2; exit 1 ;; esac
}

want "qurany ${2:-}" "$("$qn" --version)"
want "yes" "$("$qn" text checksum)"
want "112:4" "$("$qn" 112)"
want "94:6" "$("$qn" text find 'ان مع العسر يسرا')"
want "Bakara" "$("$qn" 2:255 --lang tr)"

# conversations, with the lines a keyboard would send
want "Yaseen" "$(printf 'surah info 36\r\nq\r\n' | "$qn" shell)"
want "3/604" "$(printf 'n\nq\n' | "$qn" read open page 2)"
want "2/2" "$(printf '1\n1\n' | "$qn" quiz play --n 2)"
want "2/2" "$(printf '1\n1\n' | "$qn" ask play --n 2)"
want "9:1" "$("$qn" ask which surah has no basmala)"

# records
"$qn" bookmark add 2:255 --label throne >/dev/null
want "throne" "$("$qn" bookmark list)"
"$qn" 112 --format csv --out "$QURANY_HOME/x.csv" >/dev/null
want "112:4" "$(cat "$QURANY_HOME/x.csv")"

# a download that is checked, kept and used again
want "warsh" "$("$qn" reading get warsh)"
want "1:3" "$("$qn" reading show 1:4 --reading warsh)"

# several downloads in one question, each kept as it comes
want "ibn-kathir" "$("$qn" tafsir lengths 112 --tafsir jalalayn,ibn-kathir)"
want "2" "$("$qn" tafsir own --format count)"
want "oir-005603.ar.5" "$("$qn" tafsir cite 112:2)"
"$qn" grammar get >/dev/null
want "form X" "$("$qn" grammar of 1:5)"
want "339" "$("$qn" root رحم)"
want "version" "$("$qn" update --check)"

# the clipboard, where there is one; a server may have none
paste=
case "$(uname -s)" in
  Darwin) paste=pbpaste ;;
  MINGW* | MSYS*) paste='powershell -NoProfile -Command [Console]::OutputEncoding=[Text.Encoding]::UTF8;Get-Clipboard' ;;
esac
if [ -n "$paste" ]; then
  if "$qn" ayah text 112:1 --copy >/dev/null && $paste | grep -q 'قُلْ هُوَ'; then echo "clipboard ok"; else echo "::warning::the clipboard could not be tried here"; fi
fi
echo "ok: $("$qn" --version)"
