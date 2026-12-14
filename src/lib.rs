//! Ruo windowing and input: windows, events and platform integration

#![forbid(unsafe_code)]

use pyo3::prelude::*;

/// The crate version, as built.
#[pyfunction]
fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[pymodule]
fn _native(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(version, m)?)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn version_matches_the_manifest() {
        assert_eq!(super::version(), "0.1.0");
    }
}
