//! # Config entries for section Telemac2d / hydro / fluid / tsunami
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

pub struct Tsunami {
    pub option_for_tsunami_generation: OptionForTsunamiGeneration,
    pub physical_characteristics_of_the_tsunami: f64,
}

impl Tsunami {
    /// Create a Tsunami from a [casfile]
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
    /// let cfg = Tsunami::try_from_config(casfile).unwrap();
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
        let option_for_tsunami_generation_key = String::from("OPTION FOR TSUNAMI GENERATION");
        let option_for_tsunami_generation_config = config
            .get(&option_for_tsunami_generation_key)
            .ok_or(ConfigImportErrors::MissingValue {
            key: option_for_tsunami_generation_key,
        })?;
        let option_for_tsunami_generation =
            OptionForTsunamiGeneration::try_from(option_for_tsunami_generation_config)?;
        let physical_characteristics_of_the_tsunami_key =
            String::from("PHYSICAL CHARACTERISTICS OF THE TSUNAMI");
        let physical_characteristics_of_the_tsunami_config = config
            .get(&physical_characteristics_of_the_tsunami_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: physical_characteristics_of_the_tsunami_key,
            })?;
        let physical_characteristics_of_the_tsunami =
            f64::try_from(physical_characteristics_of_the_tsunami_config)?;

        Ok(Self {
            option_for_tsunami_generation,
            physical_characteristics_of_the_tsunami,
        })
    }
}
pub enum OptionForTsunamiGeneration {
    /// "No Tsunami"
    NoTsunami = 0,
    /// "Tsunami generated on the basis of the Okada model 1992"
    TsunamiGeneratedOnTheBasisOfTheOkadaModel1992 = 1,
}

impl TryFrom<&ConfigValue> for OptionForTsunamiGeneration {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => match value {
                0 => Ok(OptionForTsunamiGeneration::NoTsunami),
                1 => Ok(OptionForTsunamiGeneration::TsunamiGeneratedOnTheBasisOfTheOkadaModel1992),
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
