//! # Config entries for section Telemac2d / hydro / physical_parameters_hydro / estimation
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

#[derive(Debug)]
pub struct Estimation {
    pub cost_function: CostFunction,
    pub identification_method: IdentificationMethod,
    pub maximum_number_of_iterations_for_identification: i64,
    pub parameter_estimation: ParameterEstimation,
    pub tolerances_for_identification: Vec<f64>,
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
        let cost_function = if let Some(cost_function_config) = config.get(&cost_function_key) {
            CostFunction::try_from(cost_function_config)?
        } else {
            CostFunction::try_from(1)?
        };
        let identification_method_key = String::from("IDENTIFICATION METHOD");
        let identification_method =
            if let Some(identification_method_config) = config.get(&identification_method_key) {
                IdentificationMethod::try_from(identification_method_config)?
            } else {
                IdentificationMethod::try_from(1)?
            };
        let maximum_number_of_iterations_for_identification_key =
            String::from("MAXIMUM NUMBER OF ITERATIONS FOR IDENTIFICATION");
        let maximum_number_of_iterations_for_identification =
            if let Some(maximum_number_of_iterations_for_identification_config) =
                config.get(&maximum_number_of_iterations_for_identification_key)
            {
                i64::try_from(maximum_number_of_iterations_for_identification_config)?
            } else {
                20_i64
            };
        let parameter_estimation_key = String::from("PARAMETER ESTIMATION");
        let parameter_estimation =
            if let Some(parameter_estimation_config) = config.get(&parameter_estimation_key) {
                ParameterEstimation::try_from(parameter_estimation_config)?
            } else {
                ParameterEstimation::try_from("")?
            };
        let tolerances_for_identification_key = String::from("TOLERANCES FOR IDENTIFICATION");
        let tolerances_for_identification = if let Some(tolerances_for_identification_config) =
            config.get(&tolerances_for_identification_key)
        {
            Vec::<f64>::try_from(tolerances_for_identification_config)?
        } else {
            vec![0.001, 0.001, 0.001, 0.0001]
        };

        Ok(Self {
            cost_function,
            identification_method,
            maximum_number_of_iterations_for_identification,
            parameter_estimation,
            tolerances_for_identification,
        })
    }
}
#[derive(Debug)]
pub enum CostFunction {
    /// "Computed with h,u,v"
    ComputedWithHUV = 1,
    /// "Computed with c,u,v"
    ComputedWithCUV = 2,
}

impl TryFrom<i64> for CostFunction {
    type Error = ConfigImportErrors;
    fn try_from(value: i64) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(CostFunction::ComputedWithHUV),
            2 => Ok(CostFunction::ComputedWithCUV),
            _ => Err(ConfigImportErrors::UnsupportedValue {
                value: ConfigValue::from(value),
            }),
        }
    }
}
impl TryFrom<&ConfigValue> for CostFunction {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => CostFunction::try_from(*value),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "Integer".into(),
            }),
        }
    }
}

impl TryFrom<&ConfigValue> for Vec<CostFunction> {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::IntegerCollection(values) => values
                .iter()
                .map(|value| CostFunction::try_from(*value))
                .collect(),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "IntegerCollection".into(),
            }),
        }
    }
}

#[derive(Debug)]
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

impl TryFrom<i64> for IdentificationMethod {
    type Error = ConfigImportErrors;
    fn try_from(value: i64) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(IdentificationMethod::ListOfTests),
            1 => Ok(IdentificationMethod::GradientSimple),
            2 => Ok(IdentificationMethod::ConjugateGradient),
            3 => Ok(IdentificationMethod::LagrangeInterpolation),
            _ => Err(ConfigImportErrors::UnsupportedValue {
                value: ConfigValue::from(value),
            }),
        }
    }
}
impl TryFrom<&ConfigValue> for IdentificationMethod {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => IdentificationMethod::try_from(*value),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "Integer".into(),
            }),
        }
    }
}

impl TryFrom<&ConfigValue> for Vec<IdentificationMethod> {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::IntegerCollection(values) => values
                .iter()
                .map(|value| IdentificationMethod::try_from(*value))
                .collect(),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "IntegerCollection".into(),
            }),
        }
    }
}

#[derive(Debug)]
pub enum ParameterEstimation {
    None,
    Friction,
    FrictionSteady,
}

impl<'a> TryFrom<&'a str> for ParameterEstimation {
    type Error = ConfigImportErrors;
    fn try_from(value: &'a str) -> Result<Self, Self::Error> {
        match value {
            "" => Ok(ParameterEstimation::None),
            "FRICTION" => Ok(ParameterEstimation::Friction),
            "FRICTION, STEADY" => Ok(ParameterEstimation::FrictionSteady),
            _ => Err(ConfigImportErrors::UnsupportedValue {
                value: ConfigValue::from(value.to_string()),
            }),
        }
    }
}
impl TryFrom<String> for ParameterEstimation {
    type Error = ConfigImportErrors;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        ParameterEstimation::try_from(value.as_str())
    }
}
impl TryFrom<&ConfigValue> for ParameterEstimation {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::String(value) => ParameterEstimation::try_from(value.as_str()),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "String".into(),
            }),
        }
    }
}

impl TryFrom<&ConfigValue> for Vec<ParameterEstimation> {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::StringCollection(values) => values
                .iter()
                .map(|value| ParameterEstimation::try_from(value.as_str()))
                .collect(),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "StringCollection".into(),
            }),
        }
    }
}
