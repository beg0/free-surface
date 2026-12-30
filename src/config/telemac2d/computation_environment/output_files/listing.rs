//! # Config entries for section Telemac2d / computation_environment / output_files / listing
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

#[derive(Debug)]
pub struct Listing {
    pub information_about_solver: bool,
    pub list_of_points: i64,
    pub listing_for_printout_period: i64,
    pub listing_printout: bool,
    pub listing_printout_period: i64,
    pub mass_balance: bool,
    pub names_of_points: String,
    pub number_of_first_time_step_for_listing_printouts: i64,
    pub variables_to_be_printed: VariablesToBePrinted,
}

impl Listing {
    /// Create a Listing from a [casfile]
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
    /// let cfg = Listing::try_from_config(casfile).unwrap();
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
        let information_about_solver_key = String::from("INFORMATION ABOUT SOLVER");
        let information_about_solver = if let Some(information_about_solver_config) =
            config.get(&information_about_solver_key)
        {
            bool::try_from(information_about_solver_config)?
        } else {
            true
        };
        let list_of_points_key = String::from("LIST OF POINTS");
        let list_of_points = if let Some(list_of_points_config) = config.get(&list_of_points_key) {
            i64::try_from(list_of_points_config)?
        } else {
            return Err(ConfigImportErrors::MissingValue {
                key: list_of_points_key,
            });
        };
        let listing_for_printout_period_key = String::from("LISTING FOR PRINTOUT PERIOD");
        let listing_for_printout_period = if let Some(listing_for_printout_period_config) =
            config.get(&listing_for_printout_period_key)
        {
            i64::try_from(listing_for_printout_period_config)?
        } else {
            1_i64
        };
        let listing_printout_key = String::from("LISTING PRINTOUT");
        let listing_printout =
            if let Some(listing_printout_config) = config.get(&listing_printout_key) {
                bool::try_from(listing_printout_config)?
            } else {
                true
            };
        let listing_printout_period_key = String::from("LISTING PRINTOUT PERIOD");
        let listing_printout_period = if let Some(listing_printout_period_config) =
            config.get(&listing_printout_period_key)
        {
            i64::try_from(listing_printout_period_config)?
        } else {
            1_i64
        };
        let mass_balance_key = String::from("MASS-BALANCE");
        let mass_balance = if let Some(mass_balance_config) = config.get(&mass_balance_key) {
            bool::try_from(mass_balance_config)?
        } else {
            false
        };
        let names_of_points_key = String::from("NAMES OF POINTS");
        let names_of_points = if let Some(names_of_points_config) = config.get(&names_of_points_key)
        {
            String::try_from(names_of_points_config)?
        } else {
            return Err(ConfigImportErrors::MissingValue {
                key: names_of_points_key,
            });
        };
        let number_of_first_time_step_for_listing_printouts_key =
            String::from("NUMBER OF FIRST TIME STEP FOR LISTING PRINTOUTS");
        let number_of_first_time_step_for_listing_printouts =
            if let Some(number_of_first_time_step_for_listing_printouts_config) =
                config.get(&number_of_first_time_step_for_listing_printouts_key)
            {
                i64::try_from(number_of_first_time_step_for_listing_printouts_config)?
            } else {
                0_i64
            };
        let variables_to_be_printed_key = String::from("VARIABLES TO BE PRINTED");
        let variables_to_be_printed = if let Some(variables_to_be_printed_config) =
            config.get(&variables_to_be_printed_key)
        {
            VariablesToBePrinted::try_from(variables_to_be_printed_config)?
        } else {
            VariablesToBePrinted::try_from(" ")?
        };

        Ok(Self {
            information_about_solver,
            list_of_points,
            listing_for_printout_period,
            listing_printout,
            listing_printout_period,
            mass_balance,
            names_of_points,
            number_of_first_time_step_for_listing_printouts,
            variables_to_be_printed,
        })
    }
}
#[derive(Debug)]
pub enum VariablesToBePrinted {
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
    /// "tracer 1, etc."
    Tn,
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

impl<'a> TryFrom<&'a str> for VariablesToBePrinted {
    type Error = ConfigImportErrors;
    fn try_from(value: &'a str) -> Result<Self, Self::Error> {
        match value {
            "U" => Ok(VariablesToBePrinted::U),
            "V" => Ok(VariablesToBePrinted::V),
            "C" => Ok(VariablesToBePrinted::C),
            "H" => Ok(VariablesToBePrinted::H),
            "S" => Ok(VariablesToBePrinted::S),
            "B" => Ok(VariablesToBePrinted::B),
            "F" => Ok(VariablesToBePrinted::F),
            "Q" => Ok(VariablesToBePrinted::Q),
            "Tn" => Ok(VariablesToBePrinted::Tn),
            "K" => Ok(VariablesToBePrinted::K),
            "E" => Ok(VariablesToBePrinted::E),
            "D" => Ok(VariablesToBePrinted::D),
            "I" => Ok(VariablesToBePrinted::I),
            "J" => Ok(VariablesToBePrinted::J),
            "M" => Ok(VariablesToBePrinted::M),
            "X" => Ok(VariablesToBePrinted::X),
            "Y" => Ok(VariablesToBePrinted::Y),
            "P" => Ok(VariablesToBePrinted::P),
            "W" => Ok(VariablesToBePrinted::W),
            "A" => Ok(VariablesToBePrinted::A),
            "G" => Ok(VariablesToBePrinted::G),
            "L" => Ok(VariablesToBePrinted::L),
            "N" => Ok(VariablesToBePrinted::N),
            "O" => Ok(VariablesToBePrinted::O),
            "R" => Ok(VariablesToBePrinted::R),
            "Z" => Ok(VariablesToBePrinted::Z),
            "MAXZ" => Ok(VariablesToBePrinted::Maxz),
            "TMXZ" => Ok(VariablesToBePrinted::Tmxz),
            "MAXV" => Ok(VariablesToBePrinted::Maxv),
            "TMXV" => Ok(VariablesToBePrinted::Tmxv),
            "US" => Ok(VariablesToBePrinted::Us),
            "G1" => Ok(VariablesToBePrinted::G1),
            "TAU_S" => Ok(VariablesToBePrinted::TauS),
            "1/R" => Ok(VariablesToBePrinted::InverseOfR),
            "OMEGA" => Ok(VariablesToBePrinted::Omega),
            "WDIST" => Ok(VariablesToBePrinted::Wdist),
            "ZRL" => Ok(VariablesToBePrinted::Zrl),
            _ => Err(ConfigImportErrors::UnsupportedValue {
                value: ConfigValue::from(value.to_string()),
            }),
        }
    }
}
impl TryFrom<String> for VariablesToBePrinted {
    type Error = ConfigImportErrors;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        VariablesToBePrinted::try_from(value.as_str())
    }
}
impl TryFrom<&ConfigValue> for VariablesToBePrinted {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::String(value) => VariablesToBePrinted::try_from(value.as_str()),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "String".into(),
            }),
        }
    }
}

impl TryFrom<&ConfigValue> for Vec<VariablesToBePrinted> {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::StringCollection(values) => values
                .iter()
                .map(|value| VariablesToBePrinted::try_from(value.as_str()))
                .collect(),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "StringCollection".into(),
            }),
        }
    }
}
