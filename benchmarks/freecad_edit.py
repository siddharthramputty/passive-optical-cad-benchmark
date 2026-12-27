"""Measure one v1 parameter edit in a retained FreeCAD feature document."""
from freecad_baseline import INPUT, OUTPUT, describe, measure, verify

import FreeCAD as App
import Part

import csv
import json
from time import perf_counter_ns


def main():
    with INPUT.open(newline="", encoding="utf-8") as file:
        pairs = {row["case"]: row for row in csv.DictReader(file)}
    names = ("centered", "changed-centered")
    dimensions = ("width", "height", "thickness", "left", "right", "bottom", "top")
    rectangles = {
        name: [int(pairs[name][key]) / 1000 for key in dimensions] for name in names
    }
    volumes = {name: int(pairs[name]["expected_volume_um3"]) / 1_000_000_000 for name in names}
    observed = {name: [] for name in names}
    document, cut, _ = measure(rectangles["centered"])
    tool = cut.Tool
    try:
        for cycle in range(35):
            for name in reversed(names):
                width, height, thickness, left, right, bottom, top = rectangles[name]
                if (width, height, thickness) != tuple(rectangles["centered"][:3]):
                    raise ValueError("edit benchmark must preserve outer dimensions")
                start = perf_counter_ns()
                tool.Length = right - left
                tool.Placement.Base = App.Vector(left, bottom, -1)
                document.recompute()
                elapsed = perf_counter_ns() - start
                shape = describe(cut.Shape, thickness / 2)
                if not verify(shape, rectangles[name], volumes[name]):
                    raise ValueError(f"edit {cycle} to {name} did not satisfy the protocol")
                if cycle >= 5:
                    observed[name].append(elapsed)
    finally:
        App.closeDocument(document.Name)

    report = {
        "freecad_version": App.Version(),
        "occt_version": Part.OCC_VERSION,
        "clock": "perf_counter_ns",
        "operation": "edit retained aperture tool width and placement, then recompute; inspection excluded",
        "warmup_cycles": 5,
        "measured_cycles": 30,
        "target_case_edit_ns": observed,
    }
    OUTPUT.mkdir(parents=True, exist_ok=True)
    (OUTPUT / "freecad-edit-v1.json").write_text(
        json.dumps(report, indent=2) + "\n", encoding="utf-8"
    )


if __name__ == "__main__":
    main()
