#![forbid(unsafe_code)]

use std::{env, fs, process::ExitCode};

const NANOMETRES_PER_MM: i64 = 1_000_000;
const TOLERANCE_NM: i64 = 250_000;
const HEADER: &str = include_str!("../../metrology/centered-template.csv");
const DIMENSIONS: [(&str, i64); 5] = [
    ("overall_width", 60),
    ("overall_height", 45),
    ("thickness", 3),
    ("aperture_width", 20),
    ("aperture_height", 15),
];

fn parse_mm(field: &str) -> Result<i64, String> {
    let text = field.trim();
    let unsigned = text.strip_prefix('-').unwrap_or(text);
    let (integer, fractional) = unsigned.split_once('.').unwrap_or((unsigned, ""));
    if integer.is_empty()
        || integer.len() > 6
        || fractional.len() > 6
        || !integer
            .bytes()
            .chain(fractional.bytes())
            .all(|b| b.is_ascii_digit())
    {
        return Err(format!(
            "expected decimal millimetres with up to six decimal places: {text:?}"
        ));
    }
    let whole = integer.parse::<i64>().map_err(|error| error.to_string())?;
    let fraction = fractional.parse::<i64>().unwrap_or(0);
    let magnitude = whole * NANOMETRES_PER_MM + fraction * 10_i64.pow(6 - fractional.len() as u32);
    Ok(if text.starts_with('-') {
        -magnitude
    } else {
        magnitude
    })
}

fn check_row(fields: &[&str], nominal: i64) -> Result<(&'static str, Option<i64>), String> {
    if parse_mm(fields[1])? != nominal * NANOMETRES_PER_MM {
        return Err(format!("{} does not match its frozen nominal", fields[0]));
    }
    let required = [fields[2], fields[3], fields[4], fields[5], fields[10]];
    if required.iter().any(|field| field.trim().is_empty()) {
        return Ok(("pending", None));
    }
    let [first, second, third, correction, expanded] = required.map(parse_mm);
    let [first, second, third, correction, expanded] =
        [first?, second?, third?, correction?, expanded?];
    if first <= 0 || second <= 0 || third <= 0 || expanded < 0 {
        return Err(format!(
            "{} has a nonpositive reading or negative uncertainty",
            fields[0]
        ));
    }
    // Multiply the inequality by three to retain the exact mean of three readings.
    let error_times_three =
        (first + second + third + 3 * correction - 3 * nominal * NANOMETRES_PER_MM).abs();
    let bound_times_three = error_times_three + 3 * expanded;
    let verdict = if bound_times_three <= 3 * TOLERANCE_NM {
        "pass"
    } else {
        "fail"
    };
    Ok((verdict, Some(bound_times_three)))
}

/// The worksheet has only fixed identifiers, decimal fields, and a decision.
/// Spreadsheet exports may quote those fields. Embedded delimiters are invalid.
fn worksheet_fields(line: &str) -> Result<Vec<&str>, &'static str> {
    line.trim_start_matches('\u{feff}')
        .split(',')
        .map(|token| {
            let token = token.trim();
            let field = token
                .strip_prefix('"')
                .and_then(|quoted| quoted.strip_suffix('"'))
                .unwrap_or(token);
            if field.contains('"') {
                return Err("unexpected quote in worksheet field");
            }
            Ok(field)
        })
        .collect()
}

fn run() -> Result<ExitCode, Box<dyn std::error::Error>> {
    let mut arguments = env::args_os().skip(1);
    let path = arguments
        .next()
        .ok_or("usage: check-metrology WORKSHEET.csv")?;
    if arguments.next().is_some() {
        return Err("usage: check-metrology WORKSHEET.csv".into());
    }
    let contents = fs::read_to_string(path)?;
    let mut rows = contents.lines();
    let header = worksheet_fields(rows.next().ok_or("missing worksheet header")?)?;
    if header != worksheet_fields(HEADER.lines().next().expect("template has a header"))? {
        return Err("worksheet header differs from centered-template.csv".into());
    }

    let mut results = Vec::with_capacity(DIMENSIONS.len());
    for (name, nominal) in DIMENSIONS {
        let fields = worksheet_fields(rows.next().ok_or("missing worksheet row")?)?;
        if fields.len() != 13 || fields[0] != name {
            return Err(format!("expected worksheet row for {name}").into());
        }
        results.push((name, check_row(&fields, nominal)?));
    }
    if rows.next().is_some() {
        return Err("unexpected rows after the fifth dimension".into());
    }

    println!("dimension,decision,bound_times_three_nm");
    for (name, (verdict, bound)) in &results {
        println!(
            "{name},{verdict},{}",
            bound.map(|value| value.to_string()).unwrap_or_default()
        );
    }
    if results.iter().any(|(_, (verdict, _))| *verdict == "fail") {
        Ok(ExitCode::FAILURE)
    } else if results
        .iter()
        .any(|(_, (verdict, _))| *verdict == "pending")
    {
        Ok(ExitCode::from(2))
    } else {
        Ok(ExitCode::SUCCESS)
    }
}

fn main() -> ExitCode {
    run().unwrap_or_else(|error| {
        eprintln!("{error}");
        ExitCode::from(3)
    })
}

#[cfg(test)]
mod tests {
    use super::{check_row, worksheet_fields};

    #[test]
    fn quoted_spreadsheet_fields_include_empty_cells_and_bom() {
        assert_eq!(
            worksheet_fields("\u{feff}\"overall_width\",\"60\",\"\"").unwrap(),
            ["overall_width", "60", ""]
        );
        assert!(worksheet_fields("\"overall_width,60").is_err());
        assert!(worksheet_fields("\"60,001\"").is_err());
    }

    #[test]
    fn exact_mean_preserves_a_fraction_of_a_nanometre_at_the_limit() {
        let mut row = [
            "overall_width",
            "60",
            "60",
            "60",
            "60",
            "0",
            "",
            "",
            "",
            "",
            "0.25",
            "",
            "",
        ];
        assert_eq!(check_row(&row, 60).unwrap(), ("pass", Some(750_000)));
        row[4] = "60.000001";
        assert_eq!(check_row(&row, 60).unwrap(), ("fail", Some(750_001)));
        row[3] = "";
        assert_eq!(check_row(&row, 60).unwrap(), ("pending", None));
    }
}
