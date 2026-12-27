use passive_optical_cad::{Parameters, Plate, Violation};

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
    }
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
