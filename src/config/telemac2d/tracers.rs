//! # Config entries for section Telemac2d / tracers
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

pub mod accuracy_tra;
pub mod boundary_conditions_for_tracers;
pub mod meteorology_tra;
pub mod numerical;
pub mod setting;
pub mod solver_tra;
pub mod sources_tra;
use accuracy_tra::AccuracyTra;
use boundary_conditions_for_tracers::BoundaryConditionsForTracers;
use meteorology_tra::MeteorologyTra;
use numerical::Numerical;
use setting::Setting;
use solver_tra::SolverTra;
use sources_tra::SourcesTra;

#[derive(Debug)]
pub struct Tracers {
    pub accuracy_tra: AccuracyTra,
    pub boundary_conditions_for_tracers: BoundaryConditionsForTracers,
    pub meteorology_tra: MeteorologyTra,
    pub numerical: Numerical,
    pub setting: Setting,
    pub solver_tra: SolverTra,
    pub sources_tra: SourcesTra,
}

impl Tracers {
    /// Create a Tracers from a [casfile]
    ///
    /// # Example
    ///
    /// ```no_run
    /// use free_surface::config::dicofile;
    /// use free_surface::config::casfile;
    ///
    /// let dico = dicofile::parse_file("telemac2d.dico").unwrap();
    /// let cas_parser = casfile::Parser::new(&dico);
    /// let casfile = cas_parser.parse_file("my_study.cas").unwrap();
    ///
    /// let cfg = Tracers::try_from_config(casfile).unwrap();
    ///
    /// ```
    ///
    /// # Errors
    ///
    /// If the config struct (or a sub structure) cannot be filled, an error is returned.
    ///
    /// Returns:
    ///  - [ConfigImportErrors::MissingValue] when a mandatory value is missing in `config`
    ///  - [ConfigImportErrors::UnsupportedTypeConversion] when the [ConfigValue] associated
    ///    with a key cannot be converted to the targeted type
    ///  - [ConfigImportErrors::UnsupportedValue] for values out of range in case of enum
    ///
    pub fn try_from_config(
        config: &HashMap<String, ConfigValue>,
    ) -> Result<Self, ConfigImportErrors> {
        let accuracy_tra = AccuracyTra::try_from_config(config)?;
        let boundary_conditions_for_tracers =
            BoundaryConditionsForTracers::try_from_config(config)?;
        let meteorology_tra = MeteorologyTra::try_from_config(config)?;
        let numerical = Numerical::try_from_config(config)?;
        let setting = Setting::try_from_config(config)?;
        let solver_tra = SolverTra::try_from_config(config)?;
        let sources_tra = SourcesTra::try_from_config(config)?;

        Ok(Self {
            accuracy_tra,
            boundary_conditions_for_tracers,
            meteorology_tra,
            numerical,
            setting,
            solver_tra,
            sources_tra,
        })
    }
}
