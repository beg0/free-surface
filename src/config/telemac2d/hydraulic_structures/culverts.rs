//! # Config entries for section Telemac2d / hydraulic_structures / culverts
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

pub struct Culverts {
    pub culverts_data_file: String,
    pub number_of_culverts: i64,
    pub option_for_culverts: i64,
}

impl Culverts {
    /// Create a Culverts from a [casfile]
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
    /// let cfg = Culverts::try_from_config(casfile).unwrap();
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
        let culverts_data_file_key = String::from("CULVERTS DATA FILE");
        let culverts_data_file_config =
            config
                .get(&culverts_data_file_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: culverts_data_file_key,
                })?;
        let culverts_data_file = String::try_from(culverts_data_file_config)?;
        let number_of_culverts_key = String::from("NUMBER OF CULVERTS");
        let number_of_culverts_config =
            config
                .get(&number_of_culverts_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: number_of_culverts_key,
                })?;
        let number_of_culverts = i64::try_from(number_of_culverts_config)?;
        let option_for_culverts_key = String::from("OPTION FOR CULVERTS");
        let option_for_culverts_config =
            config
                .get(&option_for_culverts_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: option_for_culverts_key,
                })?;
        let option_for_culverts = i64::try_from(option_for_culverts_config)?;

        Ok(Self {
            culverts_data_file,
            number_of_culverts,
            option_for_culverts,
        })
    }
}
