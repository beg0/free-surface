//! # Config entries for section Telemac2d / tracers / solver_tra
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

#[derive(Debug)]
pub struct SolverTra {
    pub preconditioning_for_diffusion_of_tracers: PreconditioningForDiffusionOfTracers,
    pub solver_for_diffusion_of_tracers: Vec<SolverForDiffusionOfTracers>,
    pub solver_option_for_tracers_diffusion: i64,
}

impl SolverTra {
    /// Create a SolverTra from a [casfile]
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
    /// let cfg = SolverTra::try_from_config(casfile).unwrap();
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
        let preconditioning_for_diffusion_of_tracers_key =
            String::from("PRECONDITIONING FOR DIFFUSION OF TRACERS");
        let preconditioning_for_diffusion_of_tracers =
            if let Some(preconditioning_for_diffusion_of_tracers_config) =
                config.get(&preconditioning_for_diffusion_of_tracers_key)
            {
                PreconditioningForDiffusionOfTracers::try_from(
                    preconditioning_for_diffusion_of_tracers_config,
                )?
            } else {
                PreconditioningForDiffusionOfTracers::try_from(2)?
            };
        let solver_for_diffusion_of_tracers_key = String::from("SOLVER FOR DIFFUSION OF TRACERS");
        let solver_for_diffusion_of_tracers = if let Some(solver_for_diffusion_of_tracers_config) =
            config.get(&solver_for_diffusion_of_tracers_key)
        {
            Vec::<SolverForDiffusionOfTracers>::try_from(solver_for_diffusion_of_tracers_config)?
        } else {
            let ret: Vec<SolverForDiffusionOfTracers> = ([1, 1] as [i64; 2])
                .iter()
                .map(|value| SolverForDiffusionOfTracers::try_from(*value))
                .collect::<Result<Vec<SolverForDiffusionOfTracers>, ConfigImportErrors>>()?;
            ret
        };
        let solver_option_for_tracers_diffusion_key =
            String::from("SOLVER OPTION FOR TRACERS DIFFUSION");
        let solver_option_for_tracers_diffusion =
            if let Some(solver_option_for_tracers_diffusion_config) =
                config.get(&solver_option_for_tracers_diffusion_key)
            {
                i64::try_from(solver_option_for_tracers_diffusion_config)?
            } else {
                2_i64
            };

        Ok(Self {
            preconditioning_for_diffusion_of_tracers,
            solver_for_diffusion_of_tracers,
            solver_option_for_tracers_diffusion,
        })
    }
}
#[derive(Debug)]
pub enum PreconditioningForDiffusionOfTracers {
    /// "no preconditioning"
    NoPreconditioning = 0,
    /// "diagonal"
    Diagonal = 2,
    /// "Crout"
    Crout = 7,
    /// "diagonal and Crout"
    DiagonalAndCrout = 14,
}

impl TryFrom<i64> for PreconditioningForDiffusionOfTracers {
    type Error = ConfigImportErrors;
    fn try_from(value: i64) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(PreconditioningForDiffusionOfTracers::NoPreconditioning),
            2 => Ok(PreconditioningForDiffusionOfTracers::Diagonal),
            7 => Ok(PreconditioningForDiffusionOfTracers::Crout),
            14 => Ok(PreconditioningForDiffusionOfTracers::DiagonalAndCrout),
            _ => Err(ConfigImportErrors::UnsupportedValue {
                value: ConfigValue::from(value),
            }),
        }
    }
}
impl TryFrom<&ConfigValue> for PreconditioningForDiffusionOfTracers {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => PreconditioningForDiffusionOfTracers::try_from(*value),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "Integer".into(),
            }),
        }
    }
}

impl TryFrom<&ConfigValue> for Vec<PreconditioningForDiffusionOfTracers> {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::IntegerCollection(values) => values
                .iter()
                .map(|value| PreconditioningForDiffusionOfTracers::try_from(*value))
                .collect(),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "IntegerCollection".into(),
            }),
        }
    }
}

#[derive(Debug)]
pub enum SolverForDiffusionOfTracers {
    /// "conjugate gradient"
    ConjugateGradient = 1,
    /// "conjugate residual"
    ConjugateResidual = 2,
    /// "conjugate gradient on a normal equation"
    ConjugateGradientOnANormalEquation = 3,
    /// "minimum error"
    MinimumError = 4,
    /// "squared conjugate gradient"
    SquaredConjugateGradient = 5,
    /// "cgstab"
    Cgstab = 6,
    /// "gmres (see solver option for tracers diffusion)"
    GmresSeeSolverOptionForTracersDiffusion = 7,
    /// "direct"
    Direct = 8,
}

impl TryFrom<i64> for SolverForDiffusionOfTracers {
    type Error = ConfigImportErrors;
    fn try_from(value: i64) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(SolverForDiffusionOfTracers::ConjugateGradient),
            2 => Ok(SolverForDiffusionOfTracers::ConjugateResidual),
            3 => Ok(SolverForDiffusionOfTracers::ConjugateGradientOnANormalEquation),
            4 => Ok(SolverForDiffusionOfTracers::MinimumError),
            5 => Ok(SolverForDiffusionOfTracers::SquaredConjugateGradient),
            6 => Ok(SolverForDiffusionOfTracers::Cgstab),
            7 => Ok(SolverForDiffusionOfTracers::GmresSeeSolverOptionForTracersDiffusion),
            8 => Ok(SolverForDiffusionOfTracers::Direct),
            _ => Err(ConfigImportErrors::UnsupportedValue {
                value: ConfigValue::from(value),
            }),
        }
    }
}
impl TryFrom<&ConfigValue> for SolverForDiffusionOfTracers {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => SolverForDiffusionOfTracers::try_from(*value),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "Integer".into(),
            }),
        }
    }
}

impl TryFrom<&ConfigValue> for Vec<SolverForDiffusionOfTracers> {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::IntegerCollection(values) => values
                .iter()
                .map(|value| SolverForDiffusionOfTracers::try_from(*value))
                .collect(),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "IntegerCollection".into(),
            }),
        }
    }
}
