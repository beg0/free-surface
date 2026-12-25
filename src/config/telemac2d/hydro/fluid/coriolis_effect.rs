//! # Config entries for section Telemac2d / hydro / fluid / coriolis_effect
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

pub struct CoriolisEffect {
    pub coriolis: bool,
    pub coriolis_coefficient: f64,
}

impl CoriolisEffect {
    /// Create a CoriolisEffect from a [casfile]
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
    /// let cfg = CoriolisEffect::try_from_config(casfile).unwrap();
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
        let coriolis_key = String::from("CORIOLIS");
        let coriolis_config = config
            .get(&coriolis_key)
            .ok_or(ConfigImportErrors::MissingValue { key: coriolis_key })?;
        let coriolis = bool::try_from(coriolis_config)?;
        let coriolis_coefficient_key = String::from("CORIOLIS COEFFICIENT");
        let coriolis_coefficient_config =
            config
                .get(&coriolis_coefficient_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: coriolis_coefficient_key,
                })?;
        let coriolis_coefficient = f64::try_from(coriolis_coefficient_config)?;

        Ok(Self {
            coriolis,
            coriolis_coefficient,
        })
    }
}
