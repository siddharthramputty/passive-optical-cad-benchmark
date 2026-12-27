# Centered optical aperture coupon measurement record

Status: awaiting physical build and measurements. The [frozen protocol](../PROTOCOL.md#physical-check)
sets the specimen and dimensional acceptance rule.

## Build handoff

Use the [centered OBJ](../examples/centered.obj) with millimetres as the
import unit and no rescaling, or rebuild it from the
[centered parameter file](../examples/centered.params). The published OBJ
SHA-256 is `391ce8a98091de0923323166d833c13943ac2cf7468525f396f28cff38341efc`.
Confirm the imported bounds are 60 × 45 × 3 mm before fabrication.

The [inspection drawing](centered-inspection.pdf) labels all five measured
dimensions. Its [editable SVG](centered-inspection.svg) and the
[draft quote request](QUOTE_REQUEST.md) are part of the build handoff.

For an STL-only service, use [centered-optical-coupon.stl](centered-optical-coupon.stl)
with millimetres selected explicitly. It was converted from the centered
Rust OBJ with FreeCAD 26.3. On re-import it had 32 facets, formed a closed
manifold, and matched the reference dimensions, aperture section and volume.
The STL SHA-256 is
`e58456bc8327c8aba57e620517010083e76f04c49d17d884436af0bd58eae0fd`.

Record specimen ID, build date, source revision and geometry hash,
material, process, equipment, orientation, settings that affect dimensions,
and post-processing. Attach a photograph or equivalent evidence that identifies
the specimen and shows the measurement locations. Report any geometry repair,
scaling or compensation performed during preparation.

## Measurement handoff

Identify the instrument and calibration reference, resolution, instrument
uncertainty or correction, ambient temperature, operator, and date. Measure
each quantity three times, repositioning the instrument between readings.
Mark where thickness is measured and how each aperture measurement was taken
at the same height on opposing walls. Retain instrument readings before
computing the result. Use a copy of [centered-template.csv](centered-template.csv).

Report the mean estimate with any documented correction, signed deviation
from nominal, standard uncertainty components, combined uncertainty
`u_c`, coverage factor `k`, and expanded uncertainty `U = k × u_c`.
For three independent repeat readings, the repeatability component of the
mean is the sample standard deviation divided by √3. Justify calibration,
resolution, and any setup or temperature components and account for relevant
covariances. Explain the choice of coverage factor. See
[JCGM 100:2008, sections 4–6](https://www.bipm.org/documents/20126/2071204/JCGM1002008E.pdf/cb0ef43f-baa5-11cf-3f85-4dcd86f77bd6).

For each of the five dimensions, accept only when
`|corrected mean − nominal| + U ≤ 0.25 mm`. Report both passes and failures.
Leave the result unresolved if observations or an uncertainty component
needed to apply the decision rule are missing.

## Check a completed worksheet

```text
cargo run --locked --bin check-metrology -- path/to/completed.csv
```

Use the template's column order and names. Enter the three readings, the
correction (explicit zero if none), and the reviewed expanded uncertainty
as plain decimal millimetres with up to six decimal places. The checker
uses exact arithmetic for the mean and inclusive tolerance. Its output
column `bound_times_three_nm` is three times the acceptance bound in
nanometres, allowing an exact representation of the mean. Exit codes are
0 when all dimensions pass, 1 for any failure, 2 for pending data, and 3
for invalid input. A numerical pass is conditional on the supplied readings
and uncertainty. The calibration and uncertainty budget still require review.

Spreadsheet CSV exports with a UTF-8 BOM and quoted cells are accepted.
Use a decimal point and comma field separators, with free-text notes kept
in a separate record.

Repositioning helps expose setup variation. Readings from one instrument
and operator can still share calibration, alignment, contact-force, and
temperature bias. Define the datum, contact location, and measurement
height before taking readings. Report the range and any observed warpage
or edge rounding alongside the five v1 dimensions. An independent setup
or second calibrated instrument can help investigate suspected bias.
The v1 size measurements alone cannot establish aperture centering,
straightness, squareness, or flatness. Keep any supplementary observations
separate from the frozen acceptance decision.
