//! # Config entries for section Telemac2d / particle_transport / drogues
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

#[derive(Debug)]
pub struct Drogues {
    pub ascii_drogues_file: String,
    pub binary_drogues_file: String,
    pub drogues_file_format: DroguesFileFormat,
    pub drogues_initial_positioning_data_file: String,
    pub format_of_the_drogues_positioning_data_file: FormatOfTheDroguesPositioningDataFile,
    pub initial_drogues_sampling_density: Vec<f64>,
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
        let ascii_drogues_file =
            if let Some(ascii_drogues_file_config) = config.get(&ascii_drogues_file_key) {
                String::try_from(ascii_drogues_file_config)?
            } else {
                String::from("")
            };
        let binary_drogues_file_key = String::from("BINARY DROGUES FILE");
        let binary_drogues_file =
            if let Some(binary_drogues_file_config) = config.get(&binary_drogues_file_key) {
                String::try_from(binary_drogues_file_config)?
            } else {
                String::from("")
            };
        let drogues_file_format_key = String::from("DROGUES FILE FORMAT");
        let drogues_file_format =
            if let Some(drogues_file_format_config) = config.get(&drogues_file_format_key) {
                DroguesFileFormat::try_from(drogues_file_format_config)?
            } else {
                DroguesFileFormat::try_from("TECPLOT")?
            };
        let drogues_initial_positioning_data_file_key =
            String::from("DROGUES INITIAL POSITIONING DATA FILE");
        let drogues_initial_positioning_data_file =
            if let Some(drogues_initial_positioning_data_file_config) =
                config.get(&drogues_initial_positioning_data_file_key)
            {
                String::try_from(drogues_initial_positioning_data_file_config)?
            } else {
                String::from("")
            };
        let format_of_the_drogues_positioning_data_file_key =
            String::from("FORMAT OF THE DROGUES POSITIONING DATA FILE");
        let format_of_the_drogues_positioning_data_file =
            if let Some(format_of_the_drogues_positioning_data_file_config) =
                config.get(&format_of_the_drogues_positioning_data_file_key)
            {
                FormatOfTheDroguesPositioningDataFile::try_from(
                    format_of_the_drogues_positioning_data_file_config,
                )?
            } else {
                FormatOfTheDroguesPositioningDataFile::try_from("BKASCI2S")?
            };
        let initial_drogues_sampling_density_key = String::from("INITIAL DROGUES SAMPLING DENSITY");
        let initial_drogues_sampling_density =
            if let Some(initial_drogues_sampling_density_config) =
                config.get(&initial_drogues_sampling_density_key)
            {
                Vec::<f64>::try_from(initial_drogues_sampling_density_config)?
            } else {
                vec![1000.0, 1000.0]
            };
        let maximum_number_of_drogues_key = String::from("MAXIMUM NUMBER OF DROGUES");
        let maximum_number_of_drogues = if let Some(maximum_number_of_drogues_config) =
            config.get(&maximum_number_of_drogues_key)
        {
            i64::try_from(maximum_number_of_drogues_config)?
        } else {
            0_i64
        };
        let previous_drogues_file_key = String::from("PREVIOUS DROGUES FILE");
        let previous_drogues_file =
            if let Some(previous_drogues_file_config) = config.get(&previous_drogues_file_key) {
                String::try_from(previous_drogues_file_config)?
            } else {
                String::from("")
            };
        let previous_drogues_file_format_key = String::from("PREVIOUS DROGUES FILE FORMAT");
        let previous_drogues_file_format = if let Some(previous_drogues_file_format_config) =
            config.get(&previous_drogues_file_format_key)
        {
            PreviousDroguesFileFormat::try_from(previous_drogues_file_format_config)?
        } else {
            PreviousDroguesFileFormat::try_from("BKBINPCL")?
        };
        let printout_period_for_drogues_key = String::from("PRINTOUT PERIOD FOR DROGUES");
        let printout_period_for_drogues = if let Some(printout_period_for_drogues_config) =
            config.get(&printout_period_for_drogues_key)
        {
            i64::try_from(printout_period_for_drogues_config)?
        } else {
            1_i64
        };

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
#[derive(Debug)]
pub enum DroguesFileFormat {
    Bkbinpcl,
    Tecplot,
}

impl<'a> TryFrom<&'a str> for DroguesFileFormat {
    type Error = ConfigImportErrors;
    fn try_from(value: &'a str) -> Result<Self, Self::Error> {
        match value {
            "BKBINPCL" => Ok(DroguesFileFormat::Bkbinpcl),
            "TECPLOT" => Ok(DroguesFileFormat::Tecplot),
            _ => Err(ConfigImportErrors::UnsupportedValue {
                value: ConfigValue::from(value.to_string()),
            }),
        }
    }
}
impl TryFrom<String> for DroguesFileFormat {
    type Error = ConfigImportErrors;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        DroguesFileFormat::try_from(value.as_str())
    }
}
impl TryFrom<&ConfigValue> for DroguesFileFormat {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::String(value) => DroguesFileFormat::try_from(value.as_str()),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "String".into(),
            }),
        }
    }
}

