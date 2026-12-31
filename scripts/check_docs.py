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

# Licence-record checks (docs/06): every vendored asset pack and font needs a record + licence file.
asset_src = os.path.join(root, "assets-cc0", "SOURCE.md")
if not os.path.isfile(asset_src):
    errors.append("missing assets-cc0/SOURCE.md")
else:
    text = open(asset_src, encoding="utf-8").read()
    if "CC0" not in text or "Source" not in text:
        errors.append("assets-cc0/SOURCE.md must record source and CC0 licence")
fonts_dir = os.path.join(root, "public", "fonts")
if os.path.isdir(fonts_dir):
    files = os.listdir(fonts_dir)
    licences = [f for f in files if "OFL" in f.upper() or "LICENSE" in f.upper()]
    for f in files:
        if f.endswith(".woff2") and not licences:
            errors.append(f"font {f} has no licence file in public/fonts")
    for f in files:
        if f.endswith(".woff2"):
            stem = f.split("-")[0]
            if not any(stem.lower() in lic.lower() for lic in licences):
                errors.append(f"font {f} has no matching licence file ({stem})")

# Visual stage evidence: home screenshots exist once the app exists.
if os.path.isfile(os.path.join(root, "package.json")):
    shots = [f for f in os.listdir(os.path.join(root, "screenshots")) if f.endswith(".png")]
    if len(shots) < 2:
        errors.append(f"expected committed home screenshots, found {len(shots)} png")


# Stage 29: template manifest schema + real preview captures.
import json as _json
manifest_path = os.path.join(root, "templates", "manifest.json")
schema_path = os.path.join(root, "templates", "manifest.schema.json")
for pth in (manifest_path, schema_path):
    if not os.path.isfile(pth):
        errors.append(f"missing {os.path.relpath(pth, root)}")
if os.path.isfile(manifest_path):
    try:
        manifest = _json.load(open(manifest_path, encoding="utf-8"))
        ids = [t.get("id") for t in manifest.get("templates", [])]
        if manifest.get("schemaVersion") != 1:
            errors.append("template manifest schemaVersion must be 1")
        if sorted(ids) != ["platformer", "puzzle", "runner", "shooter", "topdown"]:
            errors.append(f"template manifest ids wrong: {ids}")
        for tpl in manifest.get("templates", []):
            for key in ("nameFa","nameEn","genreFa","genreEn","difficultyFa","difficultyEn",
                        "taglineFa","taglineEn","tutorialFa","tutorialEn","creditsFa","creditsEn",
                        "poster","video","feel","sound","juice","licence"):
                if key not in tpl or not tpl[key]:
                    errors.append(f"template {tpl.get('id')} manifest missing {key}")
            if tpl.get("licence") != "CC0-1.0":
                errors.append(f"template {tpl.get('id')} licence must be CC0-1.0")
            folder = os.path.join(root, "templates", str(tpl.get("folder", "")))
            if not os.path.isfile(os.path.join(folder, "project.json")):
                errors.append(f"template {tpl.get('id')} project.json missing")
            for media in (tpl.get("poster"), tpl.get("video")):
                if not os.path.isfile(os.path.join(root, "src", "assets", "gallery", str(media))):
                    errors.append(f"template {tpl.get('id')} preview asset missing: {media}")
    except Exception as exc:
        errors.append(f"template manifest invalid: {exc}")


# Stage 37 glossary check.
gloss = os.path.join(root, "docs", "glossary-fa-en.md")
if not os.path.isfile(gloss):
    errors.append("missing docs/glossary-fa-en.md")
else:
    gtext = open(gloss, encoding="utf-8").read()
    for term in ["صحنه", "قهرمان", "مرحله", "رفتار", "واگرد", "دستیار"]:
        if term not in gtext:
            errors.append(f"glossary missing term {term}")

print(f"docs={len(docs)} stages={len(stages)} skills={len(skills)} md_lines={total}")
if errors:
    print("FAIL:"); [print(" -",e) for e in errors]; sys.exit(1)
print("docs check OK")


# Stage 51/52/57/58 checks: curated CC0 packs, help articles, site links.
import subprocess as _sp
_r = _sp.run([sys.executable, os.path.join(root, "scripts/check_library.py")], capture_output=True, text=True)
if _r.returncode != 0:
    errors.append("library check failed: " + (_r.stdout + _r.stderr).strip())
help_path = os.path.join(root, "src/lib/helpArticles.ts")
if not os.path.isfile(help_path):
    errors.append("missing src/lib/helpArticles.ts")
else:
    htext = open(help_path, encoding="utf-8").read()
    for token in ["jump-coyote", "ground-tiles", "behaviour-cards", "export-html5", "titleFa", "titleEn"]:
        if token not in htext:
            errors.append(f"help articles missing {token}")
for pth in ["docs/security-audit.md", "docs/perf-report.md", "docs/postmortem.md",
            "docs/announcement-fa-en.md", "site/index.html", "site/index-en.html"]:
    if not os.path.isfile(os.path.join(root, pth)):
        errors.append(f"missing {pth}")
if errors:
    print("\n".join(errors))
    sys.exit(1)
