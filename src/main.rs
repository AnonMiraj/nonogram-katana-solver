use core::fmt;
use std::{fs, io};

#[derive(Debug)]
struct Segment {
    _color: u8,
    len: u8,
}
#[derive(Debug)]
struct Nono {
    colored: bool,
    col_size: usize,
    row_size: usize,
    rows_segments: Vec<Vec<Segment>>,
    cols_segments: Vec<Vec<Segment>>,
    grid: Vec<Vec<u8>>,
}

impl Nono {
    fn read_from_file(path: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let content = fs::read_to_string(path)?;
        let lines = content
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .collect::<Vec<_>>();

        let mut idx = 0;
        let mut header_parts = lines[0].split_whitespace();
        let col_size: usize = header_parts
            .next()
            .ok_or(io::Error::new(
                io::ErrorKind::InvalidData,
                "missing col size",
            ))?
            .parse()?;

        let row_size: usize = header_parts
            .next()
            .ok_or(io::Error::new(
                io::ErrorKind::InvalidData,
                "missing row size",
            ))?
            .parse()?;

        idx += 1;
        let mut cols_segments = Vec::with_capacity(col_size as usize);

        for _ in 0..col_size {
            cols_segments.push(
                lines[idx]
                    .split_whitespace()
                    .map(str::parse::<u8>)
                    .collect::<Result<Vec<_>, _>>()?
                    .into_iter()
                    .map(|len| Segment { _color: 0, len })
                    .collect(),
            );
            idx += 1;
        }

        let mut rows_segments = Vec::with_capacity(row_size as usize);

        for _ in 0..row_size {
            rows_segments.push(
                lines[idx]
                    .split_whitespace()
                    .map(str::parse::<u8>)
                    .collect::<Result<Vec<_>, _>>()?
                    .into_iter()
                    .map(|len| Segment { _color: 0, len })
                    .collect(),
            );

            idx += 1;
        }
        let colored = idx < lines.len();

        let grid = vec![vec![0; col_size as usize]; row_size as usize];

        Ok(Self {
            colored,
            col_size,
            row_size,
            rows_segments,
            cols_segments,
            grid,
        })
    }
}

// --- Display implementation ---
impl fmt::Display for Nono {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(
            f,
            "Nonogram: {}x{} | Colored: {}\n",
            self.row_size, self.col_size, self.colored
        )?;

        let max_col_depth = self
            .cols_segments
            .iter()
            .map(|c| c.len())
            .max()
            .unwrap_or(0);

        let max_row_hint_width = self
            .rows_segments
            .iter()
            .map(|r| r.iter().map(|s| s.len.to_string().len() + 1).sum::<usize>())
            .max()
            .unwrap_or(0);

        for level in (0..max_col_depth).rev() {
            write!(f, "{:width$}", "", width = max_row_hint_width)?;
            for col in &self.cols_segments {
                match col.get(col.len().wrapping_sub(max_col_depth - level)) {
                    Some(seg) => write!(f, "{:>2} ", seg.len)?,
                    None => write!(f, "   ")?,
                }
            }
            writeln!(f)?;
        }

        for (r, row) in self.grid.iter().enumerate() {
            let hints = self.rows_segments[r]
                .iter()
                .map(|seg| seg.len.to_string())
                .collect::<Vec<_>>()
                .join(" ");

            write!(
                f,
                "{hints:>width$}  ",
                width = max_row_hint_width.saturating_sub(1)
            )?;

            for &cell in row {
                let ch = if cell == 0 { '·' } else { '█' };
                write!(f, "{ch}  ")?;
            }
            writeln!(f)?;
        }

        Ok(())
    }
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut nonogram = Nono::read_from_file("nono.txt")?;

    nonogram.grid[1][1] = 1;
    println!("{nonogram}");
    Ok(())
}

