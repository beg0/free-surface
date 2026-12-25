//! # Config entries for section Telemac2d / tracers / boundary_conditions_for_tracers
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

#[derive(Debug)]
pub struct BoundaryConditionsForTracers {
    pub prescribed_tracers_values: f64,
}

impl BoundaryConditionsForTracers {
    /// Create a BoundaryConditionsForTracers from a [casfile]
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
    /// let cfg = BoundaryConditionsForTracers::try_from_config(casfile).unwrap();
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
        let prescribed_tracers_values_key = String::from("PRESCRIBED TRACERS VALUES");
        let prescribed_tracers_values = if let Some(prescribed_tracers_values_config) =
            config.get(&prescribed_tracers_values_key)
        {
            f64::try_from(prescribed_tracers_values_config)?
        } else {
            return Err(ConfigImportErrors::MissingValue {
                key: prescribed_tracers_values_key,
            });
        };

        Ok(Self {
            prescribed_tracers_values,
        })
    }
}
