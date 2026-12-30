//! # Config entries for section Telemac2d / turbulence
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

pub mod accuracy;
pub mod advanced;
pub mod solver_info;
use accuracy::Accuracy;
use advanced::Advanced;
use solver_info::SolverInfo;

#[derive(Debug)]
pub struct Turbulence {
    pub accuracy: Accuracy,
    pub accuracy_of_spalart_allmaras: f64,
    pub advanced: Advanced,
    pub information_about_spalart_allmaras_model: bool,
    pub solver_info: SolverInfo,
    pub turbulence_model: TurbulenceModel,
    pub velocity_diffusivity: f64,
}

impl Turbulence {
    /// Create a Turbulence from a [casfile]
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
    /// let cfg = Turbulence::try_from_config(casfile).unwrap();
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
        let accuracy = Accuracy::try_from_config(config)?;
        let accuracy_of_spalart_allmaras_key = String::from("ACCURACY OF SPALART-ALLMARAS");
        let accuracy_of_spalart_allmaras = if let Some(accuracy_of_spalart_allmaras_config) =
            config.get(&accuracy_of_spalart_allmaras_key)
        {
            f64::try_from(accuracy_of_spalart_allmaras_config)?
        } else {
            0.000000001_f64
        };
        let advanced = Advanced::try_from_config(config)?;
        let information_about_spalart_allmaras_model_key =
            String::from("INFORMATION ABOUT SPALART-ALLMARAS MODEL");
        let information_about_spalart_allmaras_model =
            if let Some(information_about_spalart_allmaras_model_config) =
                config.get(&information_about_spalart_allmaras_model_key)
            {
                bool::try_from(information_about_spalart_allmaras_model_config)?
            } else {
                true
            };
        let solver_info = SolverInfo::try_from_config(config)?;
        let turbulence_model_key = String::from("TURBULENCE MODEL");
        let turbulence_model =
            if let Some(turbulence_model_config) = config.get(&turbulence_model_key) {
                TurbulenceModel::try_from(turbulence_model_config)?
            } else {
                TurbulenceModel::try_from(1)?
            };
        let velocity_diffusivity_key = String::from("VELOCITY DIFFUSIVITY");
        let velocity_diffusivity =
            if let Some(velocity_diffusivity_config) = config.get(&velocity_diffusivity_key) {
                f64::try_from(velocity_diffusivity_config)?
            } else {
                0.000001_f64
            };

        Ok(Self {
            accuracy,
            accuracy_of_spalart_allmaras,
            advanced,
            information_about_spalart_allmaras_model,
            solver_info,
            turbulence_model,
            velocity_diffusivity,
        })
    }
}
#[derive(Debug)]
pub enum TurbulenceModel {
    /// "CONSTANT VISCOSITY"
    ConstantViscosity = 1,
    /// "ELDER"
    Elder = 2,
    /// "K-EPSILON MODEL"
    KEpsilonModel = 3,
    /// "SMAGORINSKI"
    Smagorinski = 4,
    /// "MIXING LENGTH"
    MixingLength = 5,
    /// "SPALART-ALLMARAS"
    SpalartAllmaras = 6,
}

impl TryFrom<i64> for TurbulenceModel {
    type Error = ConfigImportErrors;
    fn try_from(value: i64) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(TurbulenceModel::ConstantViscosity),
            2 => Ok(TurbulenceModel::Elder),
            3 => Ok(TurbulenceModel::KEpsilonModel),
            4 => Ok(TurbulenceModel::Smagorinski),
            5 => Ok(TurbulenceModel::MixingLength),
            6 => Ok(TurbulenceModel::SpalartAllmaras),
            _ => Err(ConfigImportErrors::UnsupportedValue {
                value: ConfigValue::from(value),
            }),
        }
    }
}
impl TryFrom<&ConfigValue> for TurbulenceModel {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => TurbulenceModel::try_from(*value),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "Integer".into(),
            }),
        }
    }
}

impl TryFrom<&ConfigValue> for Vec<TurbulenceModel> {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::IntegerCollection(values) => values
                .iter()
                .map(|value| TurbulenceModel::try_from(*value))
                .collect(),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "IntegerCollection".into(),
            }),
        }
    }
}
