//! # Config entries for section Telemac2d / hydro / fluid
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

pub mod coriolis_effect;
pub mod secondary_currents_info;
pub mod tsunami;
use coriolis_effect::CoriolisEffect;
use secondary_currents_info::SecondaryCurrentsInfo;
use tsunami::Tsunami;

#[derive(Debug)]
pub struct Fluid {
    pub coriolis_effect: CoriolisEffect,
    pub secondary_currents_info: SecondaryCurrentsInfo,
    pub tsunami: Tsunami,
}

impl Fluid {
    /// Create a Fluid from a [casfile]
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
    /// let cfg = Fluid::try_from_config(casfile).unwrap();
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
        let coriolis_effect = CoriolisEffect::try_from_config(config)?;
        let secondary_currents_info = SecondaryCurrentsInfo::try_from_config(config)?;
        let tsunami = Tsunami::try_from_config(config)?;

        Ok(Self {
            coriolis_effect,
            secondary_currents_info,
            tsunami,
        })
    }
}
