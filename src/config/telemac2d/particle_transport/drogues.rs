//! # Config entries for section Telemac2d / particle_transport / drogues
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

pub struct Drogues {
    pub ascii_drogues_file: String,
    pub binary_drogues_file: String,
    pub drogues_file_format: DroguesFileFormat,
    pub drogues_initial_positioning_data_file: String,
    pub format_of_the_drogues_positioning_data_file: FormatOfTheDroguesPositioningDataFile,
    pub initial_drogues_sampling_density: f64,
    pub maximum_number_of_drogues: i64,
    pub previous_drogues_file: String,
    pub previous_drogues_file_format: PreviousDroguesFileFormat,
    pub printout_period_for_drogues: i64,
}

impl Drogues {
    /// Create a Drogues from a [casfile]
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
    /// let cfg = Drogues::try_from_config(casfile).unwrap();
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
        let ascii_drogues_file_key = String::from("ASCII DROGUES FILE");
        let ascii_drogues_file_config =
            config
                .get(&ascii_drogues_file_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: ascii_drogues_file_key,
                })?;
        let ascii_drogues_file = String::try_from(ascii_drogues_file_config)?;
        let binary_drogues_file_key = String::from("BINARY DROGUES FILE");
        let binary_drogues_file_config =
            config
                .get(&binary_drogues_file_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: binary_drogues_file_key,
                })?;
        let binary_drogues_file = String::try_from(binary_drogues_file_config)?;
        let drogues_file_format_key = String::from("DROGUES FILE FORMAT");
        let drogues_file_format_config =
            config
                .get(&drogues_file_format_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: drogues_file_format_key,
                })?;
        let drogues_file_format = DroguesFileFormat::try_from(drogues_file_format_config)?;
        let drogues_initial_positioning_data_file_key =
            String::from("DROGUES INITIAL POSITIONING DATA FILE");
        let drogues_initial_positioning_data_file_config = config
            .get(&drogues_initial_positioning_data_file_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: drogues_initial_positioning_data_file_key,
            })?;
        let drogues_initial_positioning_data_file =
            String::try_from(drogues_initial_positioning_data_file_config)?;
        let format_of_the_drogues_positioning_data_file_key =
            String::from("FORMAT OF THE DROGUES POSITIONING DATA FILE");
        let format_of_the_drogues_positioning_data_file_config = config
            .get(&format_of_the_drogues_positioning_data_file_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: format_of_the_drogues_positioning_data_file_key,
            })?;
        let format_of_the_drogues_positioning_data_file =
            FormatOfTheDroguesPositioningDataFile::try_from(
                format_of_the_drogues_positioning_data_file_config,
            )?;
        let initial_drogues_sampling_density_key = String::from("INITIAL DROGUES SAMPLING DENSITY");
        let initial_drogues_sampling_density_config = config
            .get(&initial_drogues_sampling_density_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: initial_drogues_sampling_density_key,
            })?;
        let initial_drogues_sampling_density =
            f64::try_from(initial_drogues_sampling_density_config)?;
        let maximum_number_of_drogues_key = String::from("MAXIMUM NUMBER OF DROGUES");
        let maximum_number_of_drogues_config =
            config
                .get(&maximum_number_of_drogues_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: maximum_number_of_drogues_key,
                })?;
        let maximum_number_of_drogues = i64::try_from(maximum_number_of_drogues_config)?;
        let previous_drogues_file_key = String::from("PREVIOUS DROGUES FILE");
        let previous_drogues_file_config =
            config
                .get(&previous_drogues_file_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: previous_drogues_file_key,
                })?;
        let previous_drogues_file = String::try_from(previous_drogues_file_config)?;
        let previous_drogues_file_format_key = String::from("PREVIOUS DROGUES FILE FORMAT");
        let previous_drogues_file_format_config = config
            .get(&previous_drogues_file_format_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: previous_drogues_file_format_key,
            })?;
        let previous_drogues_file_format =
            PreviousDroguesFileFormat::try_from(previous_drogues_file_format_config)?;
        let printout_period_for_drogues_key = String::from("PRINTOUT PERIOD FOR DROGUES");
        let printout_period_for_drogues_config = config
            .get(&printout_period_for_drogues_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: printout_period_for_drogues_key,
            })?;
        let printout_period_for_drogues = i64::try_from(printout_period_for_drogues_config)?;

        Ok(Self {
            ascii_drogues_file,
            binary_drogues_file,
            drogues_file_format,
            drogues_initial_positioning_data_file,
            format_of_the_drogues_positioning_data_file,
            initial_drogues_sampling_density,
            maximum_number_of_drogues,
            previous_drogues_file,
            previous_drogues_file_format,
            printout_period_for_drogues,
        })
    }
}
pub enum DroguesFileFormat {
    Bkbinpcl,
    Tecplot,
}

impl TryFrom<&ConfigValue> for DroguesFileFormat {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::String(value) => match value.as_str() {
                "BKBINPCL" => Ok(DroguesFileFormat::Bkbinpcl),
                "TECPLOT" => Ok(DroguesFileFormat::Tecplot),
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

pub enum FormatOfTheDroguesPositioningDataFile {
    Bkasci2s,
}

impl TryFrom<&ConfigValue> for FormatOfTheDroguesPositioningDataFile {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::String(value) => match value.as_str() {
                "BKASCI2S" => Ok(FormatOfTheDroguesPositioningDataFile::Bkasci2s),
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

pub enum PreviousDroguesFileFormat {
    Bkbinpcl,
    Bkascpcl,
}

impl TryFrom<&ConfigValue> for PreviousDroguesFileFormat {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::String(value) => match value.as_str() {
                "BKBINPCL" => Ok(PreviousDroguesFileFormat::Bkbinpcl),
                "BKASCPCL" => Ok(PreviousDroguesFileFormat::Bkascpcl),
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
