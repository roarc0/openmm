"""Compare two MM6 frames at 640x480. Requires Pillow.

Supply image paths, visible screen rectangles (screen:X,Y,W,H), or X11 client
window IDs (x11:0x1234, requires ImageMagick). Keep both games unobstructed
on the same static screen. Two screen rectangles share one desktop snapshot.
Use client areas without borders or letterboxing. Select a region in logical
MM6 coordinates to exclude moving backgrounds or compare a particular widget.
"""
import argparse
from io import BytesIO
import json
from pathlib import Path
import shutil
import subprocess

from PIL import Image, ImageChops, ImageGrab, ImageStat

SIZE = (640, 480)
# Half-open Classic gameplay bounds shared by route and regional comparisons.
CLASSIC_SCENE = (8, 8, 468, 352)


def rectangle(value):
    x, y, width, height = map(int, value.split(","))
    if min(x, y) < 0 or min(width, height) <= 0:
        raise ValueError(f"invalid rectangle {value!r}")
    return x, y, x + width, y + height


def crop(image, box):
    if box[2] > image.width or box[3] > image.height:
        raise ValueError(f"rectangle {box} extends beyond {image.size}")
    return image.crop(box)


def window(value):
    xid = int(value, 0)
    if not 0 < xid <= 0xFFFFFFFF:
        raise ValueError("expected a positive X11 window ID")
    if shutil.which("magick"):
        command = ["magick", "import"]
    elif shutil.which("import"):
        command = ["import"]
    else:
        raise ValueError("install ImageMagick for x11:ID or use screen:X,Y,W,H")
    data = subprocess.check_output(
        [*command, "-silent", "-window", hex(xid), "png:-"], timeout=10,
    )
    return Image.open(BytesIO(data)).convert("RGB")


def capture(sources):
    desktop = None
    for source in sources:
        if source.startswith("screen:"):
            box = rectangle(source[7:])
            if desktop is None:
                desktop = ImageGrab.grab()
            yield crop(desktop, box).convert("RGB")
        elif source.startswith("x11:"):
            yield window(source[4:])
        else:
            with Image.open(source) as image:
                yield image.convert("RGB")


def compare(original, openmm, region, tolerance):
    # Nearest preserves exact colors when comparing integer-scaled UI.
    frames = [crop(image.resize(SIZE, Image.Resampling.NEAREST), region)
              for image in (original, openmm)]
    delta = ImageChops.difference(*frames)
    red, green, blue = delta.split()
    peak = ImageChops.lighter(ImageChops.lighter(red, green), blue)
    mask = peak.point(lambda p: 255 if p > tolerance else 0)
    count = mask.histogram()[255]
    box = mask.getbbox()
    if box:
        box = [v + region[i % 2] for i, v in enumerate(box)]
    metrics = {
        "original_size": original.size, "openmm_size": openmm.size,
        "region_xyxy": region, "tolerance": tolerance,
        "changed_pixels": count, "changed_percent": count * 100 / (peak.width * peak.height),
        "changed_bounds_xyxy": box, "max_channel_delta": peak.getextrema()[1],
        "mean_abs_rgb": ImageStat.Stat(delta).mean,
    }
    # Black within tolerance. Highlight even small deviations in red.
    heat = Image.merge("RGB", (mask, ImageChops.darker(peak, mask), Image.new("L", peak.size)))
    return metrics, heat


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("original")
    parser.add_argument("openmm")
    parser.add_argument("--out", type=Path, required=True, help="new directory for captures and metrics")
    parser.add_argument("--region", type=rectangle, metavar="X,Y,W,H", default=(0, 0, *SIZE))
    parser.add_argument("--tolerance", type=int, default=0, help="allow this difference per RGB channel")
    parser.add_argument("--max-changed", type=float, metavar="PERCENT",
                        help="fail if more than this percentage of pixels exceeds tolerance")
    args = parser.parse_args()
    if not 0 <= args.tolerance <= 255:
        parser.error("--tolerance must be in [0,255]")
    if args.max_changed is not None and not 0 <= args.max_changed <= 100:
        parser.error("--max-changed must be in [0,100]")
    try:
        # Never overwrite reference captures from a prior run.
        if args.out.exists():
            parser.error(f"{args.out} already exists, choose a new output directory")
        original, openmm = capture((args.original, args.openmm))
        metrics, heat = compare(original, openmm, args.region, args.tolerance)
        metrics["max_changed_percent"] = args.max_changed
        failed = args.max_changed is not None and metrics["changed_percent"] > args.max_changed
        args.out.mkdir(parents=True)
        original.save(args.out / "original.png")
        openmm.save(args.out / "openmm.png")
        heat.save(args.out / "heatmap.png")
        report = json.dumps(metrics, indent=2)
        (args.out / "metrics.json").write_text(report + "\n", encoding="utf-8")
        print(report)
        return int(failed)
    except (OSError, ValueError, subprocess.SubprocessError) as exc:
        parser.error(str(exc))


if __name__ == "__main__":
    raise SystemExit(main())
