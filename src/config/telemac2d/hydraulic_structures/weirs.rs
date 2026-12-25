//! # Config entries for section Telemac2d / hydraulic_structures / weirs
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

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
        let number_of_weirs_config =
            config
                .get(&number_of_weirs_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: number_of_weirs_key,
                })?;
        let number_of_weirs = i64::try_from(number_of_weirs_config)?;
        let type_of_weirs_key = String::from("TYPE OF WEIRS");
        let type_of_weirs_config =
            config
                .get(&type_of_weirs_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: type_of_weirs_key,
                })?;
        let type_of_weirs = TypeOfWeirs::try_from(type_of_weirs_config)?;
        let weirs_data_file_key = String::from("WEIRS DATA FILE");
        let weirs_data_file_config =
            config
                .get(&weirs_data_file_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: weirs_data_file_key,
                })?;
        let weirs_data_file = String::try_from(weirs_data_file_config)?;
        let weirs_discharge_output_file_key = String::from("WEIRS DISCHARGE OUTPUT FILE");
        let weirs_discharge_output_file_config = config
            .get(&weirs_discharge_output_file_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: weirs_discharge_output_file_key,
            })?;
        let weirs_discharge_output_file = String::try_from(weirs_discharge_output_file_config)?;

        Ok(Self {
            number_of_weirs,
            type_of_weirs,
            weirs_data_file,
            weirs_discharge_output_file,
        })
    }
}
pub enum TypeOfWeirs {
    /// "HORIZONTAL WITH SAME NUMBER OF NODES UPSTREAM/DOWNSTREAM"
    HorizontalWithSameNumberOfNodesUpstreamDownstream = 1,
    /// "GENERAL"
    General = 2,
}

impl TryFrom<&ConfigValue> for TypeOfWeirs {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => match value {
                1 => Ok(TypeOfWeirs::HorizontalWithSameNumberOfNodesUpstreamDownstream),
                2 => Ok(TypeOfWeirs::General),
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
