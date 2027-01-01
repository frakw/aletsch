#!/usr/bin/env python3
"""Draws assets/demo.svg: an animated picture of how aletsch reads a chat.

Everything in it is made up: the chat, the names, the messages. The window only looks like a
chat app. The animation is plain CSS inside the SVG, so it plays wherever an SVG is shown as
a picture (a README, a web page) without any script.

It tells what happens without words, one look at the chat after the other:
  1 the chat is moved back              (the list slides, the first sign lights up)
  2 the app says what its rows are      (frames around the rows)
  3 what was read before is found again (green frames, and green marks beside their lines)
  4 the new lines are written           (each new row flies over as a bar, the bar below grows)

    python3 assets/make_demo.py
"""
from html import escape
from pathlib import Path

TERRA = "#b86248"
GREEN = "#3fa35b"

# the chat, oldest first: (kind, sender, text, time)
CHAT = [
    ("date", "", "2026/03/13（五）", ""),
    ("in", "Mia", "這週六去合歡山，有人要一起嗎？", "20:41"),
    ("in", "Leo", "我可以！幾點集合", "20:43"),
    ("me", "", "算我一個", "20:44"),
    ("in", "Mia", "早上 6:30 台中高鐵站", "20:45"),
    ("in", "小安", "我開車，可以載三個人", "20:47"),
    ("me", "", "太好了，謝謝小安", "20:48"),
    ("in", "Leo", "要帶冰爪嗎", "20:52"),
    ("in", "Mia", "不用，這週沒有積雪", "20:53"),
    ("date", "", "2026/03/14（六）", ""),
    ("in", "小安", "我到了，白色休旅車", "06:22"),
    ("me", "", "馬上到，再兩分鐘", "06:24"),
    ("in", "Leo", "塞車中 sorry 晚 5 分鐘", "06:26"),
    ("in", "Mia", "沒關係，慢慢來", "06:27"),
    ("photo", "Mia", "照片", "10:05"),
    ("in", "Mia", "主峰雲海超美", "10:06"),
    ("me", "", "這張拍得太好了吧", "10:08"),
    ("in", "Leo", "下山吃清境的擺夷料理？", "12:30"),
    ("in", "小安", "+1 我餓了", "12:31"),
    ("date", "", "2026/03/15（日）", ""),
    ("in", "Mia", "照片都放相簿了，大家記得下載", "09:12"),
    ("me", "", "收到，謝謝大家", "09:15"),
    ("in", "Leo", "下次去雪山 Xueshan！", "09:20"),
]
AVATAR = {"Mia": "#e9a23b", "Leo": "#5b8def", "小安": "#b86248"}

# the window
WIN = (20, 20, 560, 520)
SIDE = 150
LIST = (WIN[0] + SIDE, 96, WIN[2] - SIDE, 404)  # x, y, width, height
STEP = LIST[3] // 2
PERIOD = 4.0  # seconds for one look
HOLD = 4.5


def width_of(text, size):
    return sum(size if ord(ch) > 0x2E80 else size * 0.56 for ch in text)


def rows():
    """The rows of the chat with where they are in the list's contents."""
    out, y, before = [], 12, None
    for index, (kind, sender, text, time) in enumerate(CHAT):
        named = kind in ("in", "photo") and sender != before
        if kind == "date":
            height = 34
        elif kind == "photo":
            height = 112 + (16 if named else 0)
        else:
            height = 40 + (16 if named else 0)
        out.append(dict(i=index, kind=kind, sender=sender, text=text, time=time,
                        y=y, h=height, named=named))
        y += height
        before = sender if kind in ("in", "photo") else None
    return out, y + 10


# when, within one look, each thing happens (seconds)
SCROLL, TREE, JOIN, WRITE = 0.0, 0.8, 1.6, 2.5


