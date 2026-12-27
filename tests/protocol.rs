use passive_optical_cad::{Parameters, Plate, Violation};
use std::{
    collections::{BTreeMap, BTreeSet},
    process::Command,
};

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
fn validator_checks_each_wall_and_opening_at_the_one_micrometre_boundary() {
    // All walls and both opening spans are exactly at the protocol minimum.
    let minimum = [3000, 3000, 1, 1000, 2000, 1000, 2000];
    assert!(Plate::try_from(parameters(minimum)).is_ok());
    for (field, value, expected) in [
        (0, 2999, Violation::Wall("right")),
        (1, 2999, Violation::Wall("top")),
        (2, 0, Violation::Dimension("thickness")),
        (3, 999, Violation::Wall("left")),
        (4, 1999, Violation::Opening("x")),
        (5, 999, Violation::Wall("bottom")),
        (6, 1999, Violation::Opening("y")),
        (0, 100001, Violation::Dimension("width")),
        (1, 100001, Violation::Dimension("height")),
        (2, 100001, Violation::Dimension("thickness")),
    ] {
        let mut input = minimum;
        input[field] = value;
        assert_eq!(Plate::try_from(parameters(input)), Err(vec![expected]));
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
        let [width, height, thickness, left, right, bottom, top] = input;
        // Split the ring into two full-height side strips and two short strips.
        let side_area = (left + (width - right)) * height;
        let middle_area = (right - left) * (bottom + (height - top));
        assert_eq!((side_area + middle_area) * thickness, volume, "{name}");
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
    assert!(has_manifold_vertex_links(vertices.len(), &triangles));
    assert!(tiles_plate_boundary(p, &vertices, &triangles));
    let mut adjacency = vec![Vec::new(); vertices.len()];
    for (a, b) in edges.keys().copied() {
        adjacency[a].push(b);
        adjacency[b].push(a);
    }
    assert_eq!(reachable(0, |id| &adjacency[id]).len(), vertices.len());
}

type Point = [i128; 3];

fn tiles_plate_boundary(p: Parameters, vertices: &[Point], triangles: &[[usize; 3]]) -> bool {
    let point = |x: i64, y: i64, z: i64| [x.into(), y.into(), z.into()];
    let sections = |z| {
        [
            [
                point(0, 0, z),
                point(p.width, 0, z),
                point(p.width, p.height, z),
                point(0, p.height, z),
            ],
            [
                point(p.left, p.bottom, z),
                point(p.right, p.bottom, z),
                point(p.right, p.top, z),
                point(p.left, p.top, z),
            ],
        ]
    };
    let [outer_base, inner_base] = sections(0);
    let [outer_top, inner_top] = sections(p.thickness);
    let boundaries = [
        (outer_base, inner_base),
        (outer_top, inner_top),
        (outer_base, outer_top),
        (inner_base, inner_top),
    ];
    let mut unmatched: BTreeSet<_> = triangles
        .iter()
        .map(|&[a, b, c]| sorted_triangle(vertices[a], vertices[b], vertices[c]))
        .collect();
    if unmatched.len() != triangles.len() {
        return false;
    }

    for (first, second) in boundaries {
        for side in 0..4 {
            let next = (side + 1) % 4;
            let [a, b, c, d] = [first[side], first[next], second[next], second[side]];
            let partitions = [
                [sorted_triangle(a, b, c), sorted_triangle(a, c, d)],
                [sorted_triangle(a, b, d), sorted_triangle(b, c, d)],
            ];
            let Some(pair) = partitions
                .iter()
                .find(|pair| pair.iter().all(|face| unmatched.contains(face)))
            else {
                return false;
            };
            for face in pair {
                unmatched.remove(face);
            }
        }
    }
    unmatched.is_empty()
}

fn sorted_triangle(a: Point, b: Point, c: Point) -> [Point; 3] {
    let mut face = [a, b, c];
    face.sort_unstable();
    face
}

#[test]
fn surface_partition_rejects_a_triangle_across_the_aperture() {
    let plate =
        Plate::try_from(parameters([60000, 45000, 3000, 20000, 40000, 15000, 30000])).unwrap();
    let mesh = plate.mesh();
    let vertices = mesh.vertices.map(|point| point.map(i128::from));
    assert!(tiles_plate_boundary(
        plate.parameters(),
        &vertices,
        &mesh.triangles
    ));

    let mut triangles = mesh.triangles;
    triangles[0] = [4, 5, 6];
    assert!(!tiles_plate_boundary(
        plate.parameters(),
        &vertices,
        &triangles
    ));
}

fn reachable<'a>(start: usize, neighbors: impl Fn(usize) -> &'a [usize]) -> BTreeSet<usize> {
    let mut visited = BTreeSet::new();
    let mut pending = vec![start];
    while let Some(vertex) = pending.pop() {
        if visited.insert(vertex) {
            pending.extend_from_slice(neighbors(vertex));
        }
    }
    visited
}

fn has_manifold_vertex_links(vertex_count: usize, triangles: &[[usize; 3]]) -> bool {
    let mut links = vec![BTreeMap::<usize, Vec<usize>>::new(); vertex_count];
    for &[a, b, c] in triangles {
        for (vertex, first, second) in [(a, b, c), (b, c, a), (c, a, b)] {
            links[vertex].entry(first).or_default().push(second);
            links[vertex].entry(second).or_default().push(first);
        }
    }

    links.iter().all(|link| {
        link.len() >= 3
            && link
                .values()
                .all(|neighbors| neighbors.len() == 2 && neighbors[0] != neighbors[1])
            && reachable(*link.first_key_value().unwrap().0, |id| &link[&id]).len() == link.len()
    })
}

#[test]
fn vertex_link_check_rejects_closed_shells_pinched_at_one_shared_vertex() {
    let first = [[0, 1, 2], [0, 3, 1], [0, 2, 3], [1, 3, 2]];
    let second = [[0, 4, 5], [0, 6, 4], [0, 5, 6], [4, 6, 5]];
    assert!(has_manifold_vertex_links(4, &first));
    let joined: Vec<_> = first.into_iter().chain(second).collect();
    assert!(!has_manifold_vertex_links(7, &joined));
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
