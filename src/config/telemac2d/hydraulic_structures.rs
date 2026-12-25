//! # Config entries for section Telemac2d / hydraulic_structures
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

pub mod breaches;
pub mod culverts;
pub mod weirs;
use breaches::Breaches;
use culverts::Culverts;
use weirs::Weirs;

#[derive(Debug)]
pub struct HydraulicStructures {
    pub breaches: Breaches,
    pub culverts: Culverts,
    pub weirs: Weirs,
}

impl HydraulicStructures {
    /// Create a HydraulicStructures from a [casfile]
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
    /// let cfg = HydraulicStructures::try_from_config(casfile).unwrap();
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
        let breaches = Breaches::try_from_config(config)?;
        let culverts = Culverts::try_from_config(config)?;
        let weirs = Weirs::try_from_config(config)?;

        Ok(Self {
            breaches,
            culverts,
            weirs,
        })
    }
}
