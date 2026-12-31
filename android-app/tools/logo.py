#!/usr/bin/env python3
"""Makes res/drawable/logo.xml and icon_front.xml, the logo as Android draws it, from
../assets/logo.svg. To be run again when the logo changes:

    python3 tools/logo.py ../assets/logo.svg res/drawable
"""
import re
import sys
import xml.etree.ElementTree as ET

SVG = "{http://www.w3.org/2000/svg}"
K = 0.5522847  # how far the handles of a quarter of a circle reach


def number(value):
    return ("%.1f" % value).rstrip("0").rstrip(".")


def ellipse(cx, cy, rx, ry):
    x, y = rx * K, ry * K
    return ("M%s C%s C%s C%s C%s Z" % tuple(" ".join(map(str, points)) for points in (
        (cx, cy - ry),
        (cx + x, cy - ry, cx + rx, cy - y, cx + rx, cy),
        (cx + rx, cy + y, cx + x, cy + ry, cx, cy + ry),
        (cx - x, cy + ry, cx - rx, cy + y, cx - rx, cy),
        (cx - rx, cy - y, cx - x, cy - ry, cx, cy - ry))))


def shapes(element, disc):
    """(path, its attributes, whether it is of the disc itself) of all that is drawn."""
    for one in element:
        if one.tag == SVG + "g":
            yield from shapes(one, disc)
        elif one.tag == SVG + "circle":
            r = float(one.get("r"))
            yield ellipse(float(one.get("cx")), float(one.get("cy")), r, r), one.attrib, r == disc
        elif one.tag == SVG + "ellipse":
            yield ellipse(*(float(one.get(name)) for name in ("cx", "cy", "rx", "ry"))), one.attrib, False
        elif one.tag == SVG + "path":
            yield one.get("d"), one.attrib, False


def moved(path, by):
    """The path with every number moved by `by`: it has only absolute M, L, C and Z."""
    assert not set(re.findall("[a-zA-Z]", path)) - set("MLCZ"), path
    return re.sub(r"-?\d+(\.\d+)?", lambda found: number(float(found.group()) + by), path)


def vector(root, side, units, whole):
    """`units` of the drawing, about its middle, in a square of `side` dp."""
    by = units / 2 - 256
    out = ['<?xml version="1.0" encoding="utf-8"?>', "<!-- Made by tools/logo.py from assets/logo.svg. -->",
           '<vector xmlns:android="http://schemas.android.com/apk/res/android"',
           '    android:width="%ddp" android:height="%ddp"' % (side, side),
           '    android:viewportWidth="%d" android:viewportHeight="%d">' % (units, units)]
    if whole:
        out += ["    <group>", '        <clip-path android:pathData="%s" />' % moved(ellipse(256, 256, 240, 240), by)]
    for path, look, disc in shapes(root, 240):
        if disc and not whole:
            continue
        ring = disc and look.get("fill") == "none"
        if ring:
            out.append("    </group>")
        parts = ['android:pathData="%s"' % moved(path, by)]
        if look.get("fill", "none") != "none":
            parts.append('android:fillColor="%s"' % look["fill"])
        if "stroke" in look:
            parts += ['android:strokeColor="%s"' % look["stroke"], 'android:strokeWidth="%s"' % look["stroke-width"]]
            if look.get("stroke-linecap") == "round":
                parts.append('android:strokeLineCap="1"')
            if look.get("stroke-linejoin") == "round":
                parts.append('android:strokeLineJoin="1"')
        if "opacity" in look:
            parts.append('android:fillAlpha="%s"' % look["opacity"])
        out.append("    <path %s />" % " ".join(parts))
    out.append("</vector>\n")
    return "\n".join(out)


root = ET.parse(sys.argv[1]).getroot()
# The logo as it is, and the bear with its mountains for the icon: a launcher cuts the middle
# 72 of 108 out of it in a shape of its own, which takes the place of the disc.
open(sys.argv[2] + "/logo.xml", "w").write(vector(root, 72, 512, True))
open(sys.argv[2] + "/icon_front.xml", "w").write(vector(root, 108, 660, False))
