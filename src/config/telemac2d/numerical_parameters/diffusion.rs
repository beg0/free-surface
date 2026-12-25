//! # Config entries for section Telemac2d / numerical_parameters / diffusion
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

#[derive(Debug)]
pub struct Diffusion {
    pub diffusion_of_velocity: bool,
    pub finite_volume_scheme_for_tracer_diffusion: Vec<FiniteVolumeSchemeForTracerDiffusion>,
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
        let diffusion_of_velocity =
            if let Some(diffusion_of_velocity_config) = config.get(&diffusion_of_velocity_key) {
                bool::try_from(diffusion_of_velocity_config)?
            } else {
                true
            };
        let finite_volume_scheme_for_tracer_diffusion_key =
            String::from("FINITE VOLUME SCHEME FOR TRACER DIFFUSION");
        let finite_volume_scheme_for_tracer_diffusion =
            if let Some(finite_volume_scheme_for_tracer_diffusion_config) =
                config.get(&finite_volume_scheme_for_tracer_diffusion_key)
            {
                Vec::<FiniteVolumeSchemeForTracerDiffusion>::try_from(
                    finite_volume_scheme_for_tracer_diffusion_config,
                )?
            } else {
                let ret: Vec<FiniteVolumeSchemeForTracerDiffusion> = ([1, 1] as [i64; 2])
    .iter()
    .map(|value| FiniteVolumeSchemeForTracerDiffusion::try_from(*value))
    .collect::<Result<Vec<FiniteVolumeSchemeForTracerDiffusion>, ConfigImportErrors>>()?;
                ret
            };
        let finite_volume_scheme_for_velocity_diffusion_key =
            String::from("FINITE VOLUME SCHEME FOR VELOCITY DIFFUSION");
        let finite_volume_scheme_for_velocity_diffusion =
            if let Some(finite_volume_scheme_for_velocity_diffusion_config) =
                config.get(&finite_volume_scheme_for_velocity_diffusion_key)
            {
                FiniteVolumeSchemeForVelocityDiffusion::try_from(
                    finite_volume_scheme_for_velocity_diffusion_config,
                )?
            } else {
                FiniteVolumeSchemeForVelocityDiffusion::try_from(1)?
            };
        let implicitation_for_diffusion_of_velocity_key =
            String::from("IMPLICITATION FOR DIFFUSION OF VELOCITY");
        let implicitation_for_diffusion_of_velocity =
            if let Some(implicitation_for_diffusion_of_velocity_config) =
                config.get(&implicitation_for_diffusion_of_velocity_key)
            {
                f64::try_from(implicitation_for_diffusion_of_velocity_config)?
            } else {
                1_f64
            };
        let option_for_dirichlet_condition_in_fv_diffusion_key =
            String::from("OPTION FOR DIRICHLET CONDITION IN FV DIFFUSION");
        let option_for_dirichlet_condition_in_fv_diffusion =
            if let Some(option_for_dirichlet_condition_in_fv_diffusion_config) =
                config.get(&option_for_dirichlet_condition_in_fv_diffusion_key)
            {
                OptionForDirichletConditionInFvDiffusion::try_from(
                    option_for_dirichlet_condition_in_fv_diffusion_config,
                )?
            } else {
                OptionForDirichletConditionInFvDiffusion::try_from(1)?
            };
        let option_for_the_diffusion_of_velocities_key =
            String::from("OPTION FOR THE DIFFUSION OF VELOCITIES");
        let option_for_the_diffusion_of_velocities =
            if let Some(option_for_the_diffusion_of_velocities_config) =
                config.get(&option_for_the_diffusion_of_velocities_key)
            {
                OptionForTheDiffusionOfVelocities::try_from(
                    option_for_the_diffusion_of_velocities_config,
                )?
            } else {
                OptionForTheDiffusionOfVelocities::try_from(1)?
            };
        let option_for_the_rtpf_scheme_reconstructions_key =
            String::from("OPTION FOR THE RTPF SCHEME RECONSTRUCTIONS");
        let option_for_the_rtpf_scheme_reconstructions =
            if let Some(option_for_the_rtpf_scheme_reconstructions_config) =
                config.get(&option_for_the_rtpf_scheme_reconstructions_key)
            {
                OptionForTheRtpfSchemeReconstructions::try_from(
                    option_for_the_rtpf_scheme_reconstructions_config,
                )?
            } else {
                OptionForTheRtpfSchemeReconstructions::try_from(1)?
            };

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
#[derive(Debug)]
pub enum FiniteVolumeSchemeForTracerDiffusion {
    /// "explicit P1 finite element"
    ExplicitP1FiniteElement = 1,
    /// "two points flux"
    TwoPointsFlux = 2,
    /// "reconstructed two points flux"
    ReconstructedTwoPointsFlux = 3,
}

impl TryFrom<i64> for FiniteVolumeSchemeForTracerDiffusion {
    type Error = ConfigImportErrors;
    fn try_from(value: i64) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(FiniteVolumeSchemeForTracerDiffusion::ExplicitP1FiniteElement),
            2 => Ok(FiniteVolumeSchemeForTracerDiffusion::TwoPointsFlux),
            3 => Ok(FiniteVolumeSchemeForTracerDiffusion::ReconstructedTwoPointsFlux),
            _ => Err(ConfigImportErrors::UnsupportedValue {
                value: ConfigValue::from(value),
            }),
        }
    }
}
impl TryFrom<&ConfigValue> for FiniteVolumeSchemeForTracerDiffusion {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => FiniteVolumeSchemeForTracerDiffusion::try_from(*value),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "Integer".into(),
            }),
        }
    }
}

