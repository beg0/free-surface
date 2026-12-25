//! # Config entries for section Telemac2d / tracers / solver_tra
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

pub struct SolverTra {
    pub preconditioning_for_diffusion_of_tracers: PreconditioningForDiffusionOfTracers,
    pub solver_for_diffusion_of_tracers: SolverForDiffusionOfTracers,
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
        let preconditioning_for_diffusion_of_tracers_config = config
            .get(&preconditioning_for_diffusion_of_tracers_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: preconditioning_for_diffusion_of_tracers_key,
            })?;
        let preconditioning_for_diffusion_of_tracers =
            PreconditioningForDiffusionOfTracers::try_from(
                preconditioning_for_diffusion_of_tracers_config,
            )?;
        let solver_for_diffusion_of_tracers_key = String::from("SOLVER FOR DIFFUSION OF TRACERS");
        let solver_for_diffusion_of_tracers_config = config
            .get(&solver_for_diffusion_of_tracers_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: solver_for_diffusion_of_tracers_key,
            })?;
        let solver_for_diffusion_of_tracers =
            SolverForDiffusionOfTracers::try_from(solver_for_diffusion_of_tracers_config)?;
        let solver_option_for_tracers_diffusion_key =
            String::from("SOLVER OPTION FOR TRACERS DIFFUSION");
        let solver_option_for_tracers_diffusion_config = config
            .get(&solver_option_for_tracers_diffusion_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: solver_option_for_tracers_diffusion_key,
            })?;
        let solver_option_for_tracers_diffusion =
            i64::try_from(solver_option_for_tracers_diffusion_config)?;

        Ok(Self {
            preconditioning_for_diffusion_of_tracers,
            solver_for_diffusion_of_tracers,
            solver_option_for_tracers_diffusion,
        })
    }
}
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

impl TryFrom<&ConfigValue> for PreconditioningForDiffusionOfTracers {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => match value {
                0 => Ok(PreconditioningForDiffusionOfTracers::NoPreconditioning),
                2 => Ok(PreconditioningForDiffusionOfTracers::Diagonal),
                7 => Ok(PreconditioningForDiffusionOfTracers::Crout),
                14 => Ok(PreconditioningForDiffusionOfTracers::DiagonalAndCrout),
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

impl TryFrom<&ConfigValue> for SolverForDiffusionOfTracers {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => match value {
                1 => Ok(SolverForDiffusionOfTracers::ConjugateGradient),
                2 => Ok(SolverForDiffusionOfTracers::ConjugateResidual),
                3 => Ok(SolverForDiffusionOfTracers::ConjugateGradientOnANormalEquation),
                4 => Ok(SolverForDiffusionOfTracers::MinimumError),
                5 => Ok(SolverForDiffusionOfTracers::SquaredConjugateGradient),
                6 => Ok(SolverForDiffusionOfTracers::Cgstab),
                7 => Ok(SolverForDiffusionOfTracers::GmresSeeSolverOptionForTracersDiffusion),
                8 => Ok(SolverForDiffusionOfTracers::Direct),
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
