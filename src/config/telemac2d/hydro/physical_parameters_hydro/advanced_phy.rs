//! # Config entries for section Telemac2d / hydro / physical_parameters_hydro / advanced_phy
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

#[derive(Debug)]
pub struct AdvancedPhy {
    pub gravity_acceleration: f64,
    pub vertical_structures: bool,
    pub water_density: f64,
}

impl AdvancedPhy {
    /// Create a AdvancedPhy from a [casfile]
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
    /// let cfg = AdvancedPhy::try_from_config(casfile).unwrap();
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
        let gravity_acceleration_key = String::from("GRAVITY ACCELERATION");
        let gravity_acceleration =
            if let Some(gravity_acceleration_config) = config.get(&gravity_acceleration_key) {
                f64::try_from(gravity_acceleration_config)?
            } else {
                9.81_f64
            };
        let vertical_structures_key = String::from("VERTICAL STRUCTURES");
        let vertical_structures =
            if let Some(vertical_structures_config) = config.get(&vertical_structures_key) {
                bool::try_from(vertical_structures_config)?
            } else {
                false
            };
        let water_density_key = String::from("WATER DENSITY");
        let water_density = if let Some(water_density_config) = config.get(&water_density_key) {
            f64::try_from(water_density_config)?
        } else {
            1000_f64
        };

        Ok(Self {
            gravity_acceleration,
            vertical_structures,
            water_density,
        })
    }
}
