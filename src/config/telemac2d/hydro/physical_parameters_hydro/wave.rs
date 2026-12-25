//! # Config entries for section Telemac2d / hydro / physical_parameters_hydro / wave
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

pub struct Wave {
    pub record_number_in_wave_file: i64,
    pub wave_driven_currents: bool,
    pub wave_enhanced_friction_factor: bool,
}

impl Wave {
    /// Create a Wave from a [casfile]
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
    /// let cfg = Wave::try_from_config(casfile).unwrap();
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
        let record_number_in_wave_file_key = String::from("RECORD NUMBER IN WAVE FILE");
        let record_number_in_wave_file_config = config.get(&record_number_in_wave_file_key).ok_or(
            ConfigImportErrors::MissingValue {
                key: record_number_in_wave_file_key,
            },
        )?;
        let record_number_in_wave_file = i64::try_from(record_number_in_wave_file_config)?;
        let wave_driven_currents_key = String::from("WAVE DRIVEN CURRENTS");
        let wave_driven_currents_config =
            config
                .get(&wave_driven_currents_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: wave_driven_currents_key,
                })?;
        let wave_driven_currents = bool::try_from(wave_driven_currents_config)?;
        let wave_enhanced_friction_factor_key = String::from("WAVE ENHANCED FRICTION FACTOR");
        let wave_enhanced_friction_factor_config = config
            .get(&wave_enhanced_friction_factor_key)
            .ok_or(ConfigImportErrors::MissingValue {
            key: wave_enhanced_friction_factor_key,
        })?;
        let wave_enhanced_friction_factor = bool::try_from(wave_enhanced_friction_factor_config)?;

        Ok(Self {
            record_number_in_wave_file,
            wave_driven_currents,
            wave_enhanced_friction_factor,
        })
    }
}
