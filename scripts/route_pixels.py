"""Measure cropped MM6 gameplay screenshots in the classic 640x480 layout."""
from pathlib import Path

import visual

FRAME = (0, 0, *visual.SIZE)
# Same logical rectangle as the classic Quick Start checks in docs/mm6/checks.md.
SCENE = visual.rectangle("8,8,460,344")


def _summary(mask, pixels):
    changed = mask.histogram()[255]
    return {
        "pixels": pixels,
        "changed_pixels": changed,
        "changed_percent": changed * 100 / pixels,
        "changed_bounds_xyxy": mask.getbbox(),
    }


def compare(original_path, openmm_path, diff_path, tolerance=0):
    """Save a new PNG heatmap and return JSON-ready full-frame, scene and HUD metrics.

    Crop title bars and letterboxing before comparison. Regions assume gameplay
    with the classic HUD. All bounds are half-open in full-frame coordinates.
    """
    if not 0 <= tolerance <= 255:
        raise ValueError("RGB tolerance must be in [0,255]")
    sources = (str(original_path), str(openmm_path))
    frames = list(visual.capture(sources))
    for source, frame in zip(sources, frames):
        if all(lo == hi for lo, hi in frame.getextrema()):
            raise ValueError(f"uniform frame in {source}, check capture and loading time")
    metrics, heat = visual.compare(*frames, FRAME, tolerance)
    # visual.compare encodes all above-tolerance pixels in the red channel.
    hud = heat.getchannel("R")
    scene = hud.crop(SCENE)
    hud.paste(0, SCENE)
    area = scene.width * scene.height
    metrics["scene"] = _summary(scene, area)
    metrics["scene"]["region_xyxy"] = SCENE
    bounds = metrics["scene"]["changed_bounds_xyxy"]
    if bounds:
        metrics["scene"]["changed_bounds_xyxy"] = [v + SCENE[i % 2] for i, v in enumerate(bounds)]
    metrics["hud"] = _summary(hud, heat.width * heat.height - area)
    with Path(diff_path).open("xb") as output:
        heat.save(output, format="PNG")
    return metrics
