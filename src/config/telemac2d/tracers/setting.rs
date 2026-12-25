//! # Config entries for section Telemac2d / tracers / setting
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

#[derive(Debug)]
pub struct Setting {
    pub density_effects: bool,
    pub initial_values_of_tracers: Vec<f64>,
    pub mean_temperature: f64,
    pub names_of_tracers: String,
    pub number_of_tracers: i64,
}

impl Setting {
    /// Create a Setting from a [casfile]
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
    /// let cfg = Setting::try_from_config(casfile).unwrap();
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
        let density_effects_key = String::from("DENSITY EFFECTS");
        let density_effects = if let Some(density_effects_config) = config.get(&density_effects_key)
        {
            bool::try_from(density_effects_config)?
        } else {
            false
        };
        let initial_values_of_tracers_key = String::from("INITIAL VALUES OF TRACERS");
        let initial_values_of_tracers = if let Some(initial_values_of_tracers_config) =
            config.get(&initial_values_of_tracers_key)
        {
            Vec::<f64>::try_from(initial_values_of_tracers_config)?
        } else {
            vec![0.0, 0.0]
        };
        let mean_temperature_key = String::from("MEAN TEMPERATURE");
        let mean_temperature =
            if let Some(mean_temperature_config) = config.get(&mean_temperature_key) {
                f64::try_from(mean_temperature_config)?
            } else {
                20_f64
            };
        let names_of_tracers_key = String::from("NAMES OF TRACERS");
        let names_of_tracers =
            if let Some(names_of_tracers_config) = config.get(&names_of_tracers_key) {
                String::try_from(names_of_tracers_config)?
            } else {
                return Err(ConfigImportErrors::MissingValue {
                    key: names_of_tracers_key,
                });
            };
        let number_of_tracers_key = String::from("NUMBER OF TRACERS");
        let number_of_tracers =
            if let Some(number_of_tracers_config) = config.get(&number_of_tracers_key) {
                i64::try_from(number_of_tracers_config)?
            } else {
                0_i64
            };

        Ok(Self {
            density_effects,
            initial_values_of_tracers,
            mean_temperature,
            names_of_tracers,
            number_of_tracers,
        })
    }
}
