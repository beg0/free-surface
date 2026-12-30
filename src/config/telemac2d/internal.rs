//! # Config entries for section Telemac2d / internal
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

#[derive(Debug)]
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
        let concatenate_partel_output = if let Some(concatenate_partel_output_config) =
            config.get(&concatenate_partel_output_key)
        {
            bool::try_from(concatenate_partel_output_config)?
        } else {
            false
        };
        let dictionary_key = String::from("DICTIONARY");
        let dictionary = if let Some(dictionary_config) = config.get(&dictionary_key) {
            String::try_from(dictionary_config)?
        } else {
            String::from("telemac2d.dico")
        };
        let language_key = String::from("LANGUAGE");
        let language = if let Some(language_config) = config.get(&language_key) {
            Language::try_from(language_config)?
        } else {
            Language::try_from(2)?
        };
        let partitioning_tool_key = String::from("PARTITIONING TOOL");
        let partitioning_tool =
            if let Some(partitioning_tool_config) = config.get(&partitioning_tool_key) {
                PartitioningTool::try_from(partitioning_tool_config)?
            } else {
                PartitioningTool::try_from("METIS")?
            };
        let steering_file_key = String::from("STEERING FILE");
        let steering_file = if let Some(steering_file_config) = config.get(&steering_file_key) {
            String::try_from(steering_file_config)?
        } else {
            String::from("")
        };

        Ok(Self {
            concatenate_partel_output,
            dictionary,
            language,
            partitioning_tool,
            steering_file,
        })
    }
}
#[derive(Debug)]
pub enum Language {
    /// "FRANCAIS"
    Francais = 1,
    /// "ANGLAIS"
    Anglais = 2,
}

impl TryFrom<i64> for Language {
    type Error = ConfigImportErrors;
    fn try_from(value: i64) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(Language::Francais),
            2 => Ok(Language::Anglais),
            _ => Err(ConfigImportErrors::UnsupportedValue {
                value: ConfigValue::from(value),
            }),
        }
    }
}
impl TryFrom<&ConfigValue> for Language {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => Language::try_from(*value),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "Integer".into(),
            }),
        }
    }
}

impl TryFrom<&ConfigValue> for Vec<Language> {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::IntegerCollection(values) => values
                .iter()
                .map(|value| Language::try_from(*value))
                .collect(),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "IntegerCollection".into(),
            }),
        }
    }
}

#[derive(Debug)]
pub enum PartitioningTool {
    Metis,
    Scotch,
    Parmetis,
    Ptscotch,
}

impl<'a> TryFrom<&'a str> for PartitioningTool {
    type Error = ConfigImportErrors;
    fn try_from(value: &'a str) -> Result<Self, Self::Error> {
        match value {
            "METIS" => Ok(PartitioningTool::Metis),
            "SCOTCH" => Ok(PartitioningTool::Scotch),
            "PARMETIS" => Ok(PartitioningTool::Parmetis),
            "PTSCOTCH" => Ok(PartitioningTool::Ptscotch),
            _ => Err(ConfigImportErrors::UnsupportedValue {
                value: ConfigValue::from(value.to_string()),
            }),
        }
    }
}
impl TryFrom<String> for PartitioningTool {
    type Error = ConfigImportErrors;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        PartitioningTool::try_from(value.as_str())
    }
}
impl TryFrom<&ConfigValue> for PartitioningTool {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::String(value) => PartitioningTool::try_from(value.as_str()),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "String".into(),
            }),
        }
    }
}

impl TryFrom<&ConfigValue> for Vec<PartitioningTool> {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::StringCollection(values) => values
                .iter()
                .map(|value| PartitioningTool::try_from(value.as_str()))
                .collect(),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "StringCollection".into(),
            }),
        }
    }
}
