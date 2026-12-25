//! # Config entries for section Telemac2d / hydro / fluid / secondary_currents_info
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

pub struct SecondaryCurrentsInfo {
    pub dissipation_coefficient_for_secondary_currents: f64,
    pub production_coefficient_for_secondary_currents: f64,
    pub secondary_currents: bool,
}

impl SecondaryCurrentsInfo {
    /// Create a SecondaryCurrentsInfo from a [casfile]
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
    /// let cfg = SecondaryCurrentsInfo::try_from_config(casfile).unwrap();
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
        let dissipation_coefficient_for_secondary_currents_key =
            String::from("DISSIPATION COEFFICIENT FOR SECONDARY CURRENTS");
        let dissipation_coefficient_for_secondary_currents_config = config
            .get(&dissipation_coefficient_for_secondary_currents_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: dissipation_coefficient_for_secondary_currents_key,
            })?;
        let dissipation_coefficient_for_secondary_currents =
            f64::try_from(dissipation_coefficient_for_secondary_currents_config)?;
        let production_coefficient_for_secondary_currents_key =
            String::from("PRODUCTION COEFFICIENT FOR SECONDARY CURRENTS");
        let production_coefficient_for_secondary_currents_config = config
            .get(&production_coefficient_for_secondary_currents_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: production_coefficient_for_secondary_currents_key,
            })?;
        let production_coefficient_for_secondary_currents =
            f64::try_from(production_coefficient_for_secondary_currents_config)?;
        let secondary_currents_key = String::from("SECONDARY CURRENTS");
        let secondary_currents_config =
            config
                .get(&secondary_currents_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: secondary_currents_key,
                })?;
        let secondary_currents = bool::try_from(secondary_currents_config)?;

        Ok(Self {
            dissipation_coefficient_for_secondary_currents,
            production_coefficient_for_secondary_currents,
            secondary_currents,
        })
    }
}
