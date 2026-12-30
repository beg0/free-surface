//! # Config entries for section Telemac2d / particle_transport
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

pub mod algae;
pub mod brownian_motion;
pub mod drogues;
pub mod lagrangian_drifts;
pub mod oil_spill;
use algae::Algae;
use brownian_motion::BrownianMotion;
use drogues::Drogues;
use lagrangian_drifts::LagrangianDrifts;
use oil_spill::OilSpill;

#[derive(Debug)]
pub struct ParticleTransport {
    pub algae: Algae,
    pub brownian_motion: BrownianMotion,
    pub drogues: Drogues,
    pub lagrangian_drifts: LagrangianDrifts,
    pub oil_spill: OilSpill,
}

impl ParticleTransport {
    /// Create a ParticleTransport from a [casfile]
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
    /// let cfg = ParticleTransport::try_from_config(casfile).unwrap();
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
        let algae = Algae::try_from_config(config)?;
        let brownian_motion = BrownianMotion::try_from_config(config)?;
        let drogues = Drogues::try_from_config(config)?;
        let lagrangian_drifts = LagrangianDrifts::try_from_config(config)?;
        let oil_spill = OilSpill::try_from_config(config)?;

        Ok(Self {
            algae,
            brownian_motion,
            drogues,
            lagrangian_drifts,
            oil_spill,
        })
    }
}
