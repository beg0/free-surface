//! # Config entries for section Telemac2d / internal
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

pub struct Internal {
    pub concatenate_partel_output: bool,
    pub dictionary: String,
    pub language: Language,
    pub partitioning_tool: PartitioningTool,
    pub steering_file: String,
}

impl Internal {
    /// Create a Internal from a [casfile]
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
    /// let cfg = Internal::try_from_config(casfile).unwrap();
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
        let concatenate_partel_output_key = String::from("CONCATENATE PARTEL OUTPUT");
        let concatenate_partel_output_config =
            config
                .get(&concatenate_partel_output_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: concatenate_partel_output_key,
                })?;
        let concatenate_partel_output = bool::try_from(concatenate_partel_output_config)?;
        let dictionary_key = String::from("DICTIONARY");
        let dictionary_config =
            config
                .get(&dictionary_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: dictionary_key,
                })?;
        let dictionary = String::try_from(dictionary_config)?;
        let language_key = String::from("LANGUAGE");
        let language_config = config
            .get(&language_key)
            .ok_or(ConfigImportErrors::MissingValue { key: language_key })?;
        let language = Language::try_from(language_config)?;
        let partitioning_tool_key = String::from("PARTITIONING TOOL");
        let partitioning_tool_config =
            config
                .get(&partitioning_tool_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: partitioning_tool_key,
                })?;
        let partitioning_tool = PartitioningTool::try_from(partitioning_tool_config)?;
        let steering_file_key = String::from("STEERING FILE");
        let steering_file_config =
            config
                .get(&steering_file_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: steering_file_key,
                })?;
        let steering_file = String::try_from(steering_file_config)?;

        Ok(Self {
            concatenate_partel_output,
            dictionary,
            language,
            partitioning_tool,
            steering_file,
        })
    }
}
pub enum Language {
    /// "FRANCAIS"
    Francais = 1,
    /// "ANGLAIS"
    Anglais = 2,
}

impl TryFrom<&ConfigValue> for Language {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => match value {
                1 => Ok(Language::Francais),
                2 => Ok(Language::Anglais),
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

pub enum PartitioningTool {
    Metis,
    Scotch,
    Parmetis,
    Ptscotch,
}

impl TryFrom<&ConfigValue> for PartitioningTool {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::String(value) => match value.as_str() {
                "METIS" => Ok(PartitioningTool::Metis),
                "SCOTCH" => Ok(PartitioningTool::Scotch),
                "PARMETIS" => Ok(PartitioningTool::Parmetis),
                "PTSCOTCH" => Ok(PartitioningTool::Ptscotch),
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
