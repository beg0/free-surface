//! # Config entries for section Telemac2d / numerical_parameters / diffusion
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

pub struct Diffusion {
    pub diffusion_of_velocity: bool,
    pub finite_volume_scheme_for_tracer_diffusion: FiniteVolumeSchemeForTracerDiffusion,
    pub finite_volume_scheme_for_velocity_diffusion: FiniteVolumeSchemeForVelocityDiffusion,
    pub implicitation_for_diffusion_of_velocity: f64,
    pub option_for_dirichlet_condition_in_fv_diffusion: OptionForDirichletConditionInFvDiffusion,
    pub option_for_the_diffusion_of_velocities: OptionForTheDiffusionOfVelocities,
    pub option_for_the_rtpf_scheme_reconstructions: OptionForTheRtpfSchemeReconstructions,
}

impl Diffusion {
    /// Create a Diffusion from a [casfile]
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
    /// let cfg = Diffusion::try_from_config(casfile).unwrap();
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
        let diffusion_of_velocity_key = String::from("DIFFUSION OF VELOCITY");
        let diffusion_of_velocity_config =
            config
                .get(&diffusion_of_velocity_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: diffusion_of_velocity_key,
                })?;
        let diffusion_of_velocity = bool::try_from(diffusion_of_velocity_config)?;
        let finite_volume_scheme_for_tracer_diffusion_key =
            String::from("FINITE VOLUME SCHEME FOR TRACER DIFFUSION");
        let finite_volume_scheme_for_tracer_diffusion_config = config
            .get(&finite_volume_scheme_for_tracer_diffusion_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: finite_volume_scheme_for_tracer_diffusion_key,
            })?;
        let finite_volume_scheme_for_tracer_diffusion =
            FiniteVolumeSchemeForTracerDiffusion::try_from(
                finite_volume_scheme_for_tracer_diffusion_config,
            )?;
        let finite_volume_scheme_for_velocity_diffusion_key =
            String::from("FINITE VOLUME SCHEME FOR VELOCITY DIFFUSION");
        let finite_volume_scheme_for_velocity_diffusion_config = config
            .get(&finite_volume_scheme_for_velocity_diffusion_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: finite_volume_scheme_for_velocity_diffusion_key,
            })?;
        let finite_volume_scheme_for_velocity_diffusion =
            FiniteVolumeSchemeForVelocityDiffusion::try_from(
                finite_volume_scheme_for_velocity_diffusion_config,
            )?;
        let implicitation_for_diffusion_of_velocity_key =
            String::from("IMPLICITATION FOR DIFFUSION OF VELOCITY");
        let implicitation_for_diffusion_of_velocity_config = config
            .get(&implicitation_for_diffusion_of_velocity_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: implicitation_for_diffusion_of_velocity_key,
            })?;
        let implicitation_for_diffusion_of_velocity =
            f64::try_from(implicitation_for_diffusion_of_velocity_config)?;
        let option_for_dirichlet_condition_in_fv_diffusion_key =
            String::from("OPTION FOR DIRICHLET CONDITION IN FV DIFFUSION");
        let option_for_dirichlet_condition_in_fv_diffusion_config = config
            .get(&option_for_dirichlet_condition_in_fv_diffusion_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: option_for_dirichlet_condition_in_fv_diffusion_key,
            })?;
        let option_for_dirichlet_condition_in_fv_diffusion =
            OptionForDirichletConditionInFvDiffusion::try_from(
                option_for_dirichlet_condition_in_fv_diffusion_config,
            )?;
        let option_for_the_diffusion_of_velocities_key =
            String::from("OPTION FOR THE DIFFUSION OF VELOCITIES");
        let option_for_the_diffusion_of_velocities_config = config
            .get(&option_for_the_diffusion_of_velocities_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: option_for_the_diffusion_of_velocities_key,
            })?;
        let option_for_the_diffusion_of_velocities = OptionForTheDiffusionOfVelocities::try_from(
            option_for_the_diffusion_of_velocities_config,
        )?;
        let option_for_the_rtpf_scheme_reconstructions_key =
            String::from("OPTION FOR THE RTPF SCHEME RECONSTRUCTIONS");
        let option_for_the_rtpf_scheme_reconstructions_config = config
            .get(&option_for_the_rtpf_scheme_reconstructions_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: option_for_the_rtpf_scheme_reconstructions_key,
            })?;
        let option_for_the_rtpf_scheme_reconstructions =
            OptionForTheRtpfSchemeReconstructions::try_from(
                option_for_the_rtpf_scheme_reconstructions_config,
            )?;

        Ok(Self {
            diffusion_of_velocity,
            finite_volume_scheme_for_tracer_diffusion,
            finite_volume_scheme_for_velocity_diffusion,
            implicitation_for_diffusion_of_velocity,
            option_for_dirichlet_condition_in_fv_diffusion,
            option_for_the_diffusion_of_velocities,
            option_for_the_rtpf_scheme_reconstructions,
        })
    }
}
pub enum FiniteVolumeSchemeForTracerDiffusion {
    /// "explicit P1 finite element"
    ExplicitP1FiniteElement = 1,
    /// "two points flux"
    TwoPointsFlux = 2,
    /// "reconstructed two points flux"
    ReconstructedTwoPointsFlux = 3,
}

