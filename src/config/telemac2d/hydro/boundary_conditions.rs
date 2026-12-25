//! # Config entries for section Telemac2d / hydro / boundary_conditions
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

#[derive(Debug)]
pub struct BoundaryConditions {
    pub prescribed_elevations: f64,
    pub prescribed_flowrates: f64,
    pub prescribed_velocities: f64,
}

impl BoundaryConditions {
    /// Create a BoundaryConditions from a [casfile]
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
    /// let cfg = BoundaryConditions::try_from_config(casfile).unwrap();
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
        let prescribed_elevations_key = String::from("PRESCRIBED ELEVATIONS");
        let prescribed_elevations =
            if let Some(prescribed_elevations_config) = config.get(&prescribed_elevations_key) {
                f64::try_from(prescribed_elevations_config)?
            } else {
                return Err(ConfigImportErrors::MissingValue {
                    key: prescribed_elevations_key,
                });
            };
        let prescribed_flowrates_key = String::from("PRESCRIBED FLOWRATES");
        let prescribed_flowrates =
            if let Some(prescribed_flowrates_config) = config.get(&prescribed_flowrates_key) {
                f64::try_from(prescribed_flowrates_config)?
            } else {
                return Err(ConfigImportErrors::MissingValue {
                    key: prescribed_flowrates_key,
                });
            };
        let prescribed_velocities_key = String::from("PRESCRIBED VELOCITIES");
        let prescribed_velocities =
            if let Some(prescribed_velocities_config) = config.get(&prescribed_velocities_key) {
                f64::try_from(prescribed_velocities_config)?
            } else {
                return Err(ConfigImportErrors::MissingValue {
                    key: prescribed_velocities_key,
                });
            };

        Ok(Self {
            prescribed_elevations,
            prescribed_flowrates,
            prescribed_velocities,
        })
    }
}
