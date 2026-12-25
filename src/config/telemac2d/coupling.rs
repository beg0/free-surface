//! # Config entries for section Telemac2d / coupling
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

pub mod delwaq;
pub mod gaia;
pub mod khione;
pub mod nestor_info;
pub mod sisyphe;
pub mod tomawac;
pub mod waqtel;
use delwaq::Delwaq;
use gaia::Gaia;
use khione::Khione;
use nestor_info::NestorInfo;
use sisyphe::Sisyphe;
use tomawac::Tomawac;
use waqtel::Waqtel;

pub struct Coupling {
    pub coupling_with: CouplingWith,
    pub delwaq: Delwaq,
    pub gaia: Gaia,
    pub khione: Khione,
    pub names_of_clandestine_variables: String,
    pub nestor_info: NestorInfo,
    pub sisyphe: Sisyphe,
    pub tomawac: Tomawac,
    pub waqtel: Waqtel,
}

impl Coupling {
    /// Create a Coupling from a [casfile]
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
    /// let cfg = Coupling::try_from_config(casfile).unwrap();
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
        let coupling_with_key = String::from("COUPLING WITH");
        let coupling_with_config =
            config
                .get(&coupling_with_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: coupling_with_key,
                })?;
        let coupling_with = CouplingWith::try_from(coupling_with_config)?;
        let delwaq = Delwaq::try_from_config(config)?;
        let gaia = Gaia::try_from_config(config)?;
        let khione = Khione::try_from_config(config)?;
        let names_of_clandestine_variables_key = String::from("NAMES OF CLANDESTINE VARIABLES");
        let names_of_clandestine_variables_config = config
            .get(&names_of_clandestine_variables_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: names_of_clandestine_variables_key,
            })?;
        let names_of_clandestine_variables =
            String::try_from(names_of_clandestine_variables_config)?;
        let nestor_info = NestorInfo::try_from_config(config)?;
        let sisyphe = Sisyphe::try_from_config(config)?;
        let tomawac = Tomawac::try_from_config(config)?;
        let waqtel = Waqtel::try_from_config(config)?;

        Ok(Self {
            coupling_with,
            delwaq,
            gaia,
            khione,
            names_of_clandestine_variables,
            nestor_info,
            sisyphe,
            tomawac,
            waqtel,
        })
    }
}
pub enum CouplingWith {
    Sisyphe,
    Tomawac,
    Tomawac2,
    Waqtel,
    Khione,
    Gaia,
    Delwaq,
    None,
}

impl TryFrom<&ConfigValue> for CouplingWith {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::String(value) => match value.as_str() {
                "SISYPHE" => Ok(CouplingWith::Sisyphe),
                "TOMAWAC" => Ok(CouplingWith::Tomawac),
                "TOMAWAC2" => Ok(CouplingWith::Tomawac2),
                "WAQTEL" => Ok(CouplingWith::Waqtel),
                "KHIONE" => Ok(CouplingWith::Khione),
                "GAIA" => Ok(CouplingWith::Gaia),
                "DELWAQ" => Ok(CouplingWith::Delwaq),
                "" => Ok(CouplingWith::None),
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
