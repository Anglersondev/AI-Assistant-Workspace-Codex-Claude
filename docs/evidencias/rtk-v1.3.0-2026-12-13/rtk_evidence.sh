#!/usr/bin/env bash
# Collect RTK outputs in a throwaway HOME. Usage: rtk_evidence.sh <rtk-binary> <out-dir>
set -u
BIN="$1"; OUT="$2"
H="$(mktemp -d /tmp/rtkhome.XXXXXX)"
mkdir -p "$OUT" "$H/.claude" "$H/.codex" "$H/work"
printf '{\n  "theme": "dark",\n  "hooks": {}\n}\n' > "$H/.claude/settings.json"
printf '# My notes\n\nKeep it.\n' > "$H/.claude/CLAUDE.md"
run() { # name, args...
  local name="$1"; shift
  ( cd "$H" && env -i PATH="/usr/bin:/bin" HOME="$H" XDG_CONFIG_HOME="$H/.config" XDG_DATA_HOME="$H/.local/share" XDG_CACHE_HOME="$H/.cache" LANG=C.UTF-8 \
      "$BIN" "$@" </dev/null >"$OUT/$name" 2>&1; echo "exit=$?" >"$OUT/$name.exit" )
  sed -i "s#$H#/HOME#g" "$OUT/$name"
}
run version.txt --version
run init-help.txt init --help
run show-claude-inactive.txt init --show
run show-codex-inactive.txt init --codex --show
run dry-run-claude.txt init -g --dry-run
run dry-run-claude-auto-patch.txt init -g --auto-patch --dry-run
run dry-run-codex.txt init -g --codex --dry-run
cp "$H/.claude/settings.json" "$OUT/settings-before.json"
run init-claude-no-tty.txt init -g
run show-claude-partial.txt init --show
run init-claude-auto-patch.txt init -g --auto-patch
run show-claude-active.txt init --show
cp "$H/.claude/settings.json" "$OUT/settings-active.json"
run dry-run-uninstall-claude.txt init -g --uninstall --dry-run
run uninstall-claude.txt init -g --uninstall
run show-claude-after-uninstall.txt init --show
cp "$H/.claude/settings.json" "$OUT/settings-after-uninstall.json"
run init-codex.txt init -g --codex
run show-codex-active.txt init --codex --show
run dry-run-uninstall-codex.txt init -g --codex --uninstall --dry-run
run uninstall-codex.txt init -g --codex --uninstall
run show-codex-after-uninstall.txt init --codex --show
( cd "$H/work" && git init -q . 2>/dev/null; env -i PATH="/usr/bin:/bin" HOME="$H" XDG_CONFIG_HOME="$H/.config" XDG_DATA_HOME="$H/.local/share" "$BIN" git status >/dev/null 2>&1 </dev/null; env -i PATH="/usr/bin:/bin" HOME="$H" XDG_CONFIG_HOME="$H/.config" XDG_DATA_HOME="$H/.local/share" "$BIN" ls >/dev/null 2>&1 </dev/null )
run gain-all.json gain --all --format json
( cd "$H" && find . -type f | sort ) > "$OUT/files-after.txt"
echo "$H"
