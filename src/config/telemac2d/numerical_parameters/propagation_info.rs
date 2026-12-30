//! # Config entries for section Telemac2d / numerical_parameters / propagation_info
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

#[derive(Debug)]
pub struct PropagationInfo {
    pub initial_guess_for_h: InitialGuessForH,
    pub initial_guess_for_u: InitialGuessForU,
    pub linearized_propagation: bool,
    pub mean_depth_for_linearization: f64,
    pub propagation: bool,
}

impl PropagationInfo {
    /// Create a PropagationInfo from a [casfile]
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
    /// let cfg = PropagationInfo::try_from_config(casfile).unwrap();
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
        let initial_guess_for_h_key = String::from("INITIAL GUESS FOR H");
        let initial_guess_for_h =
            if let Some(initial_guess_for_h_config) = config.get(&initial_guess_for_h_key) {
                InitialGuessForH::try_from(initial_guess_for_h_config)?
            } else {
                InitialGuessForH::try_from(1)?
            };
        let initial_guess_for_u_key = String::from("INITIAL GUESS FOR U");
        let initial_guess_for_u =
            if let Some(initial_guess_for_u_config) = config.get(&initial_guess_for_u_key) {
                InitialGuessForU::try_from(initial_guess_for_u_config)?
            } else {
                InitialGuessForU::try_from(1)?
            };
        let linearized_propagation_key = String::from("LINEARIZED PROPAGATION");
        let linearized_propagation =
            if let Some(linearized_propagation_config) = config.get(&linearized_propagation_key) {
                bool::try_from(linearized_propagation_config)?
            } else {
                false
            };
        let mean_depth_for_linearization_key = String::from("MEAN DEPTH FOR LINEARIZATION");
        let mean_depth_for_linearization = if let Some(mean_depth_for_linearization_config) =
            config.get(&mean_depth_for_linearization_key)
        {
            f64::try_from(mean_depth_for_linearization_config)?
        } else {
            0_f64
        };
        let propagation_key = String::from("PROPAGATION");
        let propagation = if let Some(propagation_config) = config.get(&propagation_key) {
            bool::try_from(propagation_config)?
        } else {
            true
        };

        Ok(Self {
            initial_guess_for_h,
            initial_guess_for_u,
            linearized_propagation,
            mean_depth_for_linearization,
            propagation,
        })
    }
}
#[derive(Debug)]
pub enum InitialGuessForH {
    /// "zero"
    Zero = 0,
    /// "previous"
    Previous = 1,
    /// "extrapolation"
    Extrapolation = 2,
}

impl TryFrom<i64> for InitialGuessForH {
    type Error = ConfigImportErrors;
    fn try_from(value: i64) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(InitialGuessForH::Zero),
            1 => Ok(InitialGuessForH::Previous),
            2 => Ok(InitialGuessForH::Extrapolation),
            _ => Err(ConfigImportErrors::UnsupportedValue {
                value: ConfigValue::from(value),
            }),
        }
    }
}
impl TryFrom<&ConfigValue> for InitialGuessForH {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => InitialGuessForH::try_from(*value),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "Integer".into(),
            }),
        }
    }
}

impl TryFrom<&ConfigValue> for Vec<InitialGuessForH> {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::IntegerCollection(values) => values
                .iter()
                .map(|value| InitialGuessForH::try_from(*value))
                .collect(),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "IntegerCollection".into(),
            }),
        }
    }
}

#[derive(Debug)]
pub enum InitialGuessForU {
    /// "zero"
    Zero = 0,
    /// "previous"
    Previous = 1,
    /// "extrapolation"
    Extrapolation = 2,
}

impl TryFrom<i64> for InitialGuessForU {
    type Error = ConfigImportErrors;
    fn try_from(value: i64) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(InitialGuessForU::Zero),
            1 => Ok(InitialGuessForU::Previous),
            2 => Ok(InitialGuessForU::Extrapolation),
            _ => Err(ConfigImportErrors::UnsupportedValue {
                value: ConfigValue::from(value),
            }),
        }
    }
}
impl TryFrom<&ConfigValue> for InitialGuessForU {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => InitialGuessForU::try_from(*value),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "Integer".into(),
            }),
        }
    }
}

impl TryFrom<&ConfigValue> for Vec<InitialGuessForU> {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::IntegerCollection(values) => values
                .iter()
                .map(|value| InitialGuessForU::try_from(*value))
                .collect(),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "IntegerCollection".into(),
            }),
        }
    }
}
