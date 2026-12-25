//! # Config entries for section Telemac2d / computation_environment / restart
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

#[derive(Debug)]
pub struct Restart {
    pub computation_continued: bool,
    pub initial_time_set_to_zero: bool,
    pub previous_computation_file: String,
    pub previous_computation_file_format: PreviousComputationFileFormat,
    pub record_number_for_restart: i64,
    pub record_number_in_restart_file: i64,
    pub restart_file: String,
    pub restart_file_format: RestartFileFormat,
    pub restart_file_printout_period: i64,
    pub restart_mode: bool,
    pub use_maximum_values_from_previous_computation_file: bool,
}

impl Restart {
    /// Create a Restart from a [casfile]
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
    /// let cfg = Restart::try_from_config(casfile).unwrap();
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
        let computation_continued_key = String::from("COMPUTATION CONTINUED");
        let computation_continued =
            if let Some(computation_continued_config) = config.get(&computation_continued_key) {
                bool::try_from(computation_continued_config)?
            } else {
                false
            };
        let initial_time_set_to_zero_key = String::from("INITIAL TIME SET TO ZERO");
        let initial_time_set_to_zero = if let Some(initial_time_set_to_zero_config) =
            config.get(&initial_time_set_to_zero_key)
        {
            bool::try_from(initial_time_set_to_zero_config)?
        } else {
            false
        };
        let previous_computation_file_key = String::from("PREVIOUS COMPUTATION FILE");
        let previous_computation_file = if let Some(previous_computation_file_config) =
            config.get(&previous_computation_file_key)
        {
            String::try_from(previous_computation_file_config)?
        } else {
            String::from("")
        };
        let previous_computation_file_format_key = String::from("PREVIOUS COMPUTATION FILE FORMAT");
        let previous_computation_file_format =
            if let Some(previous_computation_file_format_config) =
                config.get(&previous_computation_file_format_key)
            {
                PreviousComputationFileFormat::try_from(previous_computation_file_format_config)?
            } else {
                PreviousComputationFileFormat::try_from("SERAFIN")?
            };
        let record_number_for_restart_key = String::from("RECORD NUMBER FOR RESTART");
        let record_number_for_restart = if let Some(record_number_for_restart_config) =
            config.get(&record_number_for_restart_key)
        {
            i64::try_from(record_number_for_restart_config)?
        } else {
            -1_i64
        };
        let record_number_in_restart_file_key = String::from("RECORD NUMBER IN RESTART FILE");
        let record_number_in_restart_file = if let Some(record_number_in_restart_file_config) =
            config.get(&record_number_in_restart_file_key)
        {
            i64::try_from(record_number_in_restart_file_config)?
        } else {
            -1_i64
        };
        let restart_file_key = String::from("RESTART FILE");
        let restart_file = if let Some(restart_file_config) = config.get(&restart_file_key) {
            String::try_from(restart_file_config)?
        } else {
            String::from("")
        };
        let restart_file_format_key = String::from("RESTART FILE FORMAT");
        let restart_file_format =
            if let Some(restart_file_format_config) = config.get(&restart_file_format_key) {
                RestartFileFormat::try_from(restart_file_format_config)?
            } else {
                RestartFileFormat::try_from("SERAFIND")?
            };
        let restart_file_printout_period_key = String::from("RESTART FILE PRINTOUT PERIOD");
        let restart_file_printout_period = if let Some(restart_file_printout_period_config) =
            config.get(&restart_file_printout_period_key)
        {
            i64::try_from(restart_file_printout_period_config)?
        } else {
            0_i64
        };
        let restart_mode_key = String::from("RESTART MODE");
        let restart_mode = if let Some(restart_mode_config) = config.get(&restart_mode_key) {
            bool::try_from(restart_mode_config)?
        } else {
            false
        };
        let use_maximum_values_from_previous_computation_file_key =
            String::from("USE MAXIMUM VALUES FROM PREVIOUS COMPUTATION FILE");
        let use_maximum_values_from_previous_computation_file =
            if let Some(use_maximum_values_from_previous_computation_file_config) =
                config.get(&use_maximum_values_from_previous_computation_file_key)
            {
                bool::try_from(use_maximum_values_from_previous_computation_file_config)?
            } else {
                true
            };

        Ok(Self {
            computation_continued,
            initial_time_set_to_zero,
            previous_computation_file,
            previous_computation_file_format,
            record_number_for_restart,
            record_number_in_restart_file,
            restart_file,
            restart_file_format,
            restart_file_printout_period,
            restart_mode,
            use_maximum_values_from_previous_computation_file,
        })
    }
}
#[derive(Debug)]
pub enum PreviousComputationFileFormat {
    Serafin,
    Serafind,
    Med,
}

impl<'a> TryFrom<&'a str> for PreviousComputationFileFormat {
    type Error = ConfigImportErrors;
    fn try_from(value: &'a str) -> Result<Self, Self::Error> {
        match value {
            "SERAFIN" => Ok(PreviousComputationFileFormat::Serafin),
            "SERAFIND" => Ok(PreviousComputationFileFormat::Serafind),
            "MED" => Ok(PreviousComputationFileFormat::Med),
            _ => Err(ConfigImportErrors::UnsupportedValue {
                value: ConfigValue::from(value.to_string()),
            }),
        }
    }
}
impl TryFrom<String> for PreviousComputationFileFormat {
    type Error = ConfigImportErrors;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        PreviousComputationFileFormat::try_from(value.as_str())
    }
}
impl TryFrom<&ConfigValue> for PreviousComputationFileFormat {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::String(value) => PreviousComputationFileFormat::try_from(value.as_str()),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "String".into(),
            }),
        }
    }
}

impl TryFrom<&ConfigValue> for Vec<PreviousComputationFileFormat> {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::StringCollection(values) => values
                .iter()
                .map(|value| PreviousComputationFileFormat::try_from(value.as_str()))
                .collect(),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "StringCollection".into(),
            }),
        }
    }
}

#[derive(Debug)]
pub enum RestartFileFormat {
    Serafin,
    Serafind,
    Med,
}

impl<'a> TryFrom<&'a str> for RestartFileFormat {
    type Error = ConfigImportErrors;
    fn try_from(value: &'a str) -> Result<Self, Self::Error> {
        match value {
            "SERAFIN" => Ok(RestartFileFormat::Serafin),
            "SERAFIND" => Ok(RestartFileFormat::Serafind),
            "MED" => Ok(RestartFileFormat::Med),
            _ => Err(ConfigImportErrors::UnsupportedValue {
                value: ConfigValue::from(value.to_string()),
            }),
        }
    }
}
impl TryFrom<String> for RestartFileFormat {
    type Error = ConfigImportErrors;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        RestartFileFormat::try_from(value.as_str())
    }
}
impl TryFrom<&ConfigValue> for RestartFileFormat {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::String(value) => RestartFileFormat::try_from(value.as_str()),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "String".into(),
            }),
        }
    }
}

impl TryFrom<&ConfigValue> for Vec<RestartFileFormat> {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::StringCollection(values) => values
                .iter()
                .map(|value| RestartFileFormat::try_from(value.as_str()))
                .collect(),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "StringCollection".into(),
            }),
        }
    }
}
