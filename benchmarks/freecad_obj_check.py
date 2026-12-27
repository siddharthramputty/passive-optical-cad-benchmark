"""Read Rust OBJ exports with FreeCAD's Mesh and Part APIs."""
from freecad_baseline import INPUT, OUTPUT, describe, verify

import FreeCAD as App
import Mesh
import Part

import csv
import json
import os
from pathlib import Path


def main():
    mesh_directory = Path(os.environ["APERTURE_OBJ_INPUT"])
    records = []
    with INPUT.open(newline="", encoding="utf-8") as file:
        for row in csv.DictReader(file):
            if row["expected_volume_um3"] == "reject":
                continue
            case = row["case"]
            mesh = Mesh.Mesh(str(mesh_directory / f"{case}.obj"))
            shape = Part.Shape()
            shape.makeShapeFromMesh(mesh.Topology, 0.00001)
            solid = Part.makeSolid(shape)
            rectangle = [
                int(row[key]) / 1000
                for key in ("width", "height", "thickness", "left", "right", "bottom", "top")
            ]
            observations = describe(solid, rectangle[2] / 2)
            mesh_valid = mesh.isSolid() and mesh.hasNonManifolds() is False
            records.append({
                "case": case,
                "pass": bool(mesh_valid)
                and verify(observations, rectangle, int(row["expected_volume_um3"]) / 1_000_000_000),
                "mesh_closed_manifold": bool(mesh_valid),
                "mesh_facets": mesh.CountFacets,
                "solid": observations,
            })
    report = {"freecad_version": App.Version(), "occt_version": Part.OCC_VERSION, "cases": records}
    OUTPUT.mkdir(parents=True, exist_ok=True)
    (OUTPUT / "freecad-obj-v1.json").write_text(
        json.dumps(report, indent=2) + "\n", encoding="utf-8"
    )
    if not all(record["pass"] for record in records):
        raise SystemExit(1)


if __name__ == "__main__":
    main()
