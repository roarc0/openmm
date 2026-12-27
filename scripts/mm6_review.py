"""Review matching Classic MM6 PNGs in original/ and openmm/ under a capture directory."""
import argparse
from html import escape
import json
from pathlib import Path

from PIL import Image, ImageStat

import visual

REGIONS = {
    "Scene": visual.CLASSIC_SCENE,
    "Minimap": (480, 25, 632, 140),
    "Controls": (480, 148, 632, 469),
    "Party": (8, 372, 468, 472),
    "Message": (8, 352, 468, 372),
}


def pairs(root):
    sides = [set(p.name for p in (root / side).glob("*.png") if p.is_file())
             for side in ("original", "openmm")]
    if unmatched := sides[0] ^ sides[1]:
        raise ValueError(f"Unpaired screenshots: {', '.join(sorted(unmatched))}")
    if not sides[0]:
        raise ValueError("Provide matching PNGs under original/ and openmm/")
    return sorted(sides[0])


def frame(path, box):
    with Image.open(path) as source:
        image = source.convert("RGB")
    if box:
        image = visual.crop(image, box)
    if image.width * 3 != image.height * 4:
        raise ValueError(f"{path} needs a 4:3 client crop before comparison")
    return image.resize(visual.SIZE, Image.Resampling.NEAREST)


def measure(a, b, region, tolerance):
    metrics, heat = visual.compare(a, b, region, tolerance)
    metrics["mean_luma"] = [round(ImageStat.Stat(image.crop(region).convert("L")).mean[0], 2)
                            for image in (a, b)]
    return metrics, heat


PAGE = """<!doctype html><html lang="en"><meta charset="utf-8">
<meta name="viewport" content="width=device-width"><title>MM6 frame review</title>
<style>
body{background:#121c22;color:#e3edf2;font:16px/1.5 system-ui;margin:3vw auto;width:94%;max-width:1320px}
a{color:#8fddc8}td,th{padding:.35rem .7rem;border-bottom:1px solid #41555d;text-align:right}
td:first-child,th:first-child{text-align:left}table{width:100%;border-collapse:collapse}
section{margin:3rem 0}figure{position:relative;margin:0}img{width:100%;display:block;image-rendering:pixelated}
figure img+img{position:absolute;inset:0;clip-path:inset(0 0 0 var(--split,50%))}
.frames{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,480px),1fr));gap:16px}
input{width:100%;accent-color:#8fddc8}.scroll{overflow:auto}small{color:#afc5ce}
</style><body><h1>MM6 frame review</h1>
<p>Drag the divider to compare the original on the left with OpenMM on the right.
The heatmap marks changed pixels. Mean luma runs from 0 to 255.
Check matching camera, time and game state before attributing differences.</p>
"""


def review(root, out, tolerance=8, regions=None, crops=(None, None)):
    if not 0 <= tolerance <= 255:
        raise ValueError("Tolerance must be in [0,255]")
    regions = regions or REGIONS
    names = pairs(root)
    out.mkdir(parents=True, exist_ok=False)
    report = {}
    parts = [PAGE, f'<p>RGB tolerance {tolerance} · <a href="metrics.json">Metrics</a></p>',
             '<div class="scroll"><table><tr><th>Changed pixels</th>']
    parts.extend(f'<th>{escape(key)}</th>' for key in regions)
    parts.append('<th>Mean luma · first region</th></tr>')
    sections = []
    for i, name in enumerate(names):
        a, b = [frame(root / side / name, box)
                for side, box in zip(("original", "openmm"), crops)]
        row = report[name] = {key: measure(a, b, box, tolerance)[0] for key, box in regions.items()}
        _, heat = visual.compare(a, b, (0, 0, *visual.SIZE), tolerance)
        for tag, image in (("original", a), ("openmm", b), ("heat", heat)):
            image.save(out / f"{i}-{tag}.png")
        label = escape(Path(name).stem)
        parts.append(f'<tr><td><a href="#p{i}">{label}</a></td>')
        for item in row.values():
            parts.append(f'<td>{item["changed_percent"]:.2f}%</td>')
        before, after = next(iter(row.values()))["mean_luma"]
        parts.append(f'<td>{before:.1f} → {after:.1f}</td></tr>')
        sections.append(f"""<section id="p{i}"><h2>{label}</h2><div class="frames">
        <div><figure><img alt="Original" src="{i}-original.png"><img alt="OpenMM" src="{i}-openmm.png"></figure>
        <input aria-label="Reveal original" type="range" value="50"
        oninput="this.previousElementSibling.style.setProperty('--split',this.value+'%')"></div>
        <a href="{i}-heat.png"><img alt="Difference" src="{i}-heat.png"></a></div>
        <a href="#">Back to summary</a></section>""")
    (out / "metrics.json").write_text(json.dumps(report, indent=2), encoding="utf-8")
    (out / "index.html").write_text("".join(parts + ["</table></div>"] + sections + ["</body></html>"]),
                                    encoding="utf-8")
    return report


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("root", type=Path)
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--tolerance", type=int, default=8)
    parser.add_argument("--original-crop", type=visual.rectangle, metavar="X,Y,W,H")
    parser.add_argument("--openmm-crop", type=visual.rectangle, metavar="X,Y,W,H")
    parser.add_argument("--region", action="append", metavar="NAME=X,Y,W,H",
                        help="replace gameplay defaults with one or more logical regions")
    args = parser.parse_args()
    try:
        regions = {}
        for spec in args.region or []:
            label, coords = spec.split("=", 1)
            if not label or label in regions:
                raise ValueError("Give each region a unique name")
            regions[label] = visual.rectangle(coords)
        review(args.root, args.out, args.tolerance, regions, (args.original_crop, args.openmm_crop))
    except (ValueError, OSError) as exc:
        parser.error(str(exc))
    print(args.out / "index.html")


if __name__ == "__main__":
    main()
