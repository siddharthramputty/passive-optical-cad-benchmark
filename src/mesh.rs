use crate::Plate;
use std::io::{self, Write};

/// Indexed triangular boundary in exact integer micrometres.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Mesh {
    pub vertices: [[i64; 3]; 16],
    pub triangles: [[usize; 3]; 32],
}

impl Plate {
    pub fn mesh(self) -> Mesh {
        let p = self.parameters();
        let corners = [
            [0, 0],
            [p.width, 0],
            [p.width, p.height],
            [0, p.height],
            [p.left, p.bottom],
            [p.right, p.bottom],
            [p.right, p.top],
            [p.left, p.top],
        ];
        let vertices = std::array::from_fn(|index| {
            let [x, y] = corners[index % 8];
            let z = if index < 8 { 0 } else { p.thickness };
            [x, y, z]
        });

        let mut triangles = [[0; 3]; 32];
        for corner in 0..4 {
            let next = (corner + 1) % 4;
            let quads = [
                [next, corner, corner + 4, next + 4],           // bottom ring
                [corner + 8, next + 8, next + 12, corner + 12], // top ring
                [corner, next, next + 8, corner + 8],           // outer wall
                [next + 4, corner + 4, corner + 12, next + 12], // aperture wall
            ];
            let (slots, _) = triangles[corner * 8..][..8].as_chunks_mut::<2>();
            for (slot, [a, b, c, d]) in slots.iter_mut().zip(quads) {
                *slot = [[a, b, c], [a, c, d]];
            }
        }
        Mesh {
            vertices,
            triangles,
        }
    }

    /// Export this plate as OBJ. Decimal vertices encode the exact µm grid.
    pub fn write_obj(self, mut output: impl Write) -> io::Result<()> {
        writeln!(output, "# passive-optical-cad v1; units: mm")?;
        let mesh = self.mesh();
        for [x, y, z] in mesh.vertices {
            write!(output, "v")?;
            for coordinate in [x, y, z] {
                write!(output, " {}.{:03}", coordinate / 1000, coordinate % 1000)?;
            }
            writeln!(output)?;
        }
        for [a, b, c] in mesh.triangles {
            writeln!(output, "f {} {} {}", a + 1, b + 1, c + 1)?;
        }
        Ok(())
    }
}
