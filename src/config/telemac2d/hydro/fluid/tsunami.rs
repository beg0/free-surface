//! # Config entries for section Telemac2d / hydro / fluid / tsunami
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

#[derive(Debug)]
pub struct Tsunami {
    pub option_for_tsunami_generation: OptionForTsunamiGeneration,
    pub physical_characteristics_of_the_tsunami: Vec<f64>,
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
        let option_for_tsunami_generation = if let Some(option_for_tsunami_generation_config) =
            config.get(&option_for_tsunami_generation_key)
        {
            OptionForTsunamiGeneration::try_from(option_for_tsunami_generation_config)?
        } else {
            OptionForTsunamiGeneration::try_from(0)?
        };
        let physical_characteristics_of_the_tsunami_key =
            String::from("PHYSICAL CHARACTERISTICS OF THE TSUNAMI");
        let physical_characteristics_of_the_tsunami =
            if let Some(physical_characteristics_of_the_tsunami_config) =
                config.get(&physical_characteristics_of_the_tsunami_key)
            {
                Vec::<f64>::try_from(physical_characteristics_of_the_tsunami_config)?
            } else {
                vec![
                    100.0, 210000.0, 75000.0, 13.6, 81.0, 41.0, 110.0, 0.0, 0.0, 3.0,
                ]
            };

        Ok(Self {
            option_for_tsunami_generation,
            physical_characteristics_of_the_tsunami,
        })
    }
}
#[derive(Debug)]
pub enum OptionForTsunamiGeneration {
    /// "No Tsunami"
    NoTsunami = 0,
    /// "Tsunami generated on the basis of the Okada model 1992"
    TsunamiGeneratedOnTheBasisOfTheOkadaModel1992 = 1,
}

impl TryFrom<i64> for OptionForTsunamiGeneration {
    type Error = ConfigImportErrors;
    fn try_from(value: i64) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(OptionForTsunamiGeneration::NoTsunami),
            1 => Ok(OptionForTsunamiGeneration::TsunamiGeneratedOnTheBasisOfTheOkadaModel1992),
            _ => Err(ConfigImportErrors::UnsupportedValue {
                value: ConfigValue::from(value),
            }),
        }
    }
}
impl TryFrom<&ConfigValue> for OptionForTsunamiGeneration {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => OptionForTsunamiGeneration::try_from(*value),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "Integer".into(),
            }),
        }
    }
}

impl TryFrom<&ConfigValue> for Vec<OptionForTsunamiGeneration> {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::IntegerCollection(values) => values
                .iter()
                .map(|value| OptionForTsunamiGeneration::try_from(*value))
                .collect(),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "IntegerCollection".into(),
            }),
        }
    }
}
