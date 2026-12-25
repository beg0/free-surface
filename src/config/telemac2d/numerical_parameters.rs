//! # Config entries for section Telemac2d / numerical_parameters
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

pub mod advanced;
pub mod advection_info;
pub mod automatic_differentiation;
pub mod diffusion;
pub mod discretisations_implicitation;
pub mod propagation_info;
pub mod solver_info;
use advanced::Advanced;
use advection_info::AdvectionInfo;
use automatic_differentiation::AutomaticDifferentiation;
use diffusion::Diffusion;
use discretisations_implicitation::DiscretisationsImplicitation;
use propagation_info::PropagationInfo;
use solver_info::SolverInfo;

#[derive(Debug)]
pub struct NumericalParameters {
    pub advanced: Advanced,
    pub advection_info: AdvectionInfo,
    pub automatic_differentiation: AutomaticDifferentiation,
    pub diffusion: Diffusion,
    pub discretisations_implicitation: DiscretisationsImplicitation,
    pub propagation_info: PropagationInfo,
    pub solver_info: SolverInfo,
}

impl NumericalParameters {
    /// Create a NumericalParameters from a [casfile]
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
    /// let cfg = NumericalParameters::try_from_config(casfile).unwrap();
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
        let advanced = Advanced::try_from_config(config)?;
        let advection_info = AdvectionInfo::try_from_config(config)?;
        let automatic_differentiation = AutomaticDifferentiation::try_from_config(config)?;
        let diffusion = Diffusion::try_from_config(config)?;
        let discretisations_implicitation = DiscretisationsImplicitation::try_from_config(config)?;
        let propagation_info = PropagationInfo::try_from_config(config)?;
        let solver_info = SolverInfo::try_from_config(config)?;

        Ok(Self {
            advanced,
            advection_info,
            automatic_differentiation,
            diffusion,
            discretisations_implicitation,
            propagation_info,
            solver_info,
        })
    }
}
