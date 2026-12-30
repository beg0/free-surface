//! # Config entries for section Telemac2d / tracers / meteorology_tra
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

#[derive(Debug)]
pub struct MeteorologyTra {
    pub values_of_tracers_in_the_rain: f64,
}

impl MeteorologyTra {
    /// Create a MeteorologyTra from a [casfile]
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
    /// let cfg = MeteorologyTra::try_from_config(casfile).unwrap();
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
        let values_of_tracers_in_the_rain_key = String::from("VALUES OF TRACERS IN THE RAIN");
        let values_of_tracers_in_the_rain = if let Some(values_of_tracers_in_the_rain_config) =
            config.get(&values_of_tracers_in_the_rain_key)
        {
            f64::try_from(values_of_tracers_in_the_rain_config)?
        } else {
            return Err(ConfigImportErrors::MissingValue {
                key: values_of_tracers_in_the_rain_key,
            });
        };

        Ok(Self {
            values_of_tracers_in_the_rain,
        })
    }
}
