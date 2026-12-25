//! # Config entries for section Telemac2d / hydraulic_structures / weirs
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

#[derive(Debug)]
pub struct Weirs {
    pub number_of_weirs: i64,
    pub type_of_weirs: TypeOfWeirs,
    pub weirs_data_file: String,
    pub weirs_discharge_output_file: String,
}

impl Weirs {
    /// Create a Weirs from a [casfile]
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
    /// let cfg = Weirs::try_from_config(casfile).unwrap();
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
        let number_of_weirs_key = String::from("NUMBER OF WEIRS");
        let number_of_weirs = if let Some(number_of_weirs_config) = config.get(&number_of_weirs_key)
        {
            i64::try_from(number_of_weirs_config)?
        } else {
            0_i64
        };
        let type_of_weirs_key = String::from("TYPE OF WEIRS");
        let type_of_weirs = if let Some(type_of_weirs_config) = config.get(&type_of_weirs_key) {
            TypeOfWeirs::try_from(type_of_weirs_config)?
        } else {
            TypeOfWeirs::try_from(1)?
        };
        let weirs_data_file_key = String::from("WEIRS DATA FILE");
        let weirs_data_file = if let Some(weirs_data_file_config) = config.get(&weirs_data_file_key)
        {
            String::try_from(weirs_data_file_config)?
        } else {
            String::from("")
        };
        let weirs_discharge_output_file_key = String::from("WEIRS DISCHARGE OUTPUT FILE");
        let weirs_discharge_output_file = if let Some(weirs_discharge_output_file_config) =
            config.get(&weirs_discharge_output_file_key)
        {
            String::try_from(weirs_discharge_output_file_config)?
        } else {
            String::from("")
        };

        Ok(Self {
            number_of_weirs,
            type_of_weirs,
            weirs_data_file,
            weirs_discharge_output_file,
        })
    }
}
#[derive(Debug)]
pub enum TypeOfWeirs {
    /// "HORIZONTAL WITH SAME NUMBER OF NODES UPSTREAM/DOWNSTREAM"
    HorizontalWithSameNumberOfNodesUpstreamDownstream = 1,
    /// "GENERAL"
    General = 2,
}

impl TryFrom<i64> for TypeOfWeirs {
    type Error = ConfigImportErrors;
    fn try_from(value: i64) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(TypeOfWeirs::HorizontalWithSameNumberOfNodesUpstreamDownstream),
            2 => Ok(TypeOfWeirs::General),
            _ => Err(ConfigImportErrors::UnsupportedValue {
                value: ConfigValue::from(value),
            }),
        }
    }
}
impl TryFrom<&ConfigValue> for TypeOfWeirs {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => TypeOfWeirs::try_from(*value),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "Integer".into(),
            }),
        }
    }
}

impl TryFrom<&ConfigValue> for Vec<TypeOfWeirs> {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::IntegerCollection(values) => values
                .iter()
                .map(|value| TypeOfWeirs::try_from(*value))
                .collect(),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "IntegerCollection".into(),
            }),
        }
    }
}
