#!/usr/bin/env python3
"""Reference implementation of the four queries in spike/SPEC.md (stdlib only, no SQL, no graph library).

Run with `python3 -I spike/reference.py`. For every spike/data/<lang>.json (sorted) it writes the full,
sorted row set of each query to spike/out/reference/<lang>.q<n>.tsv and prints the row counts.

Decisions, beyond the literal SPEC.md text (also recorded in SPEC.md):
- Node identity: the target symbol id when the TypeRef has one, else "ext:<text>". The origin is taken from
  the first occurrence. The displayed text is the text of the first occurrence in walk order.
- Walk order: symbols in snapshot order; per symbol: ty, params, returns, throws, type_params bounds,
  supertypes; generic args are visited after their outer type.
- Reach edges: mentions (top-level only), supertypes, outer type -> generic argument, and symbol -> each of its
  public members. The member edge applies to every symbol, not only to type nodes, because a public symbol
  exposes its public members.
- Q1 uses top-level mentions only (generic arguments are not direct mentions).
- A target with no symbol row is a node but not a symbol: it is never a hidden symbol.
"""

import glob
import json
import os
import sys
from collections import defaultdict

HERE = os.path.dirname(os.path.abspath(__file__))
DATA = os.path.join(HERE, "data")
OUT = os.path.join(HERE, "out", "reference")

INTERFACE_KINDS = {"interface", "protocol", "trait"}
PUBLIC_VIS = {"public", "protected"}


def analyse(path):
    snap = json.load(open(path, encoding="utf-8"))
    symbols = snap["symbols"]
    by_id = {}
    for s in symbols:
        if s["id"] in by_id:
            raise SystemExit(f"{path}: duplicate symbol id {s['id']}")
        by_id[s["id"]] = s

    # Node table: key -> origin, text (first occurrence), and whether it has a target.
    origin = {}
    text = {}
    text_variants = defaultdict(set)
    tops = defaultdict(set)     # symbol id -> top-level node keys (direct mentions)
    args = defaultdict(set)     # outer node key -> arg node keys
    supers = defaultdict(set)   # symbol id -> supertype node keys

    def node(t):
        key = t["target"] if t.get("target") else "ext:" + t["text"]
        o = t["origin"]
        if key in origin and origin[key] != o:
            raise SystemExit(f"{path}: origin conflict on {key}")
        origin.setdefault(key, o)
        text.setdefault(key, t["text"])
        text_variants[key].add(t["text"])
        for a in t.get("args") or []:
            args[key].add(node(a))
        return key

    for s in symbols:
        sid = s["id"]
        top = []
        if s.get("ty") is not None:
            top.append(node(s["ty"]))
        sig = s.get("signature") or {}
        for p in sig.get("params") or []:
            if p.get("ty") is not None:
                top.append(node(p["ty"]))
        if sig.get("returns") is not None:
            top.append(node(sig["returns"]))
        for t in sig.get("throws") or []:
            top.append(node(t))
        for tp in s.get("type_params") or []:
            for b in tp.get("bounds") or []:
                top.append(node(b))
        for st in s.get("supertypes") or []:
            k = node(st["ty"])
            supers[sid].add(k)
            top.append(k)
        tops[sid].update(top)

    # Public set: visibility public/protected, not internal, every ancestor public (dangling parent = not public).
    memo = {}

    def is_public(sid):
        if sid in memo:
            return memo[sid]
        s = by_id.get(sid)
        if s is None:
            res = False
        else:
            own = s["visibility"] in PUBLIC_VIS and not s.get("internal", False)
            parent = s.get("parent")
            res = own and (parent is None or is_public(parent))
        memo[sid] = res
        return res

    public = {sid for sid in by_id if is_public(sid)}

    # Reach edges.
    edges = defaultdict(set)
    for sid, ks in tops.items():
        edges[sid].update(ks)
    for sid, ks in supers.items():
        edges[sid].update(ks)
    for outer, ks in args.items():
        edges[outer].update(ks)
    for s in symbols:
        if s.get("parent") is not None and s["id"] in public:
            edges[s["parent"]].add(s["id"])

    # Reachability closure (>= 1 edge) from every public seed, by DFS per seed.
    def reach_from(seed):
        seen = set()
        stack = list(edges.get(seed, ()))
        while stack:
            n = stack.pop()
            if n in seen:
                continue
            seen.add(n)
            stack.extend(edges.get(n, ()))
        return seen

    q1 = set()
    q2 = set()
    q3 = set()
    q4 = set()
    ambiguous = 0
    for p in public:
        reached = reach_from(p)
        for n in reached:
            if n in by_id and n not in public:
                q2.add((p, n))
            o = origin.get(n)
            if o == "external":
                q3.add((p, n))
            elif o == "unknown":
                q4.add((p, n))
        for n in reached:
            if origin.get(n) in ("external", "unknown") and len(text_variants[n]) > 1:
                ambiguous += 1

    for i in public:
        if by_id[i]["kind"] not in INTERFACE_KINDS:
            continue
        for u in public:
            if i in tops.get(u, ()):
                q1.add((i, u))

    def rows_text(rows):
        return sorted((a, text[b]) for a, b in rows)

    result = {
        "symbols": len(symbols),
        "nodes": len(origin),
        "q1": sorted(q1),
        "q2": sorted(q2),
        "q3": rows_text(q3),
        "q4": rows_text(q4),
        "ambiguous_text_rows": ambiguous,
    }
    return snap.get("language", os.path.basename(path)), result


def check_clean(rows):
    for a, b in rows:
        for v in (a, b):
            if "\t" in v or "\n" in v:
                raise SystemExit(f"row contains a tab or newline: {a!r} {b!r}")


def main():
    os.makedirs(OUT, exist_ok=True)
    files = sorted(glob.glob(os.path.join(DATA, "*.json")))
    for path in files:
        lang = os.path.splitext(os.path.basename(path))[0]
        _, res = analyse(path)
        print(f"== {lang}: symbols={res['symbols']} nodes={res['nodes']} "
              f"ambiguous_text_rows={res['ambiguous_text_rows']}")
        for qn in ("q1", "q2", "q3", "q4"):
            rows = res[qn]
            check_clean(rows)
            with open(os.path.join(OUT, f"{lang}.{qn}.tsv"), "w", encoding="utf-8") as f:
                for a, b in rows:
                    f.write(f"{a}\t{b}\n")
            print(f"   {qn}: {len(rows)} rows")
    return 0


if __name__ == "__main__":
    sys.exit(main())
