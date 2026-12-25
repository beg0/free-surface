//! # Config entries for section Telemac2d / numerical_parameters / solver_info
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

#[derive(Debug)]
pub struct SolverInfo {
    pub c_u_preconditioning: bool,
    pub continuity_correction: bool,
    pub finite_element_assembly: FiniteElementAssembly,
    pub maximum_number_of_iterations_for_solver: i64,
    pub preconditioning: Preconditioning,
    pub solver: Solver,
    pub solver_accuracy: f64,
    pub solver_option: i64,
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
        let c_u_preconditioning_key = String::from("C-U PRECONDITIONING");
        let c_u_preconditioning =
            if let Some(c_u_preconditioning_config) = config.get(&c_u_preconditioning_key) {
                bool::try_from(c_u_preconditioning_config)?
            } else {
                true
            };
        let continuity_correction_key = String::from("CONTINUITY CORRECTION");
        let continuity_correction =
            if let Some(continuity_correction_config) = config.get(&continuity_correction_key) {
                bool::try_from(continuity_correction_config)?
            } else {
                false
            };
        let finite_element_assembly_key = String::from("FINITE ELEMENT ASSEMBLY");
        let finite_element_assembly = if let Some(finite_element_assembly_config) =
            config.get(&finite_element_assembly_key)
        {
            FiniteElementAssembly::try_from(finite_element_assembly_config)?
        } else {
            FiniteElementAssembly::try_from(1)?
        };
        let maximum_number_of_iterations_for_solver_key =
            String::from("MAXIMUM NUMBER OF ITERATIONS FOR SOLVER");
        let maximum_number_of_iterations_for_solver =
            if let Some(maximum_number_of_iterations_for_solver_config) =
                config.get(&maximum_number_of_iterations_for_solver_key)
            {
                i64::try_from(maximum_number_of_iterations_for_solver_config)?
            } else {
                100_i64
            };
        let preconditioning_key = String::from("PRECONDITIONING");
        let preconditioning = if let Some(preconditioning_config) = config.get(&preconditioning_key)
        {
            Preconditioning::try_from(preconditioning_config)?
        } else {
            Preconditioning::try_from(2)?
        };
        let solver_key = String::from("SOLVER");
        let solver = if let Some(solver_config) = config.get(&solver_key) {
            Solver::try_from(solver_config)?
        } else {
            Solver::try_from(3)?
        };
        let solver_accuracy_key = String::from("SOLVER ACCURACY");
        let solver_accuracy = if let Some(solver_accuracy_config) = config.get(&solver_accuracy_key)
        {
            f64::try_from(solver_accuracy_config)?
        } else {
            0.0001_f64
        };
        let solver_option_key = String::from("SOLVER OPTION");
        let solver_option = if let Some(solver_option_config) = config.get(&solver_option_key) {
            i64::try_from(solver_option_config)?
        } else {
            2_i64
        };

        Ok(Self {
            c_u_preconditioning,
            continuity_correction,
            finite_element_assembly,
            maximum_number_of_iterations_for_solver,
            preconditioning,
            solver,
            solver_accuracy,
            solver_option,
        })
    }
}
#[derive(Debug)]
pub enum FiniteElementAssembly {
    /// "Normal"
    Normal = 1,
    /// "Integer I8"
    IntegerI8 = 2,
    /// "Compensated"
    Compensated = 3,
}

impl TryFrom<i64> for FiniteElementAssembly {
    type Error = ConfigImportErrors;
    fn try_from(value: i64) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(FiniteElementAssembly::Normal),
            2 => Ok(FiniteElementAssembly::IntegerI8),
            3 => Ok(FiniteElementAssembly::Compensated),
            _ => Err(ConfigImportErrors::UnsupportedValue {
                value: ConfigValue::from(value),
            }),
        }
    }
}
impl TryFrom<&ConfigValue> for FiniteElementAssembly {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => FiniteElementAssembly::try_from(*value),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "Integer".into(),
            }),
        }
    }
}

impl TryFrom<&ConfigValue> for Vec<FiniteElementAssembly> {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::IntegerCollection(values) => values
                .iter()
                .map(|value| FiniteElementAssembly::try_from(*value))
                .collect(),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "IntegerCollection".into(),
            }),
        }
    }
}

#[derive(Debug)]
pub enum Preconditioning {
    /// "diagonal"
    Diagonal = 2,
    /// "no preconditioning"
    NoPreconditioning = 0,
    /// "block-diagonal (4-9 matrices)"
    BlockDiagonal49Matrices = 3,
    /// "absolute value of diagonal"
    AbsoluteValueOfDiagonal = 5,
    /// "Crout"
    Crout = 7,
    /// "Gauss-Seidel"
    GaussSeidel = 11,
    /// "Supplied by the user"
    SuppliedByTheUser = 13,
    /// "diagonal and Crout"
    DiagonalAndCrout = 14,
}

impl TryFrom<i64> for Preconditioning {
    type Error = ConfigImportErrors;
    fn try_from(value: i64) -> Result<Self, Self::Error> {
        match value {
            2 => Ok(Preconditioning::Diagonal),
            0 => Ok(Preconditioning::NoPreconditioning),
            3 => Ok(Preconditioning::BlockDiagonal49Matrices),
            5 => Ok(Preconditioning::AbsoluteValueOfDiagonal),
            7 => Ok(Preconditioning::Crout),
            11 => Ok(Preconditioning::GaussSeidel),
            13 => Ok(Preconditioning::SuppliedByTheUser),
            14 => Ok(Preconditioning::DiagonalAndCrout),
            _ => Err(ConfigImportErrors::UnsupportedValue {
                value: ConfigValue::from(value),
            }),
        }
    }
}
impl TryFrom<&ConfigValue> for Preconditioning {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => Preconditioning::try_from(*value),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "Integer".into(),
            }),
        }
    }
}

impl TryFrom<&ConfigValue> for Vec<Preconditioning> {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::IntegerCollection(values) => values
                .iter()
                .map(|value| Preconditioning::try_from(*value))
                .collect(),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "IntegerCollection".into(),
            }),
        }
    }
}

#[derive(Debug)]
pub enum Solver {
    /// "conjugate gradient"
    ConjugateGradient = 1,
    /// "conjugate residual"
    ConjugateResidual = 2,
    /// "conjugate gradient on a normal equation"
    ConjugateGradientOnANormalEquation = 3,
    /// "minimum error"
    MinimumError = 4,
    /// "cgstab"
    Cgstab = 6,
    /// "gmres"
    Gmres = 7,
    /// "direct"
    Direct = 8,
}

impl TryFrom<i64> for Solver {
    type Error = ConfigImportErrors;
    fn try_from(value: i64) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(Solver::ConjugateGradient),
            2 => Ok(Solver::ConjugateResidual),
            3 => Ok(Solver::ConjugateGradientOnANormalEquation),
            4 => Ok(Solver::MinimumError),
            6 => Ok(Solver::Cgstab),
            7 => Ok(Solver::Gmres),
            8 => Ok(Solver::Direct),
            _ => Err(ConfigImportErrors::UnsupportedValue {
                value: ConfigValue::from(value),
            }),
        }
    }
}
impl TryFrom<&ConfigValue> for Solver {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => Solver::try_from(*value),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "Integer".into(),
            }),
        }
    }
}

impl TryFrom<&ConfigValue> for Vec<Solver> {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::IntegerCollection(values) => values
                .iter()
                .map(|value| Solver::try_from(*value))
                .collect(),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "IntegerCollection".into(),
            }),
        }
    }
}
