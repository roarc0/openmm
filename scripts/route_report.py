"""Offline inspection page for the paired route. Link to local captures in place."""
from html import escape
import json
import os
from urllib.parse import quote

HEADER = """<!doctype html>
<html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width">
<title>OpenMM · Route comparison</title>
<style>
body{background:#121819;color:#e4eceb;font:16px/1.5 system-ui;margin:3vw auto;width:94%;max-width:1850px}
h1,h2{letter-spacing:-.03em;margin-bottom:.3rem} a{color:#8edfcf}
nav{display:flex;flex-wrap:wrap;gap:1.2em;margin-bottom:2em}
section{border-top:1px solid #475456;margin:2em 0;scroll-margin:1em}
small,figcaption{color:#bad1ca} figure{margin:0} img{width:100%;image-rendering:pixelated}
.frames{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,340px),1fr));gap:12px}
table{width:100%;text-align:left;border-collapse:collapse;table-layout:fixed;margin:1em 0}
th,td{border-bottom:1px solid #303f40;padding:.45rem;overflow-wrap:anywhere}
td{font:14px/1.5 monospace}summary{cursor:pointer;color:#f5ca88;margin-top:.7em}
</style><body><small>OPENMM &nbsp; / &nbsp; MM6</small><h1>New Sorpigal to Castle Ironfist</h1>
"""


def write_page(out, original, candidate, rows, tolerance):
    parts = [HEADER, f'<p>RGB tolerance {tolerance} · <a href="report.json">Full JSON</a></p>', '<nav>']
    for row in rows:
        stage = row["stage"]
        parts.append(f'<a href="#{stage}">{stage.replace("-", " ").title()}</a>')
    parts.append('</nav>')
    for number, row in enumerate(rows, 1):
        stage = row["stage"]
        parts.append(f'<section id="{stage}"><h2>{number:02} · {stage.replace("-", " ").title()}</h2>')
        parts.append(f'<small>{escape(row["source"])} · {escape(row["original"]["map"])}</small>')
        if pixels := row.get("pixels"):
            stats = [f'{label} {pixels[key]["changed_percent"]:.2f}%' for label, key in
                     [("Scene", "scene"), ("HUD", "hud")]]
            parts.append('<p>Changed pixels &nbsp; ' + ' · '.join(stats) + '</p><div class="frames">')
            for label, folder in [("Original", original), ("OpenMM", candidate), ("Difference", out)]:
                link = quote(os.path.relpath(folder / f"{stage}.png", out))
                parts.append(f'<figure><figcaption>{label}</figcaption><a href="{link}">'
                             f'<img src="{link}" alt="{stage} {label}"></a></figure>')
            parts.append('</div>')
        differences = row["differences"]
        parts.append(f'<details open><summary>{len(differences)} state differences</summary>')
        if differences:
            parts.append('<table><tr><th>Field</th><th>Original</th><th>OpenMM</th></tr>')
            for delta in differences:
                cells = [escape(delta["field"]), escape(json.dumps(delta["original"])),
                         escape(json.dumps(delta["openmm"]))]
                parts.append('<tr><td>' + '</td><td>'.join(cells) + '</td></tr>')
            parts.append('</table>')
        parts.append('</details></section>')
    (out / "index.html").write_text("\n".join(parts) + "</body></html>", encoding="utf-8")
