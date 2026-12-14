#!/usr/bin/env python3
"""Show which files each RTK action creates, changes or removes, in a throwaway HOME."""
import hashlib, os, subprocess, sys, tempfile
bin_ = sys.argv[1]
home = tempfile.mkdtemp(prefix="rtkw.")
os.makedirs(f"{home}/.claude"); os.makedirs(f"{home}/.codex")
open(f"{home}/.claude/settings.json", "w").write('{\n  "theme": "dark",\n  "hooks": {}\n}\n')
open(f"{home}/.claude/CLAUDE.md", "w").write("# My notes\n\nKeep it.\n")
def state():
    out = {}
    for root, _, files in os.walk(home):
        if "/.local/" in root + "/":
            continue
        for f in files:
            p = os.path.join(root, f)
            out[os.path.relpath(p, home)] = hashlib.sha256(open(p, "rb").read()).hexdigest()
    return out
env = {"PATH": "/usr/bin:/bin", "HOME": home, "XDG_CONFIG_HOME": f"{home}/.config",
       "XDG_DATA_HOME": f"{home}/.local/share", "LANG": "C.UTF-8"}
for args in (["init", "-g", "--auto-patch"], ["init", "-g", "--uninstall"],
             ["init", "-g", "--auto-patch"], ["init", "-g", "--uninstall"],
             ["init", "-g", "--codex"], ["init", "-g", "--codex", "--uninstall"],
             ["init", "-g", "--codex"], ["init", "-g", "--codex", "--uninstall"]):
    before = state()
    subprocess.run([bin_, *args], cwd=home, env=env, stdin=subprocess.DEVNULL,
                   stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, check=True)
    after = state()
    print("rtk " + " ".join(args))
    for p in sorted(set(before) | set(after)):
        if p not in before: print(f"  created  ~/{p}")
        elif p not in after: print(f"  removed  ~/{p}")
        elif before[p] != after[p]: print(f"  changed  ~/{p}")
    print()
