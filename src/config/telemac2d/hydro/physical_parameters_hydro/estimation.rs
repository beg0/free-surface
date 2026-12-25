//! # Config entries for section Telemac2d / hydro / physical_parameters_hydro / estimation
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

pub struct Estimation {
    pub cost_function: CostFunction,
    pub identification_method: IdentificationMethod,
    pub maximum_number_of_iterations_for_identification: i64,
    pub parameter_estimation: ParameterEstimation,
    pub tolerances_for_identification: f64,
}

impl Estimation {
    /// Create a Estimation from a [casfile]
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
    /// let cfg = Estimation::try_from_config(casfile).unwrap();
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
        let cost_function_key = String::from("COST FUNCTION");
        let cost_function_config =
            config
                .get(&cost_function_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: cost_function_key,
                })?;
        let cost_function = CostFunction::try_from(cost_function_config)?;
        let identification_method_key = String::from("IDENTIFICATION METHOD");
        let identification_method_config =
            config
                .get(&identification_method_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: identification_method_key,
                })?;
        let identification_method = IdentificationMethod::try_from(identification_method_config)?;
        let maximum_number_of_iterations_for_identification_key =
            String::from("MAXIMUM NUMBER OF ITERATIONS FOR IDENTIFICATION");
        let maximum_number_of_iterations_for_identification_config = config
            .get(&maximum_number_of_iterations_for_identification_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: maximum_number_of_iterations_for_identification_key,
            })?;
        let maximum_number_of_iterations_for_identification =
            i64::try_from(maximum_number_of_iterations_for_identification_config)?;
        let parameter_estimation_key = String::from("PARAMETER ESTIMATION");
        let parameter_estimation_config =
            config
                .get(&parameter_estimation_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: parameter_estimation_key,
                })?;
        let parameter_estimation = ParameterEstimation::try_from(parameter_estimation_config)?;
        let tolerances_for_identification_key = String::from("TOLERANCES FOR IDENTIFICATION");
        let tolerances_for_identification_config = config
            .get(&tolerances_for_identification_key)
            .ok_or(ConfigImportErrors::MissingValue {
            key: tolerances_for_identification_key,
        })?;
        let tolerances_for_identification = f64::try_from(tolerances_for_identification_config)?;

        Ok(Self {
            cost_function,
            identification_method,
            maximum_number_of_iterations_for_identification,
            parameter_estimation,
            tolerances_for_identification,
        })
    }
}
pub enum CostFunction {
    /// "Computed with h,u,v"
    ComputedWithHUV = 1,
    /// "Computed with c,u,v"
    ComputedWithCUV = 2,
}

impl TryFrom<&ConfigValue> for CostFunction {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => match value {
                1 => Ok(CostFunction::ComputedWithHUV),
                2 => Ok(CostFunction::ComputedWithCUV),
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

pub enum IdentificationMethod {
    /// "list of tests"
    ListOfTests = 0,
    /// "gradient simple"
    GradientSimple = 1,
    /// "conjugate gradient"
    ConjugateGradient = 2,
    /// "Lagrange interpolation"
    LagrangeInterpolation = 3,
}

impl TryFrom<&ConfigValue> for IdentificationMethod {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => match value {
                0 => Ok(IdentificationMethod::ListOfTests),
                1 => Ok(IdentificationMethod::GradientSimple),
                2 => Ok(IdentificationMethod::ConjugateGradient),
                3 => Ok(IdentificationMethod::LagrangeInterpolation),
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

pub enum ParameterEstimation {
    None,
    Friction,
    FrictionSteady,
}

impl TryFrom<&ConfigValue> for ParameterEstimation {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::String(value) => match value.as_str() {
                "" => Ok(ParameterEstimation::None),
                "FRICTION" => Ok(ParameterEstimation::Friction),
                "FRICTION, STEADY" => Ok(ParameterEstimation::FrictionSteady),
                _ => Err(ConfigImportErrors::UnsupportedValue {
                    value: config.clone(),
                }),
            },
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "String".into(),
            }),
        }
    }
}
