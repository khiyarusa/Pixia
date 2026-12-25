#!/usr/bin/env python3
"""Docs/structure CI check for Pixia. Fails loudly on missing pieces."""
import os, re, sys
root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
errors = []
def need(path):
    if not os.path.isfile(os.path.join(root, path)): errors.append(f"missing {path}")
for p in ["README.md","MASTER-PROMPT.md","AGENTS.md","PROGRESS.md",
          "tools/devtools/package.json","assets-cc0/SOURCE.md"]:
    need(p)
docs = [f for f in os.listdir(os.path.join(root,"docs")) if f.endswith(".md")]
if len(docs) < 14: errors.append(f"only {len(docs)} main docs")
stages = sorted(os.listdir(os.path.join(root,"docs/stages")))
if stages != [f"stage-{i:02d}.md" for i in range(60)]:
    errors.append(f"stage files wrong: {len(stages)}")
skills = [d for d in os.listdir(os.path.join(root,".opencode/skills"))
          if os.path.isfile(os.path.join(root,".opencode/skills",d,"SKILL.md"))]
if len(skills) < 9: errors.append(f"only {len(skills)} skills")
total = 0
for dirpath, dirs, files in os.walk(root):
    dirs[:] = [d for d in dirs if d not in ("node_modules",".git","target")]
    for fn in files:
        if fn.endswith(".md"):
            with open(os.path.join(dirpath,fn),encoding="utf-8") as f:
                total += sum(1 for _ in f)
if total < 5500: errors.append(f"only {total} markdown lines (<5500)")
master = open(os.path.join(root,"MASTER-PROMPT.md"),encoding="utf-8").read()
for phrase in ["Pixia","Rust","Command Bus","STOP","stage 10","docs/stages"]:
    if phrase not in master: errors.append(f"MASTER-PROMPT missing '{phrase}'")
for dirpath, dirs, files in os.walk(root):
    dirs[:] = [d for d in dirs if d not in ("node_modules",".git","target")]
    for fn in files:
        if fn.endswith((".md",".json",".yml",".toml")):
            text = open(os.path.join(dirpath,fn),encoding="utf-8",errors="ignore").read()
            if re.search(r"(sk-[A-Za-z0-9]{20,}|ghp_[A-Za-z0-9]{20,})", text):
                errors.append(f"possible secret in {fn}")
print(f"docs={len(docs)} stages={len(stages)} skills={len(skills)} md_lines={total}")
if errors:
    print("FAIL:"); [print(" -",e) for e in errors]; sys.exit(1)
print("docs check OK")
