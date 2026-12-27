#![forbid(unsafe_code)]

mod mesh;
pub use mesh::Mesh;

const MAX_DIMENSION: i64 = 100_000;
const MIN_OPENING: i128 = 1_000;
const MIN_WALL: i128 = 1_000;

/// Version 1 bench coupon dimensions in integer micrometres.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Parameters {
    pub width: i64,
    pub height: i64,
    pub thickness: i64,
    pub left: i64,
    pub right: i64,
    pub bottom: i64,
    pub top: i64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Violation {
    Dimension(&'static str),
    Opening(&'static str),
    Wall(&'static str),
}

/// A plate whose coordinates satisfy the complete benchmark domain.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Plate(Parameters);

impl TryFrom<Parameters> for Plate {
    type Error = Vec<Violation>;

    fn try_from(parameters: Parameters) -> Result<Self, Self::Error> {
        let mut violations = Vec::new();
        for (name, dimension) in [
            ("width", parameters.width),
            ("height", parameters.height),
            ("thickness", parameters.thickness),
        ] {
            if !(1..=MAX_DIMENSION).contains(&dimension) {
                violations.push(Violation::Dimension(name));
            }
        }

        // Widen before subtraction so even malformed inputs at i64 limits
        // receive diagnostics instead of overflowing.
        let left = i128::from(parameters.left);
        let right = i128::from(parameters.right);
        let bottom = i128::from(parameters.bottom);
        let top = i128::from(parameters.top);
        for (axis, span) in [("x", right - left), ("y", top - bottom)] {
            if span < MIN_OPENING {
                violations.push(Violation::Opening(axis));
            }
        }
        for (side, wall) in [
            ("left", left),
            ("right", i128::from(parameters.width) - right),
            ("bottom", bottom),
            ("top", i128::from(parameters.height) - top),
        ] {
            if wall < MIN_WALL {
                violations.push(Violation::Wall(side));
            }
        }
        if violations.is_empty() {
            Ok(Self(parameters))
        } else {
            Err(violations)
        }
    }
}

impl Plate {
    pub fn parameters(self) -> Parameters {
        self.0
    }

    /// Exact volume in µm³. Validation bounds the outer product by 10^15.
    pub fn volume_um3(self) -> i64 {
        let p = self.0;
        let opening = (p.right - p.left) * (p.top - p.bottom);
        (p.width * p.height - opening) * p.thickness
    }
}
