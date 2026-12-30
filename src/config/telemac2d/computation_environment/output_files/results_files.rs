//! # Config entries for section Telemac2d / computation_environment / output_files / results_files
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

#[derive(Debug)]
pub struct ResultsFiles {
    pub binary_results_file: String,
    pub binary_results_file_format: BinaryResultsFileFormat,
    pub formatted_results_file: String,
    pub formatted_results_file_1: String,
    pub formatted_results_file_2: String,
    pub formatted_results_file_3: String,
    pub formatted_results_file_4: String,
    pub formatted_results_file_5: String,
    pub formatted_results_file_6: String,
    pub graphic_printout_period: i64,
    pub names_of_private_variables: String,
    pub number_of_first_time_step_for_graphic_printouts: i64,
    pub number_of_private_arrays: i64,
    pub result_file_in_longitude_latitude: bool,
    pub results_file: String,
    pub results_file_format: ResultsFileFormat,
    pub variables_for_graphic_printouts: VariablesForGraphicPrintouts,
}

impl ResultsFiles {
    /// Create a ResultsFiles from a [casfile]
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
    /// let cfg = ResultsFiles::try_from_config(casfile).unwrap();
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
        let binary_results_file_key = String::from("BINARY RESULTS FILE");
        let binary_results_file =
            if let Some(binary_results_file_config) = config.get(&binary_results_file_key) {
                String::try_from(binary_results_file_config)?
            } else {
                String::from("")
            };
        let binary_results_file_format_key = String::from("BINARY RESULTS FILE FORMAT");
        let binary_results_file_format = if let Some(binary_results_file_format_config) =
            config.get(&binary_results_file_format_key)
        {
            BinaryResultsFileFormat::try_from(binary_results_file_format_config)?
        } else {
            BinaryResultsFileFormat::try_from("BIN")?
        };
        let formatted_results_file_key = String::from("FORMATTED RESULTS FILE");
        let formatted_results_file =
            if let Some(formatted_results_file_config) = config.get(&formatted_results_file_key) {
                String::try_from(formatted_results_file_config)?
            } else {
                String::from("")
            };
        let formatted_results_file_1_key = String::from("FORMATTED RESULTS FILE 1");
        let formatted_results_file_1 = if let Some(formatted_results_file_1_config) =
            config.get(&formatted_results_file_1_key)
        {
            String::try_from(formatted_results_file_1_config)?
        } else {
            String::from("")
        };
        let formatted_results_file_2_key = String::from("FORMATTED RESULTS FILE 2");
        let formatted_results_file_2 = if let Some(formatted_results_file_2_config) =
            config.get(&formatted_results_file_2_key)
        {
            String::try_from(formatted_results_file_2_config)?
        } else {
            String::from("")
        };
        let formatted_results_file_3_key = String::from("FORMATTED RESULTS FILE 3");
        let formatted_results_file_3 = if let Some(formatted_results_file_3_config) =
            config.get(&formatted_results_file_3_key)
        {
            String::try_from(formatted_results_file_3_config)?
        } else {
            String::from("")
        };
        let formatted_results_file_4_key = String::from("FORMATTED RESULTS FILE 4");
        let formatted_results_file_4 = if let Some(formatted_results_file_4_config) =
            config.get(&formatted_results_file_4_key)
        {
            String::try_from(formatted_results_file_4_config)?
        } else {
            String::from("")
        };
        let formatted_results_file_5_key = String::from("FORMATTED RESULTS FILE 5");
        let formatted_results_file_5 = if let Some(formatted_results_file_5_config) =
            config.get(&formatted_results_file_5_key)
        {
            String::try_from(formatted_results_file_5_config)?
        } else {
            String::from("")
        };
        let formatted_results_file_6_key = String::from("FORMATTED RESULTS FILE 6");
        let formatted_results_file_6 = if let Some(formatted_results_file_6_config) =
            config.get(&formatted_results_file_6_key)
        {
            String::try_from(formatted_results_file_6_config)?
        } else {
            String::from("")
        };
        let graphic_printout_period_key = String::from("GRAPHIC PRINTOUT PERIOD");
        let graphic_printout_period = if let Some(graphic_printout_period_config) =
            config.get(&graphic_printout_period_key)
        {
            i64::try_from(graphic_printout_period_config)?
        } else {
            1_i64
        };
        let names_of_private_variables_key = String::from("NAMES OF PRIVATE VARIABLES");
        let names_of_private_variables = if let Some(names_of_private_variables_config) =
            config.get(&names_of_private_variables_key)
        {
            String::try_from(names_of_private_variables_config)?
        } else {
            return Err(ConfigImportErrors::MissingValue {
                key: names_of_private_variables_key,
            });
        };
        let number_of_first_time_step_for_graphic_printouts_key =
            String::from("NUMBER OF FIRST TIME STEP FOR GRAPHIC PRINTOUTS");
        let number_of_first_time_step_for_graphic_printouts =
            if let Some(number_of_first_time_step_for_graphic_printouts_config) =
                config.get(&number_of_first_time_step_for_graphic_printouts_key)
            {
                i64::try_from(number_of_first_time_step_for_graphic_printouts_config)?
            } else {
                0_i64
            };
        let number_of_private_arrays_key = String::from("NUMBER OF PRIVATE ARRAYS");
        let number_of_private_arrays = if let Some(number_of_private_arrays_config) =
            config.get(&number_of_private_arrays_key)
        {
            i64::try_from(number_of_private_arrays_config)?
        } else {
            0_i64
        };
        let result_file_in_longitude_latitude_key =
            String::from("RESULT FILE IN LONGITUDE-LATITUDE");
        let result_file_in_longitude_latitude =
            if let Some(result_file_in_longitude_latitude_config) =
                config.get(&result_file_in_longitude_latitude_key)
            {
                bool::try_from(result_file_in_longitude_latitude_config)?
            } else {
                true
            };
        let results_file_key = String::from("RESULTS FILE");
        let results_file = if let Some(results_file_config) = config.get(&results_file_key) {
            String::try_from(results_file_config)?
        } else {
            String::from("")
        };
        let results_file_format_key = String::from("RESULTS FILE FORMAT");
        let results_file_format =
            if let Some(results_file_format_config) = config.get(&results_file_format_key) {
                ResultsFileFormat::try_from(results_file_format_config)?
            } else {
                ResultsFileFormat::try_from("SERAFIN")?
            };
        let variables_for_graphic_printouts_key = String::from("VARIABLES FOR GRAPHIC PRINTOUTS");
        let variables_for_graphic_printouts = if let Some(variables_for_graphic_printouts_config) =
            config.get(&variables_for_graphic_printouts_key)
        {
            VariablesForGraphicPrintouts::try_from(variables_for_graphic_printouts_config)?
        } else {
            VariablesForGraphicPrintouts::try_from("U;V;H;B")?
        };