impl TryFrom<&ConfigValue> for Vec<FiniteVolumeSchemeForTracerDiffusion> {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::IntegerCollection(values) => values
                .iter()
                .map(|value| FiniteVolumeSchemeForTracerDiffusion::try_from(*value))
                .collect(),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "IntegerCollection".into(),
            }),
        }
    }
}

#[derive(Debug)]
pub enum FiniteVolumeSchemeForVelocityDiffusion {
    /// "explicit P1 finite element"
    ExplicitP1FiniteElement = 1,
    /// "two points flux"
    TwoPointsFlux = 2,
    /// "reconstructed two points flux"
    ReconstructedTwoPointsFlux = 3,
}

impl TryFrom<i64> for FiniteVolumeSchemeForVelocityDiffusion {
    type Error = ConfigImportErrors;
    fn try_from(value: i64) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(FiniteVolumeSchemeForVelocityDiffusion::ExplicitP1FiniteElement),
            2 => Ok(FiniteVolumeSchemeForVelocityDiffusion::TwoPointsFlux),
            3 => Ok(FiniteVolumeSchemeForVelocityDiffusion::ReconstructedTwoPointsFlux),
            _ => Err(ConfigImportErrors::UnsupportedValue {
                value: ConfigValue::from(value),
            }),
        }
    }
}
impl TryFrom<&ConfigValue> for FiniteVolumeSchemeForVelocityDiffusion {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => FiniteVolumeSchemeForVelocityDiffusion::try_from(*value),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "Integer".into(),
            }),
        }
    }
}

impl TryFrom<&ConfigValue> for Vec<FiniteVolumeSchemeForVelocityDiffusion> {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::IntegerCollection(values) => values
                .iter()
                .map(|value| FiniteVolumeSchemeForVelocityDiffusion::try_from(*value))
                .collect(),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "IntegerCollection".into(),
            }),
        }
    }
}

#[derive(Debug)]
pub enum OptionForDirichletConditionInFvDiffusion {
    /// "weak imposition"
    WeakImposition = 1,
    /// "strong imposition"
    StrongImposition = 2,
}

impl TryFrom<i64> for OptionForDirichletConditionInFvDiffusion {
    type Error = ConfigImportErrors;
    fn try_from(value: i64) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(OptionForDirichletConditionInFvDiffusion::WeakImposition),
            2 => Ok(OptionForDirichletConditionInFvDiffusion::StrongImposition),
            _ => Err(ConfigImportErrors::UnsupportedValue {
                value: ConfigValue::from(value),
            }),
        }
    }
}
impl TryFrom<&ConfigValue> for OptionForDirichletConditionInFvDiffusion {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => {
                OptionForDirichletConditionInFvDiffusion::try_from(*value)
            }
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "Integer".into(),
            }),
        }
    }
}

impl TryFrom<&ConfigValue> for Vec<OptionForDirichletConditionInFvDiffusion> {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::IntegerCollection(values) => values
                .iter()
                .map(|value| OptionForDirichletConditionInFvDiffusion::try_from(*value))
                .collect(),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "IntegerCollection".into(),
            }),
        }
    }
}

#[derive(Debug)]
pub enum OptionForTheDiffusionOfVelocities {
    /// "div( nu grad(U) )"
    DivNuGradU = 1,
    /// "1/h div ( h nu grad(U)"
    InverseOfhDivHNuGradU = 2,
}

impl TryFrom<i64> for OptionForTheDiffusionOfVelocities {
    type Error = ConfigImportErrors;
    fn try_from(value: i64) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(OptionForTheDiffusionOfVelocities::DivNuGradU),
            2 => Ok(OptionForTheDiffusionOfVelocities::InverseOfhDivHNuGradU),
            _ => Err(ConfigImportErrors::UnsupportedValue {
                value: ConfigValue::from(value),
            }),
        }
    }
}
impl TryFrom<&ConfigValue> for OptionForTheDiffusionOfVelocities {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => OptionForTheDiffusionOfVelocities::try_from(*value),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "Integer".into(),
            }),
        }
    }
}

impl TryFrom<&ConfigValue> for Vec<OptionForTheDiffusionOfVelocities> {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::IntegerCollection(values) => values
                .iter()
                .map(|value| OptionForTheDiffusionOfVelocities::try_from(*value))
                .collect(),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "IntegerCollection".into(),
            }),
        }
    }
}

#[derive(Debug)]
pub enum OptionForTheRtpfSchemeReconstructions {
    /// "reconstructions with subcell gradients"
    ReconstructionsWithSubcellGradients = 1,
    /// "reconstructions with cell gradients"
    ReconstructionsWithCellGradients = 2,
}

impl TryFrom<i64> for OptionForTheRtpfSchemeReconstructions {
    type Error = ConfigImportErrors;
    fn try_from(value: i64) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(OptionForTheRtpfSchemeReconstructions::ReconstructionsWithSubcellGradients),
            2 => Ok(OptionForTheRtpfSchemeReconstructions::ReconstructionsWithCellGradients),
            _ => Err(ConfigImportErrors::UnsupportedValue {
                value: ConfigValue::from(value),
            }),
        }
    }
}
impl TryFrom<&ConfigValue> for OptionForTheRtpfSchemeReconstructions {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => OptionForTheRtpfSchemeReconstructions::try_from(*value),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "Integer".into(),
            }),
        }
    }
}

impl TryFrom<&ConfigValue> for Vec<OptionForTheRtpfSchemeReconstructions> {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::IntegerCollection(values) => values
                .iter()
                .map(|value| OptionForTheRtpfSchemeReconstructions::try_from(*value))
                .collect(),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "IntegerCollection".into(),
            }),
        }
    }
}
