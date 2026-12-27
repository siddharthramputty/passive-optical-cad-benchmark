#![forbid(unsafe_code)]

use passive_optical_cad::{Parameters, Plate};
use std::{env, io, process::ExitCode};

fn run() -> Result<(), String> {
    let arguments: Vec<_> = env::args().skip(1).collect();
    let [version, width, height, thickness, left, right, bottom, top] = arguments.as_slice() else {
        return Err("usage: passive-optical-cad v1 WIDTH HEIGHT THICKNESS LEFT RIGHT BOTTOM TOP (all in µm)".into());
    };
    if version != "v1" {
        return Err(format!("unsupported parameter schema: {version}"));
    }
    let integer = |value: &str| {
        value
            .parse::<i64>()
            .map_err(|_| format!("expected an integer coordinate, received {value:?}"))
    };
    let parameters = Parameters {
        width: integer(width)?,
        height: integer(height)?,
        thickness: integer(thickness)?,
        left: integer(left)?,
        right: integer(right)?,
        bottom: integer(bottom)?,
        top: integer(top)?,
    };
    let plate = Plate::try_from(parameters)
        .map_err(|violations| format!("invalid v1 parameters: {violations:?}"))?;
    plate
        .write_obj(io::stdout().lock())
        .map_err(|error| format!("cannot write OBJ: {error}"))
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