        Ok(Self {
            binary_results_file,
            binary_results_file_format,
            formatted_results_file,
            formatted_results_file_1,
            formatted_results_file_2,
            formatted_results_file_3,
            formatted_results_file_4,
            formatted_results_file_5,
            formatted_results_file_6,
            graphic_printout_period,
            names_of_private_variables,
            number_of_first_time_step_for_graphic_printouts,
            number_of_private_arrays,
            result_file_in_longitude_latitude,
            results_file,
            results_file_format,
            variables_for_graphic_printouts,
        })
    }
}
#[derive(Debug)]
pub enum BinaryResultsFileFormat {
    Bin,
    Serafin,
    Serafind,
    Med,
}

impl<'a> TryFrom<&'a str> for BinaryResultsFileFormat {
    type Error = ConfigImportErrors;
    fn try_from(value: &'a str) -> Result<Self, Self::Error> {
        match value {
            "BIN" => Ok(BinaryResultsFileFormat::Bin),
            "SERAFIN" => Ok(BinaryResultsFileFormat::Serafin),
            "SERAFIND" => Ok(BinaryResultsFileFormat::Serafind),
            "MED" => Ok(BinaryResultsFileFormat::Med),
            _ => Err(ConfigImportErrors::UnsupportedValue {
                value: ConfigValue::from(value.to_string()),
            }),
        }
    }
}
impl TryFrom<String> for BinaryResultsFileFormat {
    type Error = ConfigImportErrors;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        BinaryResultsFileFormat::try_from(value.as_str())
    }
}
impl TryFrom<&ConfigValue> for BinaryResultsFileFormat {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::String(value) => BinaryResultsFileFormat::try_from(value.as_str()),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "String".into(),
            }),
        }
    }
}

