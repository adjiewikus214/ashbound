#!/usr/bin/env python3
"""Generate the passive tree table for ashbound-core.

The tree is a radial graph in the style of a large action-RPG passive tree:

  - 3 class starts, at angles 90, 210 and 330 degrees, on a small inner ring.
  - 3 concentric rings per class sector (5 wedges per sector). Each wedge
    holds 3 nodes per ring: a small cluster that forks into a 3-node leaf
    cluster at its end, like the mini-clusters of the reference tree.
  - ring 2 has a few skipped nodes so the layout is not a perfect grid.
  - 5 cross-links per class: 2 along ring 0 between wedges, 2 along ring 1
    between wedges and 1 along ring 2.
  - 2 shared keystones at the border between each pair of classes (6 total),
    joined to the end node of the nearest wedge of each side.
  - 6 subclass wheels, one per subclass: a hub node plus a 6-node wheel.
    The hub is an Ascendancy node with no stats; it is the root of the wheel.

Node ids:
  start_<cls>                 class start (no point)
  <cls><wedge>_<ring>_<i>     ring node (wedge 0..4, ring 0..2, i 0..2)
  <cls>w<wedge>_leaf<k>       leaf-cluster node (k 1..3)
  key_<cls>_<n>               keystone (n 1..2)
  asc_<subclass>_hub          wheel hub
  asc_<subclass>_<0..5>       wheel node

Output: crates/ashbound-core/src/tables/nodes.rs
"""
import math
from pathlib import Path

CLASSES = ["Ironbound", "Shade", "Emberwright"]
PREFIX = {"Ironbound": "iro", "Shade": "sha", "Emberwright": "emb"}
WEDGES = 5
RINGS = 3
PER_RING = 3
SKIPPED = {(0, 1), (2, 1), (4, 2)}  # (wedge, ring) pairs left empty
RING_R = [300.0, 480.0, 660.0]
WEDGE_SPAN = 120.0 / WEDGES          # degrees per wedge
SECTOR = 120.0
# Global scale of all node stats. Tuned so the tier-12 curve guard stays valid.
SCALE = 1.6
START_ANGLE = [90.0, 210.0, 330.0]   # one per class

THEMES = [
    # (name, stats, text) for the 5 wedges of every class. Small numbers: the
    # tree is large, so the sums must stay near the old 150-node budget.
    ("Vitality", dict(flat_life=2.0, inc_life=1.0), "Life and body"),
    ("Fury", dict(inc_damage=1.5, flat_damage=0.3), "Damage"),
    ("Swiftness", dict(crit_chance=0.5, inc_speed=1.0), "Critical and speed"),
    ("Warding", dict(fire_res=0.8, cold_res=0.8, lightning_res=0.8), "Resistance"),
    ("Discipline", dict(inc_defence=1.5, inc_xp=1.0), "Defence and learning"),
]
# class flavour: one extra stat per class on every wedge
CLASS_EXTRA = {
    "Ironbound": ("flat_armour", 2.0),
    "Shade": ("inc_speed", 0.8),
    "Emberwright": ("inc_damage", 0.8),
}

KEYSTONES = [
    ("Cinder Pact", "Below half life, your damage grows.",
     dict(low_life_more=20.0, inc_life=3.0)),
    ("Swift Oath", "Strike first, and harder.",
     dict(inc_speed=6.0, crit_chance=2.0)),
]

SUBCLASSES = {
    "Ironbound": ["warden_of_ash", "cinder_knight"],
    "Shade": ["nightglass", "ruinwalker"],
    "Emberwright": ["ember_sage", "void_binder"],
}
WHEEL_STATS = [
    ("flat_life", 3.0), ("inc_damage", 2.0), ("inc_defence", 2.0),
    ("crit_mult", 4.0), ("inc_xp", 2.0), ("inc_life", 2.0),
]

HUB_R = 150.0      # subclass wheel hub distance from its class start
WHEEL_R = 62.0     # wheel radius
LEAF_R = 46.0      # leaf cluster radius


def stats_literal(d):
    if not d:
        return "Stats::ZERO"
    parts = ", ".join(f"{k}: {float(v):.1f}" for k, v in d.items())
    return f"Stats {{ {parts}, ..Stats::ZERO }}"


def polar(angle_deg, r):
    a = math.radians(angle_deg)
    return (round(r * math.cos(a), 1), round(-r * math.sin(a), 1))


