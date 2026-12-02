use cellular_automata::{Cell, Error, Grid};
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;

pub(crate) struct CsvLog {
    out: Option<BufWriter<File>>,
}

impl CsvLog {
    pub(crate) fn open(path: Option<&Path>) -> Result<Self, Error> {
        let Some(path) = path else {
            return Ok(CsvLog { out: None });
        };
        let mut out = BufWriter::new(File::create(path)?);
        writeln!(out, "generation,live_cells")?;
        Ok(CsvLog { out: Some(out) })
    }

    pub(crate) fn record<C: Cell>(
        &mut self,
        generation: usize,
        grid: &Grid<C>,
    ) -> Result<(), Error> {
        if let Some(out) = &mut self.out {
            writeln!(out, "{generation},{}", grid.live_cells())?;
        }
        Ok(())
    }

    pub(crate) fn finish(mut self) -> Result<(), Error> {
        if let Some(out) = &mut self.out {
            out.flush()?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cellular_automata::{EdgeMode, LifeCell};
    use std::path::PathBuf;

    fn temp_path(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!(
            "cellular_automata_{}_{name}.csv",
            std::process::id()
        ))
    }

    fn grid_with_alive_cells(count: usize) -> Grid<LifeCell> {
        let mut grid = Grid::<LifeCell>::new(5, 5, EdgeMode::Dead).unwrap();
        for x in 0..count {
            grid.write(x, 0, LifeCell::Alive).unwrap();
        }
        grid
    }

    #[test]
    fn the_file_has_a_header_and_one_line_per_recorded_generation() {
        let path = temp_path("rows");
        let mut log = CsvLog::open(Some(&path)).unwrap();
        log.record(0, &grid_with_alive_cells(0)).unwrap();
        log.record(1, &grid_with_alive_cells(3)).unwrap();
        log.record(2, &grid_with_alive_cells(5)).unwrap();
        log.finish().unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        std::fs::remove_file(&path).unwrap();
        assert_eq!(text, "generation,live_cells\n0,0\n1,3\n2,5\n");
    }

    #[test]
    fn without_a_path_nothing_is_written_and_nothing_fails() {
        let mut log = CsvLog::open(None).unwrap();
        assert!(log.record(0, &grid_with_alive_cells(2)).is_ok());
        assert!(log.finish().is_ok());
    }

    #[test]
    fn a_file_that_cannot_be_created_is_an_io_error() {
        let path = std::env::temp_dir().join("no_such_directory_for_cellular_automata/out.csv");
        assert!(matches!(CsvLog::open(Some(&path)), Err(Error::Io(_))));
    }
}