impl TryFrom<&ConfigValue> for Vec<BinaryResultsFileFormat> {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::StringCollection(values) => values
                .iter()
                .map(|value| BinaryResultsFileFormat::try_from(value.as_str()))
                .collect(),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "StringCollection".into(),
            }),
        }
    }
}

#[derive(Debug)]
pub enum ResultsFileFormat {
    Serafin,
    Serafind,
    Med,
}

impl<'a> TryFrom<&'a str> for ResultsFileFormat {
    type Error = ConfigImportErrors;
    fn try_from(value: &'a str) -> Result<Self, Self::Error> {
        match value {
            "SERAFIN" => Ok(ResultsFileFormat::Serafin),
            "SERAFIND" => Ok(ResultsFileFormat::Serafind),
            "MED" => Ok(ResultsFileFormat::Med),
            _ => Err(ConfigImportErrors::UnsupportedValue {
                value: ConfigValue::from(value.to_string()),
            }),
        }
    }
}
impl TryFrom<String> for ResultsFileFormat {
    type Error = ConfigImportErrors;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        ResultsFileFormat::try_from(value.as_str())
    }
}
impl TryFrom<&ConfigValue> for ResultsFileFormat {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::String(value) => ResultsFileFormat::try_from(value.as_str()),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "String".into(),
            }),
        }
    }
}

impl TryFrom<&ConfigValue> for Vec<ResultsFileFormat> {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::StringCollection(values) => values
                .iter()
                .map(|value| ResultsFileFormat::try_from(value.as_str()))
                .collect(),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "StringCollection".into(),
            }),
        }
    }
}

#[derive(Debug)]
pub enum VariablesForGraphicPrintouts {
    /// "velocity along x axis (m/s)"
    U,
    /// "velocity along y axis (m/s)"
    V,
    /// "wave celerity (m/s)"
    C,
    /// "water depth (m)"
    H,
    /// "free surface elevation (m)"
    S,
    /// "bottom elevation (m)"
    B,
    /// "Froude number"
    F,
    /// "scalar flowrate of fluid (m2/s)"
    Q,
    /// "tracer i etc."
    Ti,
    /// "All the tracers 1 to 9."
    T,
    /// "All the tracers 10 to 19."
    T1,
    /// "turbulent kinetic energy in k-epsilon model (J/kg)"
    K,
    /// "dissipation of turbulent energy (W/kg)"
    E,
    /// "turbulent viscosity (m2/s)"
    D,
    /// "flowrate along x axis (m2/s)"
    I,
    /// "flowrate along y axis (m2/s)"
    J,
    /// "scalar velocity (m/s)"
    M,
    /// "wind along x axis (m/s)"
    X,
    /// "wind along y axis (m/s)"
    Y,
    /// "air pressure (Pa)"
    P,
    /// "friction coefficient"
    W,
    /// "drift along x (m)"
    A,
    /// "drift along y (m)"
    G,
    /// "Courant number"
    L,
    /// "supplementary variable N"
    N,
    /// "supplementary variable O"
    O,
    /// "supplementary variable R"
    R,
    /// "supplementary variable Z"
    Z,
    /// "maximum elevation (m)"
    Maxz,
    /// "time of maximum elevation (s)"
    Tmxz,
    /// "maximum velocity (m/s)"
    Maxv,
    /// "time of maximum velocity (s)"
    Tmxv,
    /// "friction velocity (m/s)"
    Us,
    /// "gradient 1, etc."
    G1,
    /// "TAU_S"
    TauS,
    /// "1/R (1/m)"
    InverseOfR,
    /// "OMEGA"
    Omega,
    /// "distance to the closest wall (m)"
    Wdist,
    /// "reference level for Nestor (m)"
    Zrl,
}

