//! # Config entries for section Telemac2d / numerical_parameters / discretisations_implicitation
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

#[derive(Debug)]
pub struct DiscretisationsImplicitation {
    pub discretizations_in_space: Vec<DiscretizationsInSpace>,
    pub implicitation_for_depth: f64,
    pub implicitation_for_velocity: f64,
}

impl DiscretisationsImplicitation {
    /// Create a DiscretisationsImplicitation from a [casfile]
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
    /// let cfg = DiscretisationsImplicitation::try_from_config(casfile).unwrap();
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
        let discretizations_in_space_key = String::from("DISCRETIZATIONS IN SPACE");
        let discretizations_in_space = if let Some(discretizations_in_space_config) =
            config.get(&discretizations_in_space_key)
        {
            Vec::<DiscretizationsInSpace>::try_from(discretizations_in_space_config)?
        } else {
            let ret: Vec<DiscretizationsInSpace> = ([11, 11, 11, 11, 11] as [i64; 5])
                .iter()
                .map(|value| DiscretizationsInSpace::try_from(*value))
                .collect::<Result<Vec<DiscretizationsInSpace>, ConfigImportErrors>>()?;
            ret
        };
        let implicitation_for_depth_key = String::from("IMPLICITATION FOR DEPTH");
        let implicitation_for_depth = if let Some(implicitation_for_depth_config) =
            config.get(&implicitation_for_depth_key)
        {
            f64::try_from(implicitation_for_depth_config)?
        } else {
            0.55_f64
        };
        let implicitation_for_velocity_key = String::from("IMPLICITATION FOR VELOCITY");
        let implicitation_for_velocity = if let Some(implicitation_for_velocity_config) =
            config.get(&implicitation_for_velocity_key)
        {
            f64::try_from(implicitation_for_velocity_config)?
        } else {
            0.55_f64
        };

        Ok(Self {
            discretizations_in_space,
            implicitation_for_depth,
            implicitation_for_velocity,
        })
    }
}
#[derive(Debug)]
pub enum DiscretizationsInSpace {
    /// "linear"
    Linear = 11,
    /// "quasi-bubble"
    QuasiBubble = 12,
    /// "quadratic"
    Quadratic = 13,
}

impl TryFrom<i64> for DiscretizationsInSpace {
    type Error = ConfigImportErrors;
    fn try_from(value: i64) -> Result<Self, Self::Error> {
        match value {
            11 => Ok(DiscretizationsInSpace::Linear),
            12 => Ok(DiscretizationsInSpace::QuasiBubble),
            13 => Ok(DiscretizationsInSpace::Quadratic),
            _ => Err(ConfigImportErrors::UnsupportedValue {
                value: ConfigValue::from(value),
            }),
        }
    }
}
impl TryFrom<&ConfigValue> for DiscretizationsInSpace {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => DiscretizationsInSpace::try_from(*value),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "Integer".into(),
            }),
        }
    }
}

impl TryFrom<&ConfigValue> for Vec<DiscretizationsInSpace> {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::IntegerCollection(values) => values
                .iter()
                .map(|value| DiscretizationsInSpace::try_from(*value))
                .collect(),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "IntegerCollection".into(),
            }),
        }
    }
}
