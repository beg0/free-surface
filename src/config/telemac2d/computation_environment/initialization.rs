//! # Config entries for section Telemac2d / computation_environment / initialization
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

pub mod global;
pub mod input_files;
use global::Global;
use input_files::InputFiles;

#[derive(Debug)]
pub struct Initialization {
    pub binary_data_file_1: String,
    pub binary_data_file_1_format: BinaryDataFile1Format,
    pub binary_data_file_2: String,
    pub binary_data_file_2_format: BinaryDataFile2Format,
    pub formatted_data_file_1: String,
    pub formatted_data_file_2: String,
    pub global: Global,
    pub initial_conditions: InitialConditions,
    pub initial_depth: f64,
    pub initial_elevation: f64,
    pub input_files: InputFiles,
    pub title: String,
}

impl Initialization {
    /// Create a Initialization from a [casfile]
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
    /// let cfg = Initialization::try_from_config(casfile).unwrap();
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
        let binary_data_file_1_key = String::from("BINARY DATA FILE 1");
        let binary_data_file_1 =
            if let Some(binary_data_file_1_config) = config.get(&binary_data_file_1_key) {
                String::try_from(binary_data_file_1_config)?
            } else {
                String::from("")
            };
        let binary_data_file_1_format_key = String::from("BINARY DATA FILE 1 FORMAT");
        let binary_data_file_1_format = if let Some(binary_data_file_1_format_config) =
            config.get(&binary_data_file_1_format_key)
        {
            BinaryDataFile1Format::try_from(binary_data_file_1_format_config)?
        } else {
            BinaryDataFile1Format::try_from("BIN")?
        };
        let binary_data_file_2_key = String::from("BINARY DATA FILE 2");
        let binary_data_file_2 =
            if let Some(binary_data_file_2_config) = config.get(&binary_data_file_2_key) {
                String::try_from(binary_data_file_2_config)?
            } else {
                String::from("")
            };
        let binary_data_file_2_format_key = String::from("BINARY DATA FILE 2 FORMAT");
        let binary_data_file_2_format = if let Some(binary_data_file_2_format_config) =
            config.get(&binary_data_file_2_format_key)
        {
            BinaryDataFile2Format::try_from(binary_data_file_2_format_config)?
        } else {
            BinaryDataFile2Format::try_from("BIN")?
        };
        let formatted_data_file_1_key = String::from("FORMATTED DATA FILE 1");
        let formatted_data_file_1 =
            if let Some(formatted_data_file_1_config) = config.get(&formatted_data_file_1_key) {
                String::try_from(formatted_data_file_1_config)?
            } else {
                String::from("")
            };
        let formatted_data_file_2_key = String::from("FORMATTED DATA FILE 2");
        let formatted_data_file_2 =
            if let Some(formatted_data_file_2_config) = config.get(&formatted_data_file_2_key) {
                String::try_from(formatted_data_file_2_config)?
            } else {
                String::from("")
            };
        let global = Global::try_from_config(config)?;
        let initial_conditions_key = String::from("INITIAL CONDITIONS");
        let initial_conditions =
            if let Some(initial_conditions_config) = config.get(&initial_conditions_key) {
                InitialConditions::try_from(initial_conditions_config)?
            } else {
                InitialConditions::try_from("ZERO ELEVATION")?
            };
        let initial_depth_key = String::from("INITIAL DEPTH");
        let initial_depth = if let Some(initial_depth_config) = config.get(&initial_depth_key) {
            f64::try_from(initial_depth_config)?
        } else {
            0_f64
        };
        let initial_elevation_key = String::from("INITIAL ELEVATION");
        let initial_elevation =
            if let Some(initial_elevation_config) = config.get(&initial_elevation_key) {
                f64::try_from(initial_elevation_config)?
            } else {
                0_f64
            };
        let input_files = InputFiles::try_from_config(config)?;
        let title_key = String::from("TITLE");
        let title = if let Some(title_config) = config.get(&title_key) {
            String::try_from(title_config)?
        } else {
            String::from("")
        };

        Ok(Self {
            binary_data_file_1,
            binary_data_file_1_format,
            binary_data_file_2,
            binary_data_file_2_format,
            formatted_data_file_1,
            formatted_data_file_2,
            global,
            initial_conditions,
            initial_depth,
            initial_elevation,
            input_files,
            title,
        })
    }
}
#[derive(Debug)]
pub enum BinaryDataFile1Format {
    Bin,
    Serafin,
    Serafind,
    Med,
}