def main():
    all_rows, total = rows()
    lx, ly, lw, lh = LIST
    start = ly + lh - total  # the newest message at the lower edge
    offsets = [start]
    while offsets[-1] < ly:
        offsets.append(min(offsets[-1] + STEP, ly))
    steps = len(offsets)
    whole = steps * PERIOD + HOLD
    css, body, over = [], [], []
    still = 2 * PERIOD + 2.2
    count = [0]

    def at(seconds):
        return f"{max(0.0, min(99.0, seconds / whole * 100)):.2f}%"

    def play(frames, extra=""):
        """Frames are (seconds, css); before the first the first holds, after the last the last."""
        count[0] += 1
        name = f"k{count[0]}"
        text = f"0%{{{frames[0][1]}}}"
        for seconds, look in frames:
            text += f"{at(seconds)}{{{look}}}"
        text += f"100%{{{frames[-1][1]}}}"
        css.append(f"@keyframes {name}{{{text}}}")
        return f'style="{frames[0][1]};animation:{name} {whole:.2f}s linear infinite;{extra}"'

    def shown(seconds, to=1.0):
        return play([(seconds, "opacity:0"), (seconds + 0.2, f"opacity:{to}")])

    for row in all_rows:
        row["looks"] = [
            k for k, off in enumerate(offsets)
            if row["y"] + off >= ly - 0.5 and row["y"] + row["h"] + off <= ly + lh + 0.5
        ]
        row["step"] = row["looks"][0]

    # ---- the sheet the chat is written on (right)
    px, py, pw, ph = 600, 20, 380, 520
    sheet_top = py + 112
    line_h = 16.8
    mono = 'font-family="ui-monospace,Menlo,monospace"'

    # ---- 1: the chat is moved back
    frames = [(0, f"transform:translateY({offsets[0]}px)")]
    for k in range(1, steps):
        begin = k * PERIOD + SCROLL
        frames.append((begin, f"transform:translateY({offsets[k - 1]}px)"))
        frames.append((begin + 0.6, f"transform:translateY({offsets[k]}px)"))
    scroll = play(frames, "animation-timing-function:cubic-bezier(.3,.1,.3,1)")

    inner = []
    for n, row in enumerate(all_rows):
        y, h, kind = row["y"], row["h"], row["kind"]
        began = row["step"] * PERIOD
        order = sum(1 for other in all_rows if other["step"] == row["step"] and other["y"] < y)
        on_screen = y + offsets[row["step"]]  # where the row is when it is looked at
        fly_at = began + WRITE + order * 0.05
        if kind == "date":
            w = width_of(row["text"], 11) + 22
            inner.append(
                f'<rect x="{lx + lw / 2 - w / 2:.1f}" y="{y + 7}" width="{w:.1f}" height="20" rx="10" fill="#000" opacity=".22"/>'
                f'<text x="{lx + lw / 2}" y="{y + 21}" font-size="11" fill="#fff" text-anchor="middle">{escape(row["text"])}</text>'
            )
        elif kind == "me":
            w = width_of(row["text"], 13) + 24
            x = lx + lw - 14 - w
            inner.append(
                f'<rect x="{x:.1f}" y="{y + 6}" width="{w:.1f}" height="28" rx="14" fill="#a8e77e"/>'
                f'<text x="{x + 12:.1f}" y="{y + 25}" font-size="13" fill="#1c1c1c">{escape(row["text"])}</text>'
                f'<text x="{x - 6:.1f}" y="{y + 32}" font-size="9" fill="#fff" text-anchor="end">{row["time"]}</text>'
            )
        else:
            top = y + (20 if row["named"] else 4)
            if row["named"]:
                inner.append(
                    f'<circle cx="{lx + 26}" cy="{y + 22}" r="14" fill="{AVATAR[row["sender"]]}"/>'
                    f'<text x="{lx + 26}" y="{y + 26}" font-size="11" fill="#fff" text-anchor="middle">{escape(row["sender"][0])}</text>'
                    f'<text x="{lx + 48}" y="{y + 15}" font-size="10.5" fill="#fff">{escape(row["sender"])}</text>'
                )
            if kind == "photo":
                inner.append(
                    f'<rect x="{lx + 48}" y="{top}" width="150" height="100" rx="12" fill="#dfe9f3"/>'
                    f'<path d="M{lx + 48} {top + 100} l46 -52 l34 34 l22 -20 l48 38 z" fill="#b9cde0"/>'
                    f'<circle cx="{lx + 166}" cy="{top + 26}" r="11" fill="#fff"/>'
                    f'<text x="{lx + 204}" y="{top + 96}" font-size="9" fill="#fff">{row["time"]}</text>'
                )
            else:
                w = width_of(row["text"], 13) + 24
                inner.append(
                    f'<rect x="{lx + 48}" y="{top}" width="{w:.1f}" height="28" rx="14" fill="#fff"/>'
                    f'<text x="{lx + 60}" y="{top + 19}" font-size="13" fill="#1c1c1c">{escape(row["text"])}</text>'
                    f'<text x="{lx + 54 + w:.1f}" y="{top + 24}" font-size="9" fill="#fff">{row["time"]}</text>'
                )

        # 2: the frame the app tells for the row, at every look it is in view
        frames, again = [(0, "opacity:0")], [(0, "opacity:0")]
        for k in row["looks"]:
            look = k * PERIOD
            place = sum(1 for other in all_rows if k in other["looks"] and other["y"] < y)
            told = look + TREE + place * 0.05
            gone = look + (WRITE + 0.35 if k == row["step"] else JOIN + 0.1)
            frames += [(told, "opacity:0"), (told + 0.15, "opacity:1"), (gone, "opacity:1"), (gone + 0.25, "opacity:0")]
            if k != row["step"]:
                # 3: it was read before, so the two looks are joined there
                again += [(look + JOIN, "opacity:0"), (look + JOIN + 0.2, "opacity:1"),
                          (look + WRITE, "opacity:1"), (look + WRITE + 0.3, "opacity:0")]
        place = f'x="{lx + 5}" y="{y + 2}" width="{lw - 10}" height="{h - 4}" rx="6"'
        inner.append(f'<rect {play(frames)} {place} fill="{TERRA}" fill-opacity=".14" stroke="{TERRA}" stroke-width="1.8"/>')

        # ---- over on the sheet: the row's line
        line_y = sheet_top + n * line_h
        if len(again) > 1:
            inner.append(f'<rect {play(again)} {place} fill="{GREEN}" fill-opacity=".24" stroke="{GREEN}" stroke-width="2.2"/>')
            body.append(f'<rect {play(again)} x="{px + 6}" y="{line_y - 12:.1f}" width="{pw - 12}" height="{line_h}" rx="3" '
                        f'fill="{GREEN}" fill-opacity=".38"/>')
        row_mid = on_screen + h / 2
        # 4: the bar that flies over from the frame
        fly = play([
            (fly_at, f"opacity:0;transform:translate({lx + lw / 2 - 60}px,{row_mid:.1f}px)"),
            (fly_at + 0.1, f"opacity:1;transform:translate({lx + lw / 2 - 60}px,{row_mid:.1f}px)"),
            (fly_at + 0.65, f"opacity:1;transform:translate({px + 18}px,{line_y - 9:.1f}px)"),
            (fly_at + 0.8, f"opacity:0;transform:translate({px + 18}px,{line_y - 9:.1f}px)"),
        ], "animation-timing-function:cubic-bezier(.5,0,.2,1)")
        over.append(f'<rect {fly} width="120" height="10" rx="5" fill="{TERRA}"/>')
        style = shown(fly_at + 0.65)
        if kind == "date":
            body.append(f'<text {style} x="{px + 18}" y="{line_y:.1f}" font-size="10.5" fill="#8d8078" {mono}>{escape(row["text"])}</text>')
        else:
            who = row["sender"] or "我"
            text = f'[{row["text"]}]' if kind == "photo" else row["text"]
            body.append(
                f'<text {style} x="{px + 18}" y="{line_y:.1f}" font-size="10.5" {mono}>'
                f'<tspan fill="#8d8078">{row["time"]}</tspan> <tspan fill="#e0a58f">{escape(who)}</tspan> '
                f'<tspan fill="#f3ebe6">{escape(text)}</tspan></text>'
            )

    # ---- the window
    win = []
    wx, wy, ww, wh = WIN
    win.append(f'<rect x="{wx}" y="{wy}" width="{ww}" height="{wh}" rx="12" fill="#fff" stroke="#d9d2cc"/>')
    win.append(f'<path d="M{wx} {wy + 36} v-24 a12 12 0 0 1 12 -12 h{ww - 24} a12 12 0 0 1 12 12 v24 z" fill="#ecebea"/>')
    for n, colour in enumerate(("#ff5f57", "#febc2e", "#28c840")):
        win.append(f'<circle cx="{wx + 18 + n * 18}" cy="{wy + 18}" r="5.5" fill="{colour}"/>')
    win.append(f'<rect x="{wx}" y="{wy + 36}" width="{SIDE}" height="{wh - 36 - 12}" fill="#f6f6f6"/>')
    win.append(f'<path d="M{wx} {wy + wh - 12} h{SIDE} v12 h-{SIDE - 12} a12 12 0 0 1 -12 -12 z" fill="#f6f6f6"/>')
    for n in range(7):
        top = wy + 50 + n * 58
        shade = "#e7efe4" if n == 1 else "none"
        win.append(f'<rect x="{wx}" y="{top - 8}" width="{SIDE}" height="58" fill="{shade}"/>')
        win.append(f'<circle cx="{wx + 28}" cy="{top + 20}" r="17" fill="#dcdcdc"/>')
        win.append(f'<rect x="{wx + 54}" y="{top + 9}" width="{52 + (n * 17) % 30}" height="8" rx="4" fill="#cfcfcf"/>')
        win.append(f'<rect x="{wx + 54}" y="{top + 25}" width="{72 - (n * 13) % 28}" height="7" rx="3.5" fill="#e2e2e2"/>')
    win.append(f'<rect x="{lx}" y="{wy + 36}" width="{lw}" height="40" fill="#fff"/>')
    win.append(f'<text x="{lx + 16}" y="{wy + 61}" font-size="14" font-weight="600" fill="#222">週末登山社 (4)</text>')
    win.append(f'<rect x="{lx}" y="{ly}" width="{lw}" height="{lh}" fill="#a9c1dc"/>')
    win.append(f'<clipPath id="list"><rect x="{lx}" y="{ly}" width="{lw}" height="{lh}"/></clipPath>')
    win.append(f'<g clip-path="url(#list)"><g {scroll}>{"".join(inner)}</g></g>')
    win.append(f'<path d="M{lx} {ly + lh} h{lw} v{wy + wh - ly - lh - 12} a12 12 0 0 1 -12 12 h-{lw - 12} z" fill="#fff"/>')
    win.append(f'<rect x="{lx + 14}" y="{ly + lh + 10}" width="{lw - 28}" height="20" rx="10" fill="#f0f0f0"/>')
    # while the rows are looked at, everything but the messages steps back
    frames = [(0, "opacity:0")]
    for k in range(steps):
        frames += [(k * PERIOD + TREE - 0.2, "opacity:0"), (k * PERIOD + TREE, "opacity:.42"),
                   (k * PERIOD + WRITE, "opacity:.42"), (k * PERIOD + WRITE + 0.4, "opacity:0")]
    dim = play(frames)
    win.append(
        f'<path {dim} fill="#1f1b1a" fill-rule="evenodd" d="M{wx} {wy + 12} a12 12 0 0 1 12 -12 h{ww - 24} a12 12 0 0 1 12 12 v{wh - 24} '
        f'a12 12 0 0 1 -12 12 h-{ww - 24} a12 12 0 0 1 -12 -12 z M{lx} {ly} v{lh} h{lw} v-{lh} z"/>'
    )
    # the wheel that moves the list
    frames = [(0, "opacity:0;transform:translateY(0)")]
    for k in range(1, steps):
        begin = k * PERIOD + SCROLL
        frames += [(begin - 0.05, "opacity:0;transform:translateY(0)"), (begin, "opacity:1;transform:translateY(0)"),
                   (begin + 0.55, "opacity:1;transform:translateY(46px)"), (begin + 0.7, "opacity:0;transform:translateY(46px)")]
    wheel = play(frames)
    win.append(
        f'<g {wheel}><rect x="{lx + lw - 30}" y="{ly + lh / 2 - 46}" width="20" height="46" rx="10" fill="#1f1b1a" opacity=".55"/>'
        f'<path d="M{lx + lw - 25} {ly + lh / 2 - 20} l5 6 l5 -6" fill="none" stroke="#fff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>'
        f'<path d="M{lx + lw - 25} {ly + lh / 2 - 32} l5 6 l5 -6" fill="none" stroke="#fff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" opacity=".6"/></g>'
    )

    # ---- the sheet
    sheet = [f'<rect x="{px}" y="{py}" width="{pw}" height="{ph}" rx="12" fill="#1f1b1a"/>']
    # four signs, one for each thing that happens, lit while it does
    signs = [
        (SCROLL, TREE - 0.1, '<path d="M-7 -6 l7 7 l7 -7 M-7 3 l7 7 l7 -7" fill="none" stroke="#fff" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"/>'),
        (TREE, JOIN - 0.1, '<path d="M-9 -8 h8 v6 h-8 z M1 3 h8 v6 h-8 z M-5 -2 v8 h6" fill="none" stroke="#fff" stroke-width="2" stroke-linejoin="round"/>'),
        (JOIN, WRITE - 0.1, '<path d="M-10 -10 h13 v13 h-13 z M-3 -3 h13 v13 h-13 z" fill="none" stroke="#fff" stroke-width="2.2" stroke-linejoin="round"/>'),
        (WRITE, PERIOD - 0.05, '<path d="M-7 -10 h9 l5 5 v15 h-14 z M-3 -1 h6 M-3 4 h6" fill="none" stroke="#fff" stroke-width="2" stroke-linejoin="round" stroke-linecap="round"/>'),
    ]
    gap = (pw - 36) / len(signs)
    for n, (begin, end, drawing) in enumerate(signs):
        cx, cy = px + 18 + gap * n + gap / 2, py + 40
        frames = [(0, "opacity:.16")]
        for k in range(steps):
            if k == 0 and n in (0, 2):
                continue  # the first look needs no moving, and has nothing to be joined to
            frames += [(k * PERIOD + begin - 0.1, "opacity:.16"), (k * PERIOD + begin + 0.05, "opacity:1"),
                       (k * PERIOD + end, "opacity:1"), (k * PERIOD + end + 0.15, "opacity:.16")]
        frames.append((steps * PERIOD + 0.2, "opacity:.16"))
        colour = [TERRA, TERRA, GREEN, "#8a7ad6"][n]
        sheet.append(
            f'<g {play(frames)}><rect x="{cx - gap / 2 + 5:.1f}" y="{cy - 22}" width="{gap - 10:.1f}" height="44" rx="12" fill="{colour}"/>'
            f'<g transform="translate({cx:.1f},{cy})">{drawing}</g></g>'
        )
        if n:
            sheet.append(f'<path d="M{cx - gap / 2 - 3:.1f} {cy - 4} l4 4 l-4 4" fill="none" stroke="#6f625b" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>')
    # how much of the chat is written
    frames = [(0, "transform:scaleX(0)")]
    for k in range(steps):
        frames += [(k * PERIOD + WRITE, f"transform:scaleX({k / steps:.3f})"),
                   (k * PERIOD + WRITE + 1.1, f"transform:scaleX({(k + 1) / steps:.3f})")]
    bar = play(frames, "transform-box:fill-box;transform-origin:left center")
    sheet.append(f'<rect x="{px + 18}" y="{py + 76}" width="{pw - 36}" height="5" rx="2.5" fill="#3a322f"/>')
    sheet.append(f'<rect {bar} x="{px + 18}" y="{py + 76}" width="{pw - 36}" height="5" rx="2.5" fill="#8a7ad6"/>')
    # done: the file with a tick
    finished = steps * PERIOD + 0.3
    style = play([(finished, "opacity:0;transform:scale(.4)"), (finished + 0.25, "opacity:1;transform:scale(1.15)"),
                  (finished + 0.45, "opacity:1;transform:scale(1)")], "transform-box:fill-box;transform-origin:center")
    fx, fy = px + pw / 2 - 23, py + ph / 2 - 20
    veil = play([(finished - 0.1, "opacity:0"), (finished + 0.3, "opacity:.72")])
    sheet_end = (
        f'<rect {veil} x="{px}" y="{py + 96}" width="{pw}" height="{ph - 96}" rx="12" fill="#1f1b1a"/>'
        f'<g {style}><g transform="translate({fx + 23:.1f},{fy + 33}) scale(1.7) translate({-fx - 23:.1f},{-fy - 33})">'
        f'<path d="M{fx} {fy} h30 l16 16 v50 h-46 z" fill="#f3ebe6"/><path d="M{fx + 30} {fy} v16 h16 z" fill="#cbbdb4"/>'
        f'<path d="M{fx + 8} {fy + 26} h26 M{fx + 8} {fy + 34} h30 M{fx + 8} {fy + 42} h18" stroke="#b9aaa0" stroke-width="2.4" stroke-linecap="round"/>'
        f'<circle cx="{fx + 42}" cy="{fy + 60}" r="13" fill="{GREEN}"/>'
        f'<path d="M{fx + 36} {fy + 60} l4.5 5 l8 -9.5" fill="none" stroke="#fff" stroke-width="2.8" stroke-linecap="round" stroke-linejoin="round"/></g></g>'
    )

    # For those who asked for less motion: one picture, in which two looks are being joined.
    css.append(f"@media(prefers-reduced-motion:reduce){{*{{animation-play-state:paused!important;animation-delay:-{still:.2f}s!important}}}}")
    css.append("@keyframes round{0%{opacity:0}1.5%,97.5%{opacity:1}100%{opacity:0}}")
    svg = (
        '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1000 560" '
        'font-family="-apple-system,BlinkMacSystemFont,\'Segoe UI\',\'PingFang TC\',\'Microsoft JhengHei\',\'Noto Sans TC\',sans-serif" '
        'role="img" aria-label="aletsch scrolls through a LINE chat, reads the messages, matches overlapping '
        'sections and saves the conversation as text files">'
        f'<defs><style>{"".join(css)}</style></defs>'
        '<rect width="1000" height="560" rx="16" fill="#f7f2ee"/>'
        f'<g style="animation:round {whole:.2f}s linear infinite">{"".join(win)}{"".join(sheet)}{"".join(body)}{sheet_end}{"".join(over)}</g></svg>\n'
    )
    out = Path(__file__).with_name("demo.svg")
    out.write_text(svg, encoding="utf-8")
    print(f"{out.name}: {len(svg) // 1024} KB, {steps} looks, {whole:.1f} s a round")


if __name__ == "__main__":
    main()
