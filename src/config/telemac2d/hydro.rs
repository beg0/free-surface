//! # Config entries for section Telemac2d / hydro
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

pub mod boundary_conditions;
pub mod boundary_conditions_others;
pub mod fluid;
pub mod numerical_parameters_hydro;
pub mod physical_parameters_hydro;
use boundary_conditions::BoundaryConditions;
use boundary_conditions_others::BoundaryConditionsOthers;
use fluid::Fluid;
use numerical_parameters_hydro::NumericalParametersHydro;
use physical_parameters_hydro::PhysicalParametersHydro;

#[derive(Debug)]
pub struct Hydro {
    pub boundary_conditions: BoundaryConditions,
    pub boundary_conditions_others: BoundaryConditionsOthers,
    pub fluid: Fluid,
    pub numerical_parameters_hydro: NumericalParametersHydro,
    pub physical_parameters_hydro: PhysicalParametersHydro,
}

impl Hydro {
    /// Create a Hydro from a [casfile]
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
    /// let cfg = Hydro::try_from_config(casfile).unwrap();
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
        let boundary_conditions = BoundaryConditions::try_from_config(config)?;
        let boundary_conditions_others = BoundaryConditionsOthers::try_from_config(config)?;
        let fluid = Fluid::try_from_config(config)?;
        let numerical_parameters_hydro = NumericalParametersHydro::try_from_config(config)?;
        let physical_parameters_hydro = PhysicalParametersHydro::try_from_config(config)?;

        Ok(Self {
            boundary_conditions,
            boundary_conditions_others,
            fluid,
            numerical_parameters_hydro,
            physical_parameters_hydro,
        })
    }
}
