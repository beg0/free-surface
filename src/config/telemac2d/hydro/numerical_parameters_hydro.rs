//! # Config entries for section Telemac2d / hydro / numerical_parameters_hydro
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

#[derive(Debug)]
pub struct NumericalParametersHydro {
    pub equations: Equations,
    pub finite_volume_scheme: FiniteVolumeScheme,
    pub treatment_of_the_linear_system: TreatmentOfTheLinearSystem,
}

impl NumericalParametersHydro {
    /// Create a NumericalParametersHydro from a [casfile]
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
    /// let cfg = NumericalParametersHydro::try_from_config(casfile).unwrap();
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
        let equations_key = String::from("EQUATIONS");
        let equations = if let Some(equations_config) = config.get(&equations_key) {
            Equations::try_from(equations_config)?
        } else {
            Equations::try_from("SAINT-VENANT FE")?
        };
        let finite_volume_scheme_key = String::from("FINITE VOLUME SCHEME");
        let finite_volume_scheme =
            if let Some(finite_volume_scheme_config) = config.get(&finite_volume_scheme_key) {
                FiniteVolumeScheme::try_from(finite_volume_scheme_config)?
            } else {
                FiniteVolumeScheme::try_from(1)?
            };
        let treatment_of_the_linear_system_key = String::from("TREATMENT OF THE LINEAR SYSTEM");
        let treatment_of_the_linear_system = if let Some(treatment_of_the_linear_system_config) =
            config.get(&treatment_of_the_linear_system_key)
        {
            TreatmentOfTheLinearSystem::try_from(treatment_of_the_linear_system_config)?
        } else {
            TreatmentOfTheLinearSystem::try_from(2)?
        };

        Ok(Self {
            equations,
            finite_volume_scheme,
            treatment_of_the_linear_system,
        })
    }
}
#[derive(Debug)]
pub enum Equations {
    SaintVenantFe,
    SaintVenantFv,
    Boussinesq,
}

impl<'a> TryFrom<&'a str> for Equations {
    type Error = ConfigImportErrors;
    fn try_from(value: &'a str) -> Result<Self, Self::Error> {
        match value {
            "SAINT-VENANT FE" => Ok(Equations::SaintVenantFe),
            "SAINT-VENANT FV" => Ok(Equations::SaintVenantFv),
            "BOUSSINESQ" => Ok(Equations::Boussinesq),
            _ => Err(ConfigImportErrors::UnsupportedValue {
                value: ConfigValue::from(value.to_string()),
            }),
        }
    }
}
impl TryFrom<String> for Equations {
    type Error = ConfigImportErrors;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        Equations::try_from(value.as_str())
    }
}
impl TryFrom<&ConfigValue> for Equations {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::String(value) => Equations::try_from(value.as_str()),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "String".into(),
            }),
        }
    }
}

impl TryFrom<&ConfigValue> for Vec<Equations> {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::StringCollection(values) => values
                .iter()
                .map(|value| Equations::try_from(value.as_str()))
                .collect(),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "StringCollection".into(),
            }),
        }
    }
}

#[derive(Debug)]
pub enum FiniteVolumeScheme {
    /// "Roe scheme"
    RoeScheme = 0,
    /// "kinetic"
    Kinetic = 1,
    /// "Zokagoa scheme"
    ZokagoaScheme = 3,
    /// "Tchamen scheme"
    TchamenScheme = 4,
    /// "HLLC scheme"
    HllcScheme = 5,
    /// "WAF scheme"
    WafScheme = 6,
}

impl TryFrom<i64> for FiniteVolumeScheme {
    type Error = ConfigImportErrors;
    fn try_from(value: i64) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(FiniteVolumeScheme::RoeScheme),
            1 => Ok(FiniteVolumeScheme::Kinetic),
            3 => Ok(FiniteVolumeScheme::ZokagoaScheme),
            4 => Ok(FiniteVolumeScheme::TchamenScheme),
            5 => Ok(FiniteVolumeScheme::HllcScheme),
            6 => Ok(FiniteVolumeScheme::WafScheme),
            _ => Err(ConfigImportErrors::UnsupportedValue {
                value: ConfigValue::from(value),
            }),
        }
    }
}
impl TryFrom<&ConfigValue> for FiniteVolumeScheme {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => FiniteVolumeScheme::try_from(*value),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "Integer".into(),
            }),
        }
    }
}

impl TryFrom<&ConfigValue> for Vec<FiniteVolumeScheme> {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::IntegerCollection(values) => values
                .iter()
                .map(|value| FiniteVolumeScheme::try_from(*value))
                .collect(),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "IntegerCollection".into(),
            }),
        }
    }
}

#[derive(Debug)]
pub enum TreatmentOfTheLinearSystem {
    /// "Coupled"
    Coupled = 1,
    /// "Wave equation"
    WaveEquation = 2,
}

impl TryFrom<i64> for TreatmentOfTheLinearSystem {
    type Error = ConfigImportErrors;
    fn try_from(value: i64) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(TreatmentOfTheLinearSystem::Coupled),
            2 => Ok(TreatmentOfTheLinearSystem::WaveEquation),
            _ => Err(ConfigImportErrors::UnsupportedValue {
                value: ConfigValue::from(value),
            }),
        }
    }
}
impl TryFrom<&ConfigValue> for TreatmentOfTheLinearSystem {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => TreatmentOfTheLinearSystem::try_from(*value),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "Integer".into(),
            }),
        }
    }
}

impl TryFrom<&ConfigValue> for Vec<TreatmentOfTheLinearSystem> {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::IntegerCollection(values) => values
                .iter()
                .map(|value| TreatmentOfTheLinearSystem::try_from(*value))
                .collect(),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "IntegerCollection".into(),
            }),
        }
    }
}
