//! # Config entries for section Telemac2d / coupling / nestor_info
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

pub struct NestorInfo {
    pub nestor: bool,
    pub nestor_action_file: String,
    pub nestor_polygon_file: String,
    pub nestor_restart_file: String,
    pub nestor_surface_reference_file: String,
}

impl NestorInfo {
    /// Create a NestorInfo from a [casfile]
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
    /// let cfg = NestorInfo::try_from_config(casfile).unwrap();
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
        let nestor_key = String::from("NESTOR");
        let nestor_config = config
            .get(&nestor_key)
            .ok_or(ConfigImportErrors::MissingValue { key: nestor_key })?;
        let nestor = bool::try_from(nestor_config)?;
        let nestor_action_file_key = String::from("NESTOR ACTION FILE");
        let nestor_action_file_config =
            config
                .get(&nestor_action_file_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: nestor_action_file_key,
                })?;
        let nestor_action_file = String::try_from(nestor_action_file_config)?;
        let nestor_polygon_file_key = String::from("NESTOR POLYGON FILE");
        let nestor_polygon_file_config =
            config
                .get(&nestor_polygon_file_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: nestor_polygon_file_key,
                })?;
        let nestor_polygon_file = String::try_from(nestor_polygon_file_config)?;
        let nestor_restart_file_key = String::from("NESTOR RESTART FILE");
        let nestor_restart_file_config =
            config
                .get(&nestor_restart_file_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: nestor_restart_file_key,
                })?;
        let nestor_restart_file = String::try_from(nestor_restart_file_config)?;
        let nestor_surface_reference_file_key = String::from("NESTOR SURFACE REFERENCE FILE");
        let nestor_surface_reference_file_config = config
            .get(&nestor_surface_reference_file_key)
            .ok_or(ConfigImportErrors::MissingValue {
            key: nestor_surface_reference_file_key,
        })?;
        let nestor_surface_reference_file = String::try_from(nestor_surface_reference_file_config)?;

        Ok(Self {
            nestor,
            nestor_action_file,
            nestor_polygon_file,
            nestor_restart_file,
            nestor_surface_reference_file,
        })
    }
}
