use passive_optical_cad::{Parameters, Plate, Violation};
use std::{collections::BTreeMap, process::Command};

fn parameters([width, height, thickness, left, right, bottom, top]: [i64; 7]) -> Parameters {
    Parameters {
        width,
        height,
        thickness,
        left,
        right,
        bottom,
        top,
    }
}

#[test]
fn valid_protocol_cases_match_exact_reference_volumes() {
    for (name, input, volume) in [
        (
            "centered",
            [60000, 45000, 3000, 20000, 40000, 15000, 30000],
            7_200_000_000_000,
        ),
        (
            "offset",
            [57000, 43000, 2700, 2500, 27500, 3700, 28700],
            4_930_200_000_000,
        ),
        (
            "minimum-wall",
            [20000, 18000, 2000, 1000, 19000, 1000, 17000],
            144_000_000_000,
        ),
        (
            "minimum-opening",
            [20000, 18000, 2000, 8000, 9000, 5000, 6000],
            718_000_000_000,
        ),
        (
            "fractional-mm",
            [61111, 43333, 3333, 1111, 33333, 2222, 34444],
            5_365_682_308_107,
        ),
        (
            "maximum-size",
            [100000, 100000, 100000, 1000, 99000, 1000, 99000],
            39_600_000_000_000,
        ),
        (
            "changed-centered",
            [60000, 45000, 3000, 19000, 40000, 15000, 30000],
            7_155_000_000_000,
        ),
    ] {
        let plate = Plate::try_from(parameters(input)).unwrap();
        assert_eq!(plate.volume_um3(), volume, "{name}");
        verify_obj(plate, volume);
    }
}

fn verify_obj(plate: Plate, expected_volume: i64) {
    let mut contents = Vec::new();
    plate.write_obj(&mut contents).unwrap();
    let mut repeated = Vec::new();
    plate.write_obj(&mut repeated).unwrap();
    assert_eq!(contents, repeated);

    let contents = String::from_utf8(contents).unwrap();
    assert!(contents.starts_with("# passive-optical-cad v1; units: mm\n"));
    let vertices: Vec<[i128; 3]> = contents
        .lines()
        .filter_map(|line| line.strip_prefix("v "))
        .map(|line| {
            let fields: Vec<_> = line
                .split_whitespace()
                .map(|token| {
                    let (integer, fractional) = token.split_once('.').unwrap();
                    assert_eq!(fractional.len(), 3);
                    integer.parse::<i128>().unwrap() * 1000 + fractional.parse::<i128>().unwrap()
                })
                .collect();
            fields.try_into().unwrap()
        })
        .collect();
    let triangles: Vec<[usize; 3]> = contents
        .lines()
        .filter_map(|line| line.strip_prefix("f "))
        .map(|line| {
            let fields: Vec<_> = line
                .split_whitespace()
                .map(|token| token.parse::<usize>().unwrap().checked_sub(1).unwrap())
                .collect();
            fields.try_into().unwrap()
        })
        .collect();

    let p = plate.parameters();
    let mut ring_coordinates = BTreeMap::new();
    for [x, y, z] in vertices.iter().copied() {
        assert!(ring_coordinates.insert((x, y, z), ()).is_none());
    }
    for z in [0, p.thickness] {
        for (x, y) in [
            (0, 0),
            (p.width, 0),
            (p.width, p.height),
            (0, p.height),
            (p.left, p.bottom),
            (p.right, p.bottom),
            (p.right, p.top),
            (p.left, p.top),
        ] {
            assert!(ring_coordinates.contains_key(&(x.into(), y.into(), z.into())));
        }
    }
    assert_eq!(vertices.len(), 16);
    assert_eq!(triangles.len(), 32);

    let cross =
        |[a, b, c]: [i128; 3], [x, y, z]: [i128; 3]| [b * z - c * y, c * x - a * z, a * y - b * x];
    let subtract = |[a, b, c]: [i128; 3], [x, y, z]: [i128; 3]| [a - x, b - y, c - z];
    let mut edges = BTreeMap::new();
    let mut six_times_volume = 0;
    for [a, b, c] in triangles.iter().copied() {
        let [v, w, x] = [vertices[a], vertices[b], vertices[c]];
        assert_ne!(cross(subtract(w, v), subtract(x, v)), [0; 3]);
        let [i, j, k] = cross(w, x);
        six_times_volume += v[0] * i + v[1] * j + v[2] * k;
        for (from, to) in [(a, b), (b, c), (c, a)] {
            let oriented_uses = edges.entry((from.min(to), from.max(to))).or_insert([0, 0]);
            oriented_uses[usize::from(from > to)] += 1;
        }
    }
    assert!(edges.values().all(|uses| *uses == [1, 1]));
    assert_eq!(vertices.len() + triangles.len(), edges.len());
    assert_eq!(six_times_volume, i128::from(expected_volume) * 6);
}

#[test]
fn cli_emits_obj_only_for_a_valid_versioned_input() {
    let executable = env!("CARGO_BIN_EXE_passive-optical-cad");
    let valid = Command::new(executable)
        .args([
            "v1", "60000", "45000", "3000", "20000", "40000", "15000", "30000",
        ])
        .output()
        .unwrap();
    assert!(valid.status.success());
    assert!(
        valid
            .stdout
            .starts_with(b"# passive-optical-cad v1; units: mm")
    );

    let invalid = Command::new(executable)
        .args([
            "v1", "60000", "45000", "3000", "0", "40000", "15000", "30000",
        ])
        .output()
        .unwrap();
    assert!(!invalid.status.success());
    assert!(invalid.stdout.is_empty());
    assert!(String::from_utf8_lossy(&invalid.stderr).contains("Wall"));
}

#[test]
fn rejected_protocol_cases_return_the_expected_violations() {
    for (input, violation) in [
        (
            [20000, 18000, 2000, 0, 19000, 1000, 17000],
            Violation::Wall("left"),
        ),
        (
            [20000, 18000, 2000, 9000, 8000, 5000, 6000],
            Violation::Opening("x"),
        ),
        (
            [20000, 18000, 0, 8000, 9000, 5000, 6000],
            Violation::Dimension("thickness"),
        ),
        (
            [100001, 18000, 2000, 8000, 9000, 5000, 6000],
            Violation::Dimension("width"),
        ),
    ] {
        assert_eq!(Plate::try_from(parameters(input)), Err(vec![violation]));
    }
}

#[test]
fn extreme_invalid_coordinates_report_multiple_errors_without_overflowing() {
    let input = parameters([i64::MIN, 18000, 2000, i64::MAX, i64::MIN, 5000, 6000]);
    let errors = Plate::try_from(input).unwrap_err();
    assert!(errors.contains(&Violation::Dimension("width")));
    assert!(errors.contains(&Violation::Opening("x")));
}
