//! # Config entries for section Telemac2d / turbulence / solver_info
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

#[derive(Debug)]
pub struct SolverInfo {
    pub option_for_the_solver_for_k_epsilon_model: i64,
    pub preconditioning_for_k_epsilon_model: PreconditioningForKEpsilonModel,
    pub solver_for_k_epsilon_model: SolverForKEpsilonModel,
}

impl SolverInfo {
    /// Create a SolverInfo from a [casfile]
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
    /// let cfg = SolverInfo::try_from_config(casfile).unwrap();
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
        let option_for_the_solver_for_k_epsilon_model_key =
            String::from("OPTION FOR THE SOLVER FOR K-EPSILON MODEL");
        let option_for_the_solver_for_k_epsilon_model =
            if let Some(option_for_the_solver_for_k_epsilon_model_config) =
                config.get(&option_for_the_solver_for_k_epsilon_model_key)
            {
                i64::try_from(option_for_the_solver_for_k_epsilon_model_config)?
            } else {
                2_i64
            };
        let preconditioning_for_k_epsilon_model_key =
            String::from("PRECONDITIONING FOR K-EPSILON MODEL");
        let preconditioning_for_k_epsilon_model =
            if let Some(preconditioning_for_k_epsilon_model_config) =
                config.get(&preconditioning_for_k_epsilon_model_key)
            {
                PreconditioningForKEpsilonModel::try_from(
                    preconditioning_for_k_epsilon_model_config,
                )?
            } else {
                PreconditioningForKEpsilonModel::try_from(2)?
            };
        let solver_for_k_epsilon_model_key = String::from("SOLVER FOR K-EPSILON MODEL");
        let solver_for_k_epsilon_model = if let Some(solver_for_k_epsilon_model_config) =
            config.get(&solver_for_k_epsilon_model_key)
        {
            SolverForKEpsilonModel::try_from(solver_for_k_epsilon_model_config)?
        } else {
            SolverForKEpsilonModel::try_from(1)?
        };

        Ok(Self {
            option_for_the_solver_for_k_epsilon_model,
            preconditioning_for_k_epsilon_model,
            solver_for_k_epsilon_model,
        })
    }
}
#[derive(Debug)]
pub enum PreconditioningForKEpsilonModel {
    /// "diagonal"
    Diagonal = 2,
    /// "no preconditioning"
    NoPreconditioning = 0,
    /// "Crout"
    Crout = 7,
    /// "diagonal and Crout"
    DiagonalAndCrout = 14,
}

impl TryFrom<i64> for PreconditioningForKEpsilonModel {
    type Error = ConfigImportErrors;
    fn try_from(value: i64) -> Result<Self, Self::Error> {
        match value {
            2 => Ok(PreconditioningForKEpsilonModel::Diagonal),
            0 => Ok(PreconditioningForKEpsilonModel::NoPreconditioning),
            7 => Ok(PreconditioningForKEpsilonModel::Crout),
            14 => Ok(PreconditioningForKEpsilonModel::DiagonalAndCrout),
            _ => Err(ConfigImportErrors::UnsupportedValue {
                value: ConfigValue::from(value),
            }),
        }
    }
}
impl TryFrom<&ConfigValue> for PreconditioningForKEpsilonModel {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => PreconditioningForKEpsilonModel::try_from(*value),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "Integer".into(),
            }),
        }
    }
}

impl TryFrom<&ConfigValue> for Vec<PreconditioningForKEpsilonModel> {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::IntegerCollection(values) => values
                .iter()
                .map(|value| PreconditioningForKEpsilonModel::try_from(*value))
                .collect(),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "IntegerCollection".into(),
            }),
        }
    }
}

#[derive(Debug)]
pub enum SolverForKEpsilonModel {
    /// "conjugate gradient"
    ConjugateGradient = 1,
    /// "conjugate residual"
    ConjugateResidual = 2,
    /// "conjugate gradient on normal equation"
    ConjugateGradientOnNormalEquation = 3,
    /// "minimum error"
    MinimumError = 4,
    /// "squared conjugate gradient"
    SquaredConjugateGradient = 5,
    /// "conjugate gradient squared stabilised (cgstab)"
    ConjugateGradientSquaredStabilisedCgstab = 6,
    /// "gmres (see option for the solver for k-epsilon model)"
    GmresSeeOptionForTheSolverForKEpsilonModel = 7,
    /// "direct"
    Direct = 8,
}

impl TryFrom<i64> for SolverForKEpsilonModel {
    type Error = ConfigImportErrors;
    fn try_from(value: i64) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(SolverForKEpsilonModel::ConjugateGradient),
            2 => Ok(SolverForKEpsilonModel::ConjugateResidual),
            3 => Ok(SolverForKEpsilonModel::ConjugateGradientOnNormalEquation),
            4 => Ok(SolverForKEpsilonModel::MinimumError),
            5 => Ok(SolverForKEpsilonModel::SquaredConjugateGradient),
            6 => Ok(SolverForKEpsilonModel::ConjugateGradientSquaredStabilisedCgstab),
            7 => Ok(SolverForKEpsilonModel::GmresSeeOptionForTheSolverForKEpsilonModel),
            8 => Ok(SolverForKEpsilonModel::Direct),
            _ => Err(ConfigImportErrors::UnsupportedValue {
                value: ConfigValue::from(value),
            }),
        }
    }
}
impl TryFrom<&ConfigValue> for SolverForKEpsilonModel {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => SolverForKEpsilonModel::try_from(*value),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "Integer".into(),
            }),
        }
    }
}

impl TryFrom<&ConfigValue> for Vec<SolverForKEpsilonModel> {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::IntegerCollection(values) => values
                .iter()
                .map(|value| SolverForKEpsilonModel::try_from(*value))
                .collect(),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "IntegerCollection".into(),
            }),
        }
    }
}
