//! # Config entries for section Telemac2d / particle_transport / brownian_motion
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

#[derive(Debug)]
pub struct BrownianMotion {
    pub stochastic_diffusion_model: StochasticDiffusionModel,
}

impl BrownianMotion {
    /// Create a BrownianMotion from a [casfile]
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
    /// let cfg = BrownianMotion::try_from_config(casfile).unwrap();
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
        let stochastic_diffusion_model_key = String::from("STOCHASTIC DIFFUSION MODEL");
        let stochastic_diffusion_model = if let Some(stochastic_diffusion_model_config) =
            config.get(&stochastic_diffusion_model_key)
        {
            StochasticDiffusionModel::try_from(stochastic_diffusion_model_config)?
        } else {
            StochasticDiffusionModel::try_from(0)?
        };

        Ok(Self {
            stochastic_diffusion_model,
        })
    }
}
#[derive(Debug)]
pub enum StochasticDiffusionModel {
    /// "No model"
    NoModel = 0,
    /// "brownian movement"
    BrownianMovement = 1,
}

impl TryFrom<i64> for StochasticDiffusionModel {
    type Error = ConfigImportErrors;
    fn try_from(value: i64) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(StochasticDiffusionModel::NoModel),
            1 => Ok(StochasticDiffusionModel::BrownianMovement),
            _ => Err(ConfigImportErrors::UnsupportedValue {
                value: ConfigValue::from(value),
            }),
        }
    }
}
impl TryFrom<&ConfigValue> for StochasticDiffusionModel {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => StochasticDiffusionModel::try_from(*value),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "Integer".into(),
            }),
        }
    }
}

impl TryFrom<&ConfigValue> for Vec<StochasticDiffusionModel> {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::IntegerCollection(values) => values
                .iter()
                .map(|value| StochasticDiffusionModel::try_from(*value))
                .collect(),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "IntegerCollection".into(),
            }),
        }
    }
}
