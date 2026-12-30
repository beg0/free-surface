//! # Config entries for Telemac2d
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

pub mod computation_environment;
pub mod coupling;
pub mod general_parameters;
pub mod hydraulic_structures;
pub mod hydro;
pub mod internal;
pub mod numerical_parameters;
pub mod particle_transport;
pub mod tidal_flats_info;
pub mod tides;
pub mod tracers;
pub mod turbulence;
use computation_environment::ComputationEnvironment;
use coupling::Coupling;
use general_parameters::GeneralParameters;
use hydraulic_structures::HydraulicStructures;
use hydro::Hydro;
use internal::Internal;
use numerical_parameters::NumericalParameters;
use particle_transport::ParticleTransport;
use tidal_flats_info::TidalFlatsInfo;
use tides::Tides;
use tracers::Tracers;
use turbulence::Turbulence;

#[derive(Debug)]
pub struct Telemac2d {
    pub computation_environment: ComputationEnvironment,
    pub coupling: Coupling,
    pub general_parameters: GeneralParameters,
    pub hydraulic_structures: HydraulicStructures,
    pub hydro: Hydro,
    pub internal: Internal,
    pub numerical_parameters: NumericalParameters,
    pub particle_transport: ParticleTransport,
    pub tidal_flats_info: TidalFlatsInfo,
    pub tides: Tides,
    pub tracers: Tracers,
    pub turbulence: Turbulence,
}

impl Telemac2d {
    /// Create a Telemac2d from a [casfile]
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
    /// let cfg = Telemac2d::try_from_config(casfile).unwrap();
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
        let computation_environment = ComputationEnvironment::try_from_config(config)?;
        let coupling = Coupling::try_from_config(config)?;
        let general_parameters = GeneralParameters::try_from_config(config)?;
        let hydraulic_structures = HydraulicStructures::try_from_config(config)?;
        let hydro = Hydro::try_from_config(config)?;
        let internal = Internal::try_from_config(config)?;
        let numerical_parameters = NumericalParameters::try_from_config(config)?;
        let particle_transport = ParticleTransport::try_from_config(config)?;
        let tidal_flats_info = TidalFlatsInfo::try_from_config(config)?;
        let tides = Tides::try_from_config(config)?;
        let tracers = Tracers::try_from_config(config)?;
        let turbulence = Turbulence::try_from_config(config)?;

        Ok(Self {
            computation_environment,
            coupling,
            general_parameters,
            hydraulic_structures,
            hydro,
            internal,
            numerical_parameters,
            particle_transport,
            tidal_flats_info,
            tides,
            tracers,
            turbulence,
        })
    }
}