def main():
    nodes = []      # (id, name, kind, start, [neighbours], stats, text, x, y)
    edges = {}      # id -> set of neighbours

    def add(nid, name, kind, start, stats, text, x, y):
        edges.setdefault(nid, set())
        nodes.append([nid, name, kind, start, stats, text, x, y])
        return nid

    def link(a, b):
        edges.setdefault(a, set()).add(b)
        edges.setdefault(b, set()).add(a)

    by_id = {}
    pos = {}

    # class starts and class base angles
    starts = {}
    for ci, cls in enumerate(CLASSES):
        p = PREFIX[cls]
        ang = START_ANGLE[ci]
        x, y = polar(ang, 60.0)
        sid = add(f"start_{p}", f"{cls} Start", "Normal", cls, {}, "You begin here.", x, y)
        starts[cls] = (sid, ang)
        pos[sid] = (x, y)

    # ring nodes
    ring_ids = {}
    for ci, cls in enumerate(CLASSES):
        p = PREFIX[cls]
        base = START_ANGLE[ci]
        extra_k, extra_v = CLASS_EXTRA[cls]
        for w in range(WEDGES):
            wa = base - SECTOR / 2 + WEDGE_SPAN * (w + 0.5)
            for r in range(RINGS):
                if (w, r) in SKIPPED:
                    continue
                # 3 nodes across the wedge, on the ring
                for i in range(PER_RING):
                    a = wa + (i - 1) * (WEDGE_SPAN * 0.22)
                    x, y = polar(a, RING_R[r])
                    mult = 1.0 + 0.15 * (r * 3 + i)
                    theme_name, theme_stats, theme_text = THEMES[w]
                    st = {k: round(v * SCALE * mult, 1) for k, v in theme_stats.items()}
                    st[extra_k] = round(st.get(extra_k, 0.0) + extra_v * SCALE, 1)
                    nid = f"{p}{w}_{r}_{i}"
                    add(nid, f"{cls} {theme_name} {r + 1}.{i + 1}", "Normal", None,
                        st, f"{theme_text}.", x, y)
                    by_id[nid] = st
                    pos[nid] = (x, y)
                    ring_ids[(cls, w, r, i)] = nid
                # links along the ring within the wedge
                for i in range(PER_RING - 1):
                    link(ring_ids[(cls, w, r, i)], ring_ids[(cls, w, r, i + 1)])
            # links from ring 0 to ring 1 and ring 1 to ring 2, same wedge
            for r in range(RINGS - 1):
                a0 = ring_ids.get((cls, w, r, 1))
                a1 = ring_ids.get((cls, w, r + 1, 1))
                if a0 and a1:
                    link(a0, a1)
                b0 = ring_ids.get((cls, w, r, 2))
                b1 = ring_ids.get((cls, w, r + 1, 2))
                if b0 and b1:
                    link(b0, b1)
            # ring 0 first node to the class start (one wedge touches the start)
            if w == 2 and (w, 0) not in SKIPPED:
                link(starts[cls][0], ring_ids[(cls, w, 0, 0)])

    # leaf clusters: each ring-0 wedge end forks into 3 leaves on ring 1
    for cls in CLASSES:
        p = PREFIX[cls]
        base = START_ANGLE[CLASSES.index(cls)]
        for w in range(WEDGES):
            if (w, 0) in SKIPPED:
                continue
            anchor = ring_ids[(cls, w, 0, 2)]
            wa = base - SECTOR / 2 + WEDGE_SPAN * (w + 0.5)
            anchor_xy = pos[anchor]
            # a small cluster at the wedge centre on ring 1
            cx, cy = polar(wa, RING_R[1] * 0.82)
            hub_id = f"{p}w{w}_hub"
            theme_name, theme_stats, theme_text = THEMES[w]
            add(hub_id, f"{cls} {theme_name} Cluster", "Normal", None,
                {k: round(v * SCALE * 1.1, 1) for k, v in theme_stats.items()},
                f"{theme_text}. The cluster centre.", cx, cy)
            pos[hub_id] = (cx, cy)
            link(anchor, hub_id)
            for k in range(3):
                la = wa + (k - 1) * 14.0
                lx, ly = cx + math.cos(math.radians(la)) * LEAF_R, cy - math.sin(math.radians(la)) * LEAF_R
                lid = f"{p}w{w}_leaf{k + 1}"
                add(lid, f"{cls} {theme_name} Leaf {k + 1}", "Normal", None,
                    {kk: round(vv * SCALE * 1.2, 1) for kk, vv in theme_stats.items()},
                    f"{theme_text}. Leaf of the cluster.", round(lx, 1), round(ly, 1))
                pos[lid] = (round(lx, 1), round(ly, 1))
                link(hub_id, lid)

    # cross-links: between wedges on the same ring, and to the next class
    for cls in CLASSES:
        p = PREFIX[cls]
        for r in (0, 1):
            for w in range(WEDGES - 1):
                if (w, r) in SKIPPED or (w + 1, r) in SKIPPED:
                    continue
                link(ring_ids[(cls, w, r, 2)], ring_ids[(cls, w + 1, r, 0)])
        # ring 2: one cross-link between the two wedges nearest the class
        # start, so an outer path can step across the border of its sector.
        a = ring_ids.get((cls, 2, 2, 2))
        b = ring_ids.get((cls, 3, 2, 0))
        if a and b:
            link(a, b)

    # keystones: two on each class's two borders, so 6 in total, each owned
    # by one class and linked to the nearest last-wedge node of that class.
    for ci, cls in enumerate(CLASSES):
        p = PREFIX[cls]
        # clockwise border (toward the next class) and counter-clockwise border
        for side_i, border in enumerate((START_ANGLE[ci] - SECTOR / 2, START_ANGLE[ci] + SECTOR / 2)):
            kname, ktext, kst = KEYSTONES[(ci + side_i) % 2]
            kid = f"key_{p}_{side_i + 1}"
            bx, by = polar(border, RING_R[2] + 90.0)
            kst_s = {k: round(v * SCALE, 1) for k, v in kst.items()}
            add(kid, f"{kname} ({cls})", "Keystone", None, kst_s, ktext, bx, by)
            pos[kid] = (bx, by)
            best, bd = None, 1e9
            for (c, w, r, i), nid in ring_ids.items():
                if c != cls or r != 2:
                    continue
                d = math.dist(pos[nid], (bx, by))
                if d < bd:
                    best, bd = nid, d
            if best:
                link(kid, best)

    # subclass wheels
    for ci, cls in enumerate(CLASSES):
        base = START_ANGLE[ci]
        sid = starts[cls][0]
        for si, sub in enumerate(SUBCLASSES[cls]):
            hub_angle = base + (si - 0.5) * 55.0
            hx, hy = polar(hub_angle, HUB_R)
            hub = f"asc_{sub}_hub"
            add(hub, f"{sub.replace('_', ' ').title()} Gate", "Ascendancy", None, {},
                f"The wheel gate of {sub.replace('_', ' ')}.", hx, hy)
            pos[hub] = (hx, hy)
            link(sid, hub)
            ring_ids_w = []
            for i, (key, val) in enumerate(WHEEL_STATS):
                a = hub_angle + i * 60.0
                wx, wy = hx + math.cos(math.radians(a)) * WHEEL_R, hy - math.sin(math.radians(a)) * WHEEL_R
                nid = f"asc_{sub}_{i}"
                add(nid, f"{sub.replace('_', ' ').title()} {i + 1}", "Ascendancy", None,
                    {key: round(val * SCALE * (1.0 + 0.2 * i), 1)}, f"Subclass passive for {sub}.", round(wx, 1), round(wy, 1))
                pos[nid] = (round(wx, 1), round(wy, 1))
                ring_ids_w.append(nid)
                link(hub, nid)
            for i in range(len(ring_ids_w)):
                link(ring_ids_w[i], ring_ids_w[(i + 1) % len(ring_ids_w)])

    # write the table
    out = []
    out.append(f"// Passive tree, {len(nodes)} nodes. Generated by tools/gen_nodes.py.")
    out.append("// Radial graph: 3 class starts, 3 rings of wedges with leaf clusters,")
    out.append("// 6 shared keystones and 6 subclass wheels.")
    out.append("&[")
    for nid, name, kind, start, stats, text, x, y in nodes:
        nbs = ", ".join(f'"{n}"' for n in sorted(edges.get(nid, set())))
        start_s = f"Some(Class::{start})" if start else "None"
        out.append(
            f'    PassiveNode {{ id: "{nid}", name: "{name}", node_kind: NodeKind::{kind}, '
            f'class_start: {start_s}, neighbours: &[{nbs}], stats: {stats_literal(stats)}, '
            f'text: "{text}", x: {x:.1f}, y: {y:.1f} }},'
        )
    out.append("]")
    path = Path(__file__).resolve().parents[1] / "crates/ashbound-core/src/tables/nodes.rs"
    path.write_text("\n".join(out) + "\n", encoding="utf-8")
    print(f"wrote {path} ({len(nodes)} nodes)")


if __name__ == "__main__":
    main()
