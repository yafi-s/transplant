#!/usr/bin/env python3
"""Draw demo.svg from one recorded wake: what the model had written when it was frozen, what CRIU alone makes of it, and how it goes on with transplant.
usage: picture.py WAKE.txt OUT.svg     (WAKE.txt is what demo/wake.sh prints; nothing in the picture is made up but the pace)"""
import html, re, sys, textwrap
rec = open(sys.argv[1], encoding='utf8', errors='replace').read()
get = lambda p: re.search(p, rec, re.S)[1]
short = lambda c: re.sub(r'\(R\)|\(TM\)| CPU| Processor| \d+-Core', '', c).strip().replace('INTEL XEON PLATINUM', 'Intel Xeon Platinum')
source, target = short(get(r'--- frozen on: (.*?)\n')), short(get(r'--- waking on: (.*?)\n'))
before, after = get(r'--- frozen mid-sentence after: \.\.\.(.*?)\n--- CRIU'), get(r'--- it went on:\n(.*?)\n--- \d+ new bytes')
count, same = get(r'--- (\d+) new bytes'), 'IDENTICAL' in rec
assert same, 'this wake did not go on like the original'
assert re.search(r'--- CRIU alone: dead.*invalid opcode', rec), 'the record does not show what CRIU alone did'
W, H, EM, LH, T = 1000, 452, 8.43, 21, 19.0      # width, height, width of a character, height of a line, seconds
before = re.sub(r'\s+', ' ', re.sub(r'^.*assistant\s', '', before, flags=re.S)).strip('\n'); after = re.sub(r'\s+', ' ', after)
def wrap(text, cols, start=0):                    # lines of (text, column of the first character)
    out, line, col = [], '', start
    for w in re.findall(r' ?[^ ]+| ', text):
        if col + len(line) + len(w.rstrip()) > cols: out.append((line, col)); line, col, w = '', 0, w.lstrip()
        line += w
    return out + [(line, col)]
box = lambda x, y, w, h, title, sub, colour: f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="8" fill="#0d1117" stroke="{colour}" stroke-opacity=".55"/><text x="{x + 16}" y="{y + 26}" class="t">{title}</text><text x="{x + 16}" y="{y + 45}" class="s">{html.escape(sub)}</text>'
ident = 0; defs, body = [], []
def typed(lines, x, y, t0, t1, cls):              # appear from left to right between t0 and t1; complete where nothing moves
    global ident
    total = sum(len(l) for l, _ in lines) or 1; done = 0
    for n, (l, col) in enumerate(lines):
        a, b = t0 + (t1 - t0) * done / total, t0 + (t1 - t0) * (done + len(l)) / total; done += len(l); w = len(l) * EM + 4; ident += 1; b = max(b, a + .02)
        defs.append(f'<clipPath id="c{ident}"><rect x="{x + col * EM - 1:.1f}" y="{y + n * LH - 16}" width="{w:.1f}" height="{LH + 2}"><animate attributeName="width" dur="{T}s" repeatCount="indefinite" values="0;0;{w:.1f};{w:.1f}" keyTimes="0;{a / T:.4f};{b / T:.4f};1"/></rect></clipPath>')
        body.append(f'<text x="{x + col * EM:.1f}" y="{y + n * LH}" class="{cls}" clip-path="url(#c{ident})" xml:space="preserve" textLength="{len(l.rstrip()) * EM:.1f}">{html.escape(l.rstrip())}</text>')
def shown(t, s): body.append(f'<g>{s}<animate attributeName="opacity" dur="{T}s" repeatCount="indefinite" calcMode="discrete" values="0;1" keyTimes="0;{t / T:.4f}"/></g>')
cols = int((460 - 32) / EM); left = wrap(before[-cols * 12:], cols)[-12:]; left[0] = (left[0][0].lstrip(), 0); tail = wrap(before[-cols * 3:], cols)[-2:]; tail[0] = (tail[0][0].lstrip(), 0); last = tail[-1]
body.append(box(20, 20, 460, 412, 'Language model on a server with AVX-512', source, '#58a6ff')); typed(left, 36, 98, .3, 6.2, 'w')
shown(6.6, f'<rect x="20" y="20" width="460" height="412" rx="8" fill="#58a6ff" fill-opacity=".10" stroke="#58a6ff" stroke-width="2"/><rect x="36" y="388" width="250" height="28" rx="14" fill="#58a6ff"/><text x="161" y="407" class="b" text-anchor="middle">frozen in mid-sentence</text>')
body.append(box(520, 20, 460, 146, 'Woken by CRIU alone', target + ', no AVX-512', '#f85149'))
body.append(box(520, 182, 460, 250, 'Woken by transplant', 'the same snapshot on the same machine', '#3fb950'))
for y in (98, 260): shown(7.6, ''.join(f'<text x="{536 + c * EM:.1f}" y="{y + n * LH}" class="d" xml:space="preserve" textLength="{len(l.rstrip()) * EM:.1f}">{html.escape(l.rstrip())}</text>' for n, (l, c) in enumerate(tail)))
shown(8.6, f'<text x="536" y="{98 + LH * 2 + 6}" class="r">Illegal instruction. The process is dead.</text>')
more = wrap(after, cols, last[1] + len(last[0])); keep = 6 - len(tail) + 1; more = more[:keep]
typed(more, 536, 260 + LH * (len(tail) - 1), 8.6, 15.2, 'g')
shown(15.8, f'<text x="536" y="417" class="g2">{int(count):,} more bytes, all equal to what the original wrote</text>')
open(sys.argv[2], 'w', encoding='utf8', newline='\n').write(f'''<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {W} {H}" width="{W}" height="{H}" role="img" aria-label="A language model frozen in mid-sentence on a server with AVX-512: CRIU alone cannot wake it on a CPU without, transplant finishes the sentence.">
<!-- Drawn by demo/picture.py from the record of a real wake. Only the pace is not the real one. -->
<style>text{{font:14px ui-monospace,SFMono-Regular,Menlo,Consolas,"DejaVu Sans Mono",monospace}}.t{{font:600 15px system-ui,-apple-system,"Segoe UI",sans-serif;fill:#f0f6fc}}.s{{font:12.5px system-ui,-apple-system,"Segoe UI",sans-serif;fill:#9198a1}}.b{{font:600 13px system-ui,-apple-system,"Segoe UI",sans-serif;fill:#0d1117}}.w{{fill:#e6edf3}}.d{{fill:#8b949e}}.g{{fill:#7ee787}}.g2{{font:600 13.5px system-ui,-apple-system,"Segoe UI",sans-serif;fill:#3fb950}}.r{{fill:#ff7b72;font-weight:600}}</style>
<defs>{"".join(defs)}</defs>
<rect width="{W}" height="{H}" rx="12" fill="#010409"/>
{chr(10).join(body)}
</svg>
''')
