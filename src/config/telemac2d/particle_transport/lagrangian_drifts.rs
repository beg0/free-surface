//! # Config entries for section Telemac2d / particle_transport / lagrangian_drifts
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

#[derive(Debug)]
pub struct LagrangianDrifts {
    pub number_of_lagrangian_drifts: i64,
}

impl LagrangianDrifts {
    /// Create a LagrangianDrifts from a [casfile]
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
    /// let cfg = LagrangianDrifts::try_from_config(casfile).unwrap();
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
        let number_of_lagrangian_drifts_key = String::from("NUMBER OF LAGRANGIAN DRIFTS");
        let number_of_lagrangian_drifts = if let Some(number_of_lagrangian_drifts_config) =
            config.get(&number_of_lagrangian_drifts_key)
        {
            i64::try_from(number_of_lagrangian_drifts_config)?
        } else {
            0_i64
        };

        Ok(Self {
            number_of_lagrangian_drifts,
        })
    }
}