impl TryFrom<&ConfigValue> for FiniteVolumeSchemeForTracerDiffusion {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => match value {
                1 => Ok(FiniteVolumeSchemeForTracerDiffusion::ExplicitP1FiniteElement),
                2 => Ok(FiniteVolumeSchemeForTracerDiffusion::TwoPointsFlux),
                3 => Ok(FiniteVolumeSchemeForTracerDiffusion::ReconstructedTwoPointsFlux),
                _ => Err(ConfigImportErrors::UnsupportedValue {
                    value: config.clone(),
                }),
            },
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "Integer".into(),
            }),
        }
    }
}

pub enum FiniteVolumeSchemeForVelocityDiffusion {
    /// "explicit P1 finite element"
    ExplicitP1FiniteElement = 1,
    /// "two points flux"
    TwoPointsFlux = 2,
    /// "reconstructed two points flux"
    ReconstructedTwoPointsFlux = 3,
}

impl TryFrom<&ConfigValue> for FiniteVolumeSchemeForVelocityDiffusion {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => match value {
                1 => Ok(FiniteVolumeSchemeForVelocityDiffusion::ExplicitP1FiniteElement),
                2 => Ok(FiniteVolumeSchemeForVelocityDiffusion::TwoPointsFlux),
                3 => Ok(FiniteVolumeSchemeForVelocityDiffusion::ReconstructedTwoPointsFlux),
                _ => Err(ConfigImportErrors::UnsupportedValue {
                    value: config.clone(),
                }),
            },
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "Integer".into(),
            }),
        }
    }
}

pub enum OptionForDirichletConditionInFvDiffusion {
    /// "weak imposition"
    WeakImposition = 1,
    /// "strong imposition"
    StrongImposition = 2,
}

impl TryFrom<&ConfigValue> for OptionForDirichletConditionInFvDiffusion {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => match value {
                1 => Ok(OptionForDirichletConditionInFvDiffusion::WeakImposition),
                2 => Ok(OptionForDirichletConditionInFvDiffusion::StrongImposition),
                _ => Err(ConfigImportErrors::UnsupportedValue {
                    value: config.clone(),
                }),
            },
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "Integer".into(),
            }),
        }
    }
}

pub enum OptionForTheDiffusionOfVelocities {
    /// "div( nu grad(U) )"
    DivNuGradU = 1,
    /// "1/h div ( h nu grad(U)"
    InverseOfhDivHNuGradU = 2,
}

impl TryFrom<&ConfigValue> for OptionForTheDiffusionOfVelocities {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => match value {
                1 => Ok(OptionForTheDiffusionOfVelocities::DivNuGradU),
                2 => Ok(OptionForTheDiffusionOfVelocities::InverseOfhDivHNuGradU),
                _ => Err(ConfigImportErrors::UnsupportedValue {
                    value: config.clone(),
                }),
            },
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "Integer".into(),
            }),
        }
    }
}

pub enum OptionForTheRtpfSchemeReconstructions {
    /// "reconstructions with subcell gradients"
    ReconstructionsWithSubcellGradients = 1,
    /// "reconstructions with cell gradients"
    ReconstructionsWithCellGradients = 2,
}

impl TryFrom<&ConfigValue> for OptionForTheRtpfSchemeReconstructions {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => match value {
                1 => Ok(OptionForTheRtpfSchemeReconstructions::ReconstructionsWithSubcellGradients),
                2 => Ok(OptionForTheRtpfSchemeReconstructions::ReconstructionsWithCellGradients),
                _ => Err(ConfigImportErrors::UnsupportedValue {
                    value: config.clone(),
                }),
            },
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "Integer".into(),
            }),
        }
    }
}
