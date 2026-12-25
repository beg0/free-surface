//! # Config entries for section Telemac2d / hydro / numerical_parameters_hydro
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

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
        let equations_config = config
            .get(&equations_key)
            .ok_or(ConfigImportErrors::MissingValue { key: equations_key })?;
        let equations = Equations::try_from(equations_config)?;
        let finite_volume_scheme_key = String::from("FINITE VOLUME SCHEME");
        let finite_volume_scheme_config =
            config
                .get(&finite_volume_scheme_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: finite_volume_scheme_key,
                })?;
        let finite_volume_scheme = FiniteVolumeScheme::try_from(finite_volume_scheme_config)?;
        let treatment_of_the_linear_system_key = String::from("TREATMENT OF THE LINEAR SYSTEM");
        let treatment_of_the_linear_system_config = config
            .get(&treatment_of_the_linear_system_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: treatment_of_the_linear_system_key,
            })?;
        let treatment_of_the_linear_system =
            TreatmentOfTheLinearSystem::try_from(treatment_of_the_linear_system_config)?;

        Ok(Self {
            equations,
            finite_volume_scheme,
            treatment_of_the_linear_system,
        })
    }
}
pub enum Equations {
    SaintVenantFe,
    SaintVenantFv,
    Boussinesq,
}

impl TryFrom<&ConfigValue> for Equations {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::String(value) => match value.as_str() {
                "SAINT-VENANT FE" => Ok(Equations::SaintVenantFe),
                "SAINT-VENANT FV" => Ok(Equations::SaintVenantFv),
                "BOUSSINESQ" => Ok(Equations::Boussinesq),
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

impl TryFrom<&ConfigValue> for FiniteVolumeScheme {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => match value {
                0 => Ok(FiniteVolumeScheme::RoeScheme),
                1 => Ok(FiniteVolumeScheme::Kinetic),
                3 => Ok(FiniteVolumeScheme::ZokagoaScheme),
                4 => Ok(FiniteVolumeScheme::TchamenScheme),
                5 => Ok(FiniteVolumeScheme::HllcScheme),
                6 => Ok(FiniteVolumeScheme::WafScheme),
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

pub enum TreatmentOfTheLinearSystem {
    /// "Coupled"
    Coupled = 1,
    /// "Wave equation"
    WaveEquation = 2,
}

impl TryFrom<&ConfigValue> for TreatmentOfTheLinearSystem {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => match value {
                1 => Ok(TreatmentOfTheLinearSystem::Coupled),
                2 => Ok(TreatmentOfTheLinearSystem::WaveEquation),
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
