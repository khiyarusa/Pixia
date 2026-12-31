#!/usr/bin/env python3
"""Stage 51 curated CC0 library licence + size budget check."""
import json, os, sys
root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
data = json.load(open(os.path.join(root, "assets-cc0/curated-packs.json"), encoding="utf-8"))
errors = []
if data.get("schemaVersion") != 1: errors.append("curated packs schemaVersion must be 1")
total = 0
for pack in data.get("packs", []):
    for key in ("id","nameFa","nameEn","styleFamily","licence","source","folder","tagsFa","tagsEn"):
        if not pack.get(key): errors.append(f"pack {pack.get('id')} missing {key}")
    if pack.get("licence") != "CC0-1.0": errors.append(f"pack {pack.get('id')} licence must be CC0-1.0")
    folder = os.path.join(root, pack.get("folder",""))
    if not os.path.isdir(folder): errors.append(f"missing pack folder {pack.get('folder')}")
    for dp, _, files in os.walk(folder):
        total += sum(os.path.getsize(os.path.join(dp,f)) for f in files)
    budget = pack.get("sizeBudgetKb", 0) * 1024
    if budget <= 0: errors.append(f"pack {pack.get('id')} missing size budget")
if total > 5 * 1024 * 1024: errors.append(f"library size {total} exceeds on-demand budget split")
if not errors:
    print(f"library check OK: {len(data.get('packs', []))} packs, {total//1024} KB total, all CC0-1.0")
sys.exit(1 if errors else 0)
