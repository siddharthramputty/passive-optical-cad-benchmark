#![forbid(unsafe_code)]

use passive_optical_cad::{Parameters, Plate};
use std::{env, fs, hint::black_box, io, path::PathBuf, time::Instant};

const WARMUPS: usize = 5;
const SAMPLES: usize = 30;
const CASES: &str = include_str!("../../benchmarks/v1.csv");

fn measure(parameters: Parameters) -> io::Result<[u128; SAMPLES]> {
    let mut destination = Vec::new();
    let mut samples = [0; SAMPLES];
    for trial in 0..WARMUPS + SAMPLES {
        destination.clear();
        let start = Instant::now();
        let plate = Plate::try_from(black_box(parameters)).expect("case was validated");
        plate.write_obj(&mut destination)?;
        black_box(&destination);
        let elapsed = start.elapsed().as_nanos();
        if trial >= WARMUPS {
            samples[trial - WARMUPS] = elapsed;
        }
    }
    Ok(samples)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut arguments = env::args_os().skip(1);
    let export = arguments.next().map(PathBuf::from);
    if arguments.next().is_some() {
        return Err("usage: bench-rust [OBJ_EXPORT_DIRECTORY]".into());
    }
    if let Some(directory) = &export {
        fs::create_dir_all(directory)?;
    }

    println!("case,classification,volume_um3,sample,validate_and_write_obj_ns,violation");
    for (case, row) in CASES.lines().skip(1).enumerate() {
        let fields: Vec<_> = row.split(',').collect();
        let [
            name,
            width,
            height,
            thickness,
            left,
            right,
            bottom,
            top,
            expected,
        ] = fields.as_slice()
        else {
            return Err(format!("malformed benchmark row {}", case + 2).into());
        };
        let parameters = Parameters {
            width: width.parse()?,
            height: height.parse()?,
            thickness: thickness.parse()?,
            left: left.parse()?,
            right: right.parse()?,
            bottom: bottom.parse()?,
            top: top.parse()?,
        };
        match Plate::try_from(parameters) {
            Ok(plate) => {
                let volume = plate.volume_um3();
                if volume != expected.parse::<i64>()? {
                    return Err(format!("{name}: unexpected analytic volume {volume}").into());
                }
                if let Some(directory) = &export {
                    plate.write_obj(fs::File::create(directory.join(format!("{name}.obj")))?)?;
                }
                for (trial, elapsed) in measure(parameters)?.iter().enumerate() {
                    println!("{name},valid,{volume},{trial},{elapsed},");
                }
            }
            Err(violations) if *expected == "reject" => {
                println!("{name},reject,,,,\"{violations:?}\"");
            }
            Err(violations) => {
                return Err(format!("{name}: unexpected validation failure {violations:?}").into());
            }
        }
    }
    if let Some(ready) = env::var_os("CAD_BENCHMARK_MEMORY_READY") {
        fs::write(ready, b"ready\n")?;
        let _ = io::stdin().read_line(&mut String::new())?;
    }
    Ok(())
}
