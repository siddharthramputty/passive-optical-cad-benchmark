"""FreeCAD's embedded Python adapter for the frozen v1 benchmark."""
import FreeCAD as App
import Part

import csv
import json
import math
import os
from pathlib import Path
from time import perf_counter_ns

INPUT = Path(os.environ["APERTURE_CASES"])
OUTPUT = Path(os.environ["APERTURE_BASELINE_OUTPUT"])
AXES = ("X", "Y", "Z")


def describe(shape, middle):
    bounds = shape.BoundBox
    wires = shape.slice(App.Vector(0, 0, 1), middle)
    return {
        "valid": bool(shape.isValid()),
        "solids": len(shape.Solids),
        "shells": len(shape.Shells),
        "volume_mm3": shape.Volume,
        "bounds_mm": [getattr(bounds, axis + end) for end in ("Min", "Max") for axis in AXES],
        "slice_boxes_mm": sorted(
            [wire.BoundBox.XMin, wire.BoundBox.YMin, wire.BoundBox.XMax, wire.BoundBox.YMax]
            for wire in wires
        ),
    }


def verify(description, rectangle, expected_volume):
    width, height, thickness, left, right, bottom, top = rectangle
    dimensions = [0, 0, 0, width, height, thickness]
    slices = [[0, 0, width, height], [left, bottom, right, top]]
    checks = (
        description["valid"],
        description["solids"] == description["shells"] == 1,
        all(abs(a - b) <= 0.001 for a, b in zip(description["bounds_mm"], dimensions, strict=True)),
        len(description["slice_boxes_mm"]) == 2,
        all(
            abs(a - b) <= 0.001
            for row, reference in zip(description["slice_boxes_mm"], slices)
            for a, b in zip(row, reference, strict=True)
        ),
        math.isclose(description["volume_mm3"], expected_volume, rel_tol=1e-8, abs_tol=0.001),
    )
    return all(checks)


def measure(rectangle):
    width, height, thickness, left, right, bottom, top = rectangle
    doc = App.newDocument("ApertureBaseline")
    try:
        start = perf_counter_ns()
        stock = doc.addObject("Part::Box", "Stock")
        stock.Length, stock.Width, stock.Height = width, height, thickness
        opening = doc.addObject("Part::Box", "Opening")
        opening.Length, opening.Width, opening.Height = right - left, top - bottom, thickness + 2
        opening.Placement.Base = App.Vector(left, bottom, -1)
        cut = doc.addObject("Part::Cut", "Aperture")
        cut.Base, cut.Tool = stock, opening
        doc.recompute()
        elapsed = perf_counter_ns() - start
        return doc, cut, elapsed
    except Exception:
        App.closeDocument(doc.Name)
        raise


def main():
    OUTPUT.mkdir(parents=True, exist_ok=True)
    records = []
    with INPUT.open(newline="", encoding="utf-8") as file:
        for row in csv.DictReader(file):
            name = row["case"]
            expected = row["expected_volume_um3"]
            # The Rust domain check owns invalid-input classification.
            if expected == "reject":
                records.append({"case": name, "status": "excluded by frozen v1 domain"})
                continue
            rectangle = [
                int(row[key]) / 1000
                for key in ("width", "height", "thickness", "left", "right", "bottom", "top")
            ]
            expected_volume = int(expected) / 1_000_000_000
            timings = []
            for trial in range(35):
                doc, cut, elapsed = measure(rectangle)
                try:
                    if trial >= 5:
                        timings.append(elapsed)
                    if trial != 34:
                        continue
                    middle = rectangle[2] / 2
                    shape = describe(cut.Shape, middle)
                    step_path = OUTPUT / f"{name}.step"
                    cut.Shape.exportStep(str(step_path))
                    reimport = describe(Part.read(str(step_path)), middle)
                    doc.saveAs(str(OUTPUT / f"{name}.FCStd"))
                    records.append({
                        "case": name,
                        "pass": verify(shape, rectangle, expected_volume)
                        and verify(reimport, rectangle, expected_volume),
                        "native": shape,
                        "step_reimport": reimport,
                        "document_feature_construction_ns": timings,
                    })
                finally:
                    App.closeDocument(doc.Name)
    result = {"freecad_version": App.Version(), "occt_version": Part.OCC_VERSION, "cases": records}
    (OUTPUT / "freecad-v1.json").write_text(json.dumps(result, indent=2) + "\n", encoding="utf-8")
    if any(record.get("pass") is False for record in records):
        raise SystemExit(1)


if __name__ == "__main__":
    main()
    if ready := os.environ.get("CAD_BENCHMARK_MEMORY_READY"):
        Path(ready).write_text("ready\n", encoding="utf-8")
        input()