impl TryFrom<&ConfigValue> for Vec<DroguesFileFormat> {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::StringCollection(values) => values
                .iter()
                .map(|value| DroguesFileFormat::try_from(value.as_str()))
                .collect(),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "StringCollection".into(),
            }),
        }
    }
}

#[derive(Debug)]
pub enum FormatOfTheDroguesPositioningDataFile {
    Bkasci2s,
}

impl<'a> TryFrom<&'a str> for FormatOfTheDroguesPositioningDataFile {
    type Error = ConfigImportErrors;
    fn try_from(value: &'a str) -> Result<Self, Self::Error> {
        match value {
            "BKASCI2S" => Ok(FormatOfTheDroguesPositioningDataFile::Bkasci2s),
            _ => Err(ConfigImportErrors::UnsupportedValue {
                value: ConfigValue::from(value.to_string()),
            }),
        }
    }
}
impl TryFrom<String> for FormatOfTheDroguesPositioningDataFile {
    type Error = ConfigImportErrors;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        FormatOfTheDroguesPositioningDataFile::try_from(value.as_str())
    }
}
impl TryFrom<&ConfigValue> for FormatOfTheDroguesPositioningDataFile {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::String(value) => {
                FormatOfTheDroguesPositioningDataFile::try_from(value.as_str())
            }
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "String".into(),
            }),
        }
    }
}

impl TryFrom<&ConfigValue> for Vec<FormatOfTheDroguesPositioningDataFile> {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::StringCollection(values) => values
                .iter()
                .map(|value| FormatOfTheDroguesPositioningDataFile::try_from(value.as_str()))
                .collect(),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "StringCollection".into(),
            }),
        }
    }
}

#[derive(Debug)]
pub enum PreviousDroguesFileFormat {
    Bkbinpcl,
    Bkascpcl,
}

impl<'a> TryFrom<&'a str> for PreviousDroguesFileFormat {
    type Error = ConfigImportErrors;
    fn try_from(value: &'a str) -> Result<Self, Self::Error> {
        match value {
            "BKBINPCL" => Ok(PreviousDroguesFileFormat::Bkbinpcl),
            "BKASCPCL" => Ok(PreviousDroguesFileFormat::Bkascpcl),
            _ => Err(ConfigImportErrors::UnsupportedValue {
                value: ConfigValue::from(value.to_string()),
            }),
        }
    }
}
impl TryFrom<String> for PreviousDroguesFileFormat {
    type Error = ConfigImportErrors;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        PreviousDroguesFileFormat::try_from(value.as_str())
    }
}
impl TryFrom<&ConfigValue> for PreviousDroguesFileFormat {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::String(value) => PreviousDroguesFileFormat::try_from(value.as_str()),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "String".into(),
            }),
        }
    }
}

impl TryFrom<&ConfigValue> for Vec<PreviousDroguesFileFormat> {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::StringCollection(values) => values
                .iter()
                .map(|value| PreviousDroguesFileFormat::try_from(value.as_str()))
                .collect(),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "StringCollection".into(),
            }),
        }
    }
}