impl<'a> TryFrom<&'a str> for BinaryDataFile1Format {
    type Error = ConfigImportErrors;
    fn try_from(value: &'a str) -> Result<Self, Self::Error> {
        match value {
            "BIN" => Ok(BinaryDataFile1Format::Bin),
            "SERAFIN" => Ok(BinaryDataFile1Format::Serafin),
            "SERAFIND" => Ok(BinaryDataFile1Format::Serafind),
            "MED" => Ok(BinaryDataFile1Format::Med),
            _ => Err(ConfigImportErrors::UnsupportedValue {
                value: ConfigValue::from(value.to_string()),
            }),
        }
    }
}
impl TryFrom<String> for BinaryDataFile1Format {
    type Error = ConfigImportErrors;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        BinaryDataFile1Format::try_from(value.as_str())
    }
}
impl TryFrom<&ConfigValue> for BinaryDataFile1Format {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::String(value) => BinaryDataFile1Format::try_from(value.as_str()),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "String".into(),
            }),
        }
    }
}

impl TryFrom<&ConfigValue> for Vec<BinaryDataFile1Format> {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::StringCollection(values) => values
                .iter()
                .map(|value| BinaryDataFile1Format::try_from(value.as_str()))
                .collect(),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "StringCollection".into(),
            }),
        }
    }
}

#[derive(Debug)]
pub enum BinaryDataFile2Format {
    Bin,
    Serafin,
    Serafind,
    Med,
}

impl<'a> TryFrom<&'a str> for BinaryDataFile2Format {
    type Error = ConfigImportErrors;
    fn try_from(value: &'a str) -> Result<Self, Self::Error> {
        match value {
            "BIN" => Ok(BinaryDataFile2Format::Bin),
            "SERAFIN" => Ok(BinaryDataFile2Format::Serafin),
            "SERAFIND" => Ok(BinaryDataFile2Format::Serafind),
            "MED" => Ok(BinaryDataFile2Format::Med),
            _ => Err(ConfigImportErrors::UnsupportedValue {
                value: ConfigValue::from(value.to_string()),
            }),
        }
    }
}
impl TryFrom<String> for BinaryDataFile2Format {
    type Error = ConfigImportErrors;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        BinaryDataFile2Format::try_from(value.as_str())
    }
}
impl TryFrom<&ConfigValue> for BinaryDataFile2Format {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::String(value) => BinaryDataFile2Format::try_from(value.as_str()),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "String".into(),
            }),
        }
    }
}

impl TryFrom<&ConfigValue> for Vec<BinaryDataFile2Format> {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::StringCollection(values) => values
                .iter()
                .map(|value| BinaryDataFile2Format::try_from(value.as_str()))
                .collect(),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "StringCollection".into(),
            }),
        }
    }
}

#[derive(Debug)]
pub enum InitialConditions {
    ZeroElevation,
    ConstantElevation,
    ZeroDepth,
    ConstantDepth,
    Special,
    Particulieres,
    Particular,
    TpxoSatelliteAltimetry,
}

impl<'a> TryFrom<&'a str> for InitialConditions {
    type Error = ConfigImportErrors;
    fn try_from(value: &'a str) -> Result<Self, Self::Error> {
        match value {
            "ZERO ELEVATION" => Ok(InitialConditions::ZeroElevation),
            "CONSTANT ELEVATION" => Ok(InitialConditions::ConstantElevation),
            "ZERO DEPTH" => Ok(InitialConditions::ZeroDepth),
            "CONSTANT DEPTH" => Ok(InitialConditions::ConstantDepth),
            "SPECIAL" => Ok(InitialConditions::Special),
            "PARTICULIERES" => Ok(InitialConditions::Particulieres),
            "PARTICULAR" => Ok(InitialConditions::Particular),
            "TPXO SATELLITE ALTIMETRY" => Ok(InitialConditions::TpxoSatelliteAltimetry),
            _ => Err(ConfigImportErrors::UnsupportedValue {
                value: ConfigValue::from(value.to_string()),
            }),
        }
    }
}
impl TryFrom<String> for InitialConditions {
    type Error = ConfigImportErrors;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        InitialConditions::try_from(value.as_str())
    }
}
impl TryFrom<&ConfigValue> for InitialConditions {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::String(value) => InitialConditions::try_from(value.as_str()),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "String".into(),
            }),
        }
    }
}

impl TryFrom<&ConfigValue> for Vec<InitialConditions> {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::StringCollection(values) => values
                .iter()
                .map(|value| InitialConditions::try_from(value.as_str()))
                .collect(),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "StringCollection".into(),
            }),
        }
    }
}
