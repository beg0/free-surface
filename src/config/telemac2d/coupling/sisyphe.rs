//! # Config entries for section Telemac2d / coupling / sisyphe
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

pub struct Sisyphe {
    pub coupling_period_for_sisyphe: i64,
    pub sisyphe_steering_file: String,
}

impl Sisyphe {
    /// Create a Sisyphe from a [casfile]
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
    /// let cfg = Sisyphe::try_from_config(casfile).unwrap();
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
        let coupling_period_for_sisyphe_key = String::from("COUPLING PERIOD FOR SISYPHE");
        let coupling_period_for_sisyphe_config = config
            .get(&coupling_period_for_sisyphe_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: coupling_period_for_sisyphe_key,
            })?;
        let coupling_period_for_sisyphe = i64::try_from(coupling_period_for_sisyphe_config)?;
        let sisyphe_steering_file_key = String::from("SISYPHE STEERING FILE");
        let sisyphe_steering_file_config =
            config
                .get(&sisyphe_steering_file_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: sisyphe_steering_file_key,
                })?;
        let sisyphe_steering_file = String::try_from(sisyphe_steering_file_config)?;

        Ok(Self {
            coupling_period_for_sisyphe,
            sisyphe_steering_file,
        })
    }
}
