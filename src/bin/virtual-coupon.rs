#![forbid(unsafe_code)]

use passive_optical_cad::{Parameters, Plate};
use std::{env, fs, path::Path, process::ExitCode};

const NOMINAL: [(&str, i64); 5] = [
    ("overall_width", 60),
    ("overall_height", 45),
    ("thickness", 3),
    ("aperture_width", 20),
    ("aperture_height", 15),
];

fn write_worksheet(
    output: &Path,
    scenario: &str,
    aperture_offset: f64,
    omit: bool,
) -> std::io::Result<()> {
    let template = include_str!("../../metrology/centered-template.csv");
    let mut csv = format!("{}\n", template.lines().next().expect("template header"));
    for (index, (name, nominal)) in NOMINAL.into_iter().enumerate() {
        let mean = nominal as f64 + if index == 3 { aperture_offset } else { 0.0 };
        let first = format!("{:.3}", mean - 0.01);
        let second = format!("{mean:.3}");
        let third = if omit && index == 3 {
            String::new()
        } else {
            format!("{:.3}", mean + 0.01)
        };
        csv.push_str(&format!(
            "{name},{nominal},{first},{second},{third},0,,,,,0.050,,\n"
        ));
    }
    fs::write(output.join(format!("synthetic-{scenario}.csv")), csv)
}

fn write_ray_sweep(output: &Path, plate: Plate) -> std::io::Result<()> {
    let p = plate.parameters();
    let width = (p.right - p.left) as f64 / 1000.0;
    let height = (p.top - p.bottom) as f64 / 1000.0;
    let thickness = p.thickness as f64 / 1000.0;
    let mut csv = String::from(
        "component_x_deg,component_y_deg,clear_area_mm2,fraction_of_normal_incidence\n",
    );
    for (x, y) in [
        (0_i32, 0_i32),
        (15, 0),
        (0, 15),
        (30, 30),
        (60, 60),
        (80, 0),
        (0, 80),
        (85, 85),
    ] {
        let shift_x = thickness * f64::from(x).to_radians().tan().abs();
        let shift_y = thickness * f64::from(y).to_radians().tan().abs();
        let area = (width - shift_x).max(0.0) * (height - shift_y).max(0.0);
        csv.push_str(&format!(
            "{x},{y},{area:.9},{:.9}\n",
            area / (width * height)
        ));
    }
    fs::write(output.join("virtual-ray-sweep.csv"), csv)
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args_os().skip(1);
    let directory = args
        .next()
        .ok_or("usage: virtual-coupon NEW_OUTPUT_DIRECTORY")?;
    if args.next().is_some() {
        return Err("usage: virtual-coupon NEW_OUTPUT_DIRECTORY".into());
    }
    let output = Path::new(&directory);
    fs::create_dir(output)?;

    let plate = Plate::try_from(Parameters {
        width: 60_000,
        height: 45_000,
        thickness: 3_000,
        left: 20_000,
        right: 40_000,
        bottom: 15_000,
        top: 30_000,
    })
    .expect("the centered protocol case is valid");
    plate.write_obj(fs::File::create(output.join("centered.obj"))?)?;
    write_ray_sweep(output, plate)?;
    write_worksheet(output, "pass", 0.04, false)?;
    write_worksheet(output, "fail", 0.23, false)?;
    write_worksheet(output, "pending", 0.0, true)?;
    println!(
        "Virtual prototype at {}. All inspection inputs are synthetic.",
        output.display()
    );
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
