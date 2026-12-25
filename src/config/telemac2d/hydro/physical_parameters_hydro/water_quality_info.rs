//! # Config entries for section Telemac2d / hydro / physical_parameters_hydro / water_quality_info
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

pub struct WaterQualityInfo {
    pub water_quality_process: i64,
}

impl WaterQualityInfo {
    /// Create a WaterQualityInfo from a [casfile]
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
    /// let cfg = WaterQualityInfo::try_from_config(casfile).unwrap();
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
        let water_quality_process_key = String::from("WATER QUALITY PROCESS");
        let water_quality_process_config =
            config
                .get(&water_quality_process_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: water_quality_process_key,
                })?;
        let water_quality_process = i64::try_from(water_quality_process_config)?;

        Ok(Self {
            water_quality_process,
        })
    }
}
