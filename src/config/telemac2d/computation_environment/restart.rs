//! # Config entries for section Telemac2d / computation_environment / restart
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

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
        let computation_continued_config =
            config
                .get(&computation_continued_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: computation_continued_key,
                })?;
        let computation_continued = bool::try_from(computation_continued_config)?;
        let initial_time_set_to_zero_key = String::from("INITIAL TIME SET TO ZERO");
        let initial_time_set_to_zero_config =
            config
                .get(&initial_time_set_to_zero_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: initial_time_set_to_zero_key,
                })?;
        let initial_time_set_to_zero = bool::try_from(initial_time_set_to_zero_config)?;
        let previous_computation_file_key = String::from("PREVIOUS COMPUTATION FILE");
        let previous_computation_file_config =
            config
                .get(&previous_computation_file_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: previous_computation_file_key,
                })?;
        let previous_computation_file = String::try_from(previous_computation_file_config)?;
        let previous_computation_file_format_key = String::from("PREVIOUS COMPUTATION FILE FORMAT");
        let previous_computation_file_format_config = config
            .get(&previous_computation_file_format_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: previous_computation_file_format_key,
            })?;
        let previous_computation_file_format =
            PreviousComputationFileFormat::try_from(previous_computation_file_format_config)?;
        let record_number_for_restart_key = String::from("RECORD NUMBER FOR RESTART");
        let record_number_for_restart_config =
            config
                .get(&record_number_for_restart_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: record_number_for_restart_key,
                })?;
        let record_number_for_restart = i64::try_from(record_number_for_restart_config)?;
        let record_number_in_restart_file_key = String::from("RECORD NUMBER IN RESTART FILE");
        let record_number_in_restart_file_config = config
            .get(&record_number_in_restart_file_key)
            .ok_or(ConfigImportErrors::MissingValue {
            key: record_number_in_restart_file_key,
        })?;
        let record_number_in_restart_file = i64::try_from(record_number_in_restart_file_config)?;
        let restart_file_key = String::from("RESTART FILE");
        let restart_file_config =
            config
                .get(&restart_file_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: restart_file_key,
                })?;
        let restart_file = String::try_from(restart_file_config)?;
        let restart_file_format_key = String::from("RESTART FILE FORMAT");
        let restart_file_format_config =
            config
                .get(&restart_file_format_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: restart_file_format_key,
                })?;
        let restart_file_format = RestartFileFormat::try_from(restart_file_format_config)?;
        let restart_file_printout_period_key = String::from("RESTART FILE PRINTOUT PERIOD");
        let restart_file_printout_period_config = config
            .get(&restart_file_printout_period_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: restart_file_printout_period_key,
            })?;
        let restart_file_printout_period = i64::try_from(restart_file_printout_period_config)?;
        let restart_mode_key = String::from("RESTART MODE");
        let restart_mode_config =
            config
                .get(&restart_mode_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: restart_mode_key,
                })?;
        let restart_mode = bool::try_from(restart_mode_config)?;
        let use_maximum_values_from_previous_computation_file_key =
            String::from("USE MAXIMUM VALUES FROM PREVIOUS COMPUTATION FILE");
        let use_maximum_values_from_previous_computation_file_config = config
            .get(&use_maximum_values_from_previous_computation_file_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: use_maximum_values_from_previous_computation_file_key,
            })?;
        let use_maximum_values_from_previous_computation_file =
            bool::try_from(use_maximum_values_from_previous_computation_file_config)?;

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
pub enum PreviousComputationFileFormat {
    Serafin,
    Serafind,
    Med,
}

impl TryFrom<&ConfigValue> for PreviousComputationFileFormat {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::String(value) => match value.as_str() {
                "SERAFIN" => Ok(PreviousComputationFileFormat::Serafin),
                "SERAFIND" => Ok(PreviousComputationFileFormat::Serafind),
                "MED" => Ok(PreviousComputationFileFormat::Med),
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

pub enum RestartFileFormat {
    Serafin,
    Serafind,
    Med,
}

impl TryFrom<&ConfigValue> for RestartFileFormat {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::String(value) => match value.as_str() {
                "SERAFIN" => Ok(RestartFileFormat::Serafin),
                "SERAFIND" => Ok(RestartFileFormat::Serafind),
                "MED" => Ok(RestartFileFormat::Med),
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