impl<'a> TryFrom<&'a str> for VariablesForGraphicPrintouts {
    type Error = ConfigImportErrors;
    fn try_from(value: &'a str) -> Result<Self, Self::Error> {
        match value {
            "U" => Ok(VariablesForGraphicPrintouts::U),
            "V" => Ok(VariablesForGraphicPrintouts::V),
            "C" => Ok(VariablesForGraphicPrintouts::C),
            "H" => Ok(VariablesForGraphicPrintouts::H),
            "S" => Ok(VariablesForGraphicPrintouts::S),
            "B" => Ok(VariablesForGraphicPrintouts::B),
            "F" => Ok(VariablesForGraphicPrintouts::F),
            "Q" => Ok(VariablesForGraphicPrintouts::Q),
            "Ti" => Ok(VariablesForGraphicPrintouts::Ti),
            "T*" => Ok(VariablesForGraphicPrintouts::T),
            "T1*" => Ok(VariablesForGraphicPrintouts::T1),
            "K" => Ok(VariablesForGraphicPrintouts::K),
            "E" => Ok(VariablesForGraphicPrintouts::E),
            "D" => Ok(VariablesForGraphicPrintouts::D),
            "I" => Ok(VariablesForGraphicPrintouts::I),
            "J" => Ok(VariablesForGraphicPrintouts::J),
            "M" => Ok(VariablesForGraphicPrintouts::M),
            "X" => Ok(VariablesForGraphicPrintouts::X),
            "Y" => Ok(VariablesForGraphicPrintouts::Y),
            "P" => Ok(VariablesForGraphicPrintouts::P),
            "W" => Ok(VariablesForGraphicPrintouts::W),
            "A" => Ok(VariablesForGraphicPrintouts::A),
            "G" => Ok(VariablesForGraphicPrintouts::G),
            "L" => Ok(VariablesForGraphicPrintouts::L),
            "N" => Ok(VariablesForGraphicPrintouts::N),
            "O" => Ok(VariablesForGraphicPrintouts::O),
            "R" => Ok(VariablesForGraphicPrintouts::R),
            "Z" => Ok(VariablesForGraphicPrintouts::Z),
            "MAXZ" => Ok(VariablesForGraphicPrintouts::Maxz),
            "TMXZ" => Ok(VariablesForGraphicPrintouts::Tmxz),
            "MAXV" => Ok(VariablesForGraphicPrintouts::Maxv),
            "TMXV" => Ok(VariablesForGraphicPrintouts::Tmxv),
            "US" => Ok(VariablesForGraphicPrintouts::Us),
            "G1" => Ok(VariablesForGraphicPrintouts::G1),
            "TAU_S" => Ok(VariablesForGraphicPrintouts::TauS),
            "1/R" => Ok(VariablesForGraphicPrintouts::InverseOfR),
            "OMEGA" => Ok(VariablesForGraphicPrintouts::Omega),
            "WDIST" => Ok(VariablesForGraphicPrintouts::Wdist),
            "ZRL" => Ok(VariablesForGraphicPrintouts::Zrl),
            _ => Err(ConfigImportErrors::UnsupportedValue {
                value: ConfigValue::from(value.to_string()),
            }),
        }
    }
}
impl TryFrom<String> for VariablesForGraphicPrintouts {
    type Error = ConfigImportErrors;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        VariablesForGraphicPrintouts::try_from(value.as_str())
    }
}
impl TryFrom<&ConfigValue> for VariablesForGraphicPrintouts {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::String(value) => VariablesForGraphicPrintouts::try_from(value.as_str()),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "String".into(),
            }),
        }
    }
}

impl TryFrom<&ConfigValue> for Vec<VariablesForGraphicPrintouts> {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::StringCollection(values) => values
                .iter()
                .map(|value| VariablesForGraphicPrintouts::try_from(value.as_str()))
                .collect(),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "StringCollection".into(),
            }),
        }
    }
}
