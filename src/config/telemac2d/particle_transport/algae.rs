//! # Config entries for section Telemac2d / particle_transport / algae
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

#[derive(Debug)]
pub struct Algae {
    pub algae_release_type: Vec<AlgaeReleaseType>,
    pub algae_transport_model: bool,
    pub algae_type: Vec<AlgaeType>,
    pub density_of_algae: Vec<f64>,
    pub diameter_of_algae: Vec<f64>,
    pub duration_before_algae_release: Vec<f64>,
    pub number_of_algae_classes: i64,
    pub rate_of_degradation_for_algae: Vec<f64>,
    pub thickness_of_algae: Vec<f64>,
    pub wave_orbital_velocity_threshold_for_algae_1: Vec<f64>,
    pub wave_orbital_velocity_threshold_for_algae_2: Vec<f64>,
}

impl Algae {
    /// Create a Algae from a [casfile]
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
    /// let cfg = Algae::try_from_config(casfile).unwrap();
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
        let algae_release_type_key = String::from("ALGAE RELEASE TYPE");
        let algae_release_type =
            if let Some(algae_release_type_config) = config.get(&algae_release_type_key) {
                Vec::<AlgaeReleaseType>::try_from(algae_release_type_config)?
            } else {
                let ret: Vec<AlgaeReleaseType> = ([1, 1] as [i64; 2])
                    .iter()
                    .map(|value| AlgaeReleaseType::try_from(*value))
                    .collect::<Result<Vec<AlgaeReleaseType>, ConfigImportErrors>>()?;
                ret
            };
        let algae_transport_model_key = String::from("ALGAE TRANSPORT MODEL");
        let algae_transport_model =
            if let Some(algae_transport_model_config) = config.get(&algae_transport_model_key) {
                bool::try_from(algae_transport_model_config)?
            } else {
                false
            };
        let algae_type_key = String::from("ALGAE TYPE");
        let algae_type = if let Some(algae_type_config) = config.get(&algae_type_key) {
            Vec::<AlgaeType>::try_from(algae_type_config)?
        } else {
            let ret: Vec<AlgaeType> = ([1, 1] as [i64; 2])
                .iter()
                .map(|value| AlgaeType::try_from(*value))
                .collect::<Result<Vec<AlgaeType>, ConfigImportErrors>>()?;
            ret
        };
        let density_of_algae_key = String::from("DENSITY OF ALGAE");
        let density_of_algae =
            if let Some(density_of_algae_config) = config.get(&density_of_algae_key) {
                Vec::<f64>::try_from(density_of_algae_config)?
            } else {
                vec![1050.0, 1050.0]
            };
        let diameter_of_algae_key = String::from("DIAMETER OF ALGAE");
        let diameter_of_algae =
            if let Some(diameter_of_algae_config) = config.get(&diameter_of_algae_key) {
                Vec::<f64>::try_from(diameter_of_algae_config)?
            } else {
                vec![0.1, 0.1]
            };
        let duration_before_algae_release_key = String::from("DURATION BEFORE ALGAE RELEASE");
        let duration_before_algae_release = if let Some(duration_before_algae_release_config) =
            config.get(&duration_before_algae_release_key)
        {
            Vec::<f64>::try_from(duration_before_algae_release_config)?
        } else {
            vec![0.0, 0.0]
        };
        let number_of_algae_classes_key = String::from("NUMBER OF ALGAE CLASSES");
        let number_of_algae_classes = if let Some(number_of_algae_classes_config) =
            config.get(&number_of_algae_classes_key)
        {
            i64::try_from(number_of_algae_classes_config)?
        } else {
            0_i64
        };
        let rate_of_degradation_for_algae_key = String::from("RATE OF DEGRADATION FOR ALGAE");
        let rate_of_degradation_for_algae = if let Some(rate_of_degradation_for_algae_config) =
            config.get(&rate_of_degradation_for_algae_key)
        {
            Vec::<f64>::try_from(rate_of_degradation_for_algae_config)?
        } else {
            vec![0.0, 0.0]
        };
        let thickness_of_algae_key = String::from("THICKNESS OF ALGAE");
        let thickness_of_algae =
            if let Some(thickness_of_algae_config) = config.get(&thickness_of_algae_key) {
                Vec::<f64>::try_from(thickness_of_algae_config)?
            } else {
                vec![0.01, 0.01]
            };
        let wave_orbital_velocity_threshold_for_algae_1_key =
            String::from("WAVE ORBITAL VELOCITY THRESHOLD FOR ALGAE 1");
        let wave_orbital_velocity_threshold_for_algae_1 =
            if let Some(wave_orbital_velocity_threshold_for_algae_1_config) =
                config.get(&wave_orbital_velocity_threshold_for_algae_1_key)
            {
                Vec::<f64>::try_from(wave_orbital_velocity_threshold_for_algae_1_config)?
            } else {
                vec![2.0, 2.0]
            };
        let wave_orbital_velocity_threshold_for_algae_2_key =
            String::from("WAVE ORBITAL VELOCITY THRESHOLD FOR ALGAE 2");
        let wave_orbital_velocity_threshold_for_algae_2 =
            if let Some(wave_orbital_velocity_threshold_for_algae_2_config) =
                config.get(&wave_orbital_velocity_threshold_for_algae_2_key)
            {
                Vec::<f64>::try_from(wave_orbital_velocity_threshold_for_algae_2_config)?
            } else {
                vec![0.0, 0.0]
            };

        Ok(Self {
            algae_release_type,
            algae_transport_model,
            algae_type,
            density_of_algae,
            diameter_of_algae,
            duration_before_algae_release,
            number_of_algae_classes,
            rate_of_degradation_for_algae,
            thickness_of_algae,
            wave_orbital_velocity_threshold_for_algae_1,
            wave_orbital_velocity_threshold_for_algae_2,
        })
    }
}
#[derive(Debug)]
pub enum AlgaeReleaseType {
    /// "TIMED"
    Timed = 1,
    /// "DISLODGEMENT"
    Dislodgement = 2,
}

impl TryFrom<i64> for AlgaeReleaseType {
    type Error = ConfigImportErrors;
    fn try_from(value: i64) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(AlgaeReleaseType::Timed),
            2 => Ok(AlgaeReleaseType::Dislodgement),
            _ => Err(ConfigImportErrors::UnsupportedValue {
                value: ConfigValue::from(value),
            }),
        }
    }
}
impl TryFrom<&ConfigValue> for AlgaeReleaseType {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => AlgaeReleaseType::try_from(*value),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "Integer".into(),
            }),
        }
    }
}

impl TryFrom<&ConfigValue> for Vec<AlgaeReleaseType> {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::IntegerCollection(values) => values
                .iter()
                .map(|value| AlgaeReleaseType::try_from(*value))
                .collect(),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "IntegerCollection".into(),
            }),
        }
    }
}

#[derive(Debug)]
pub enum AlgaeType {
    /// "SPHERE"
    Sphere = 1,
    /// "IRIDAEA FLACCIDA (CLOSE TO ULVA)"
    IridaeaFlaccidaCloseToUlva = 2,
    /// "PELVETIOPSIS LIMITATA"
    PelvetiopsisLimitata = 3,
    /// "GIGARTINA LEPTORHYNCHOS"
    GigartinaLeptorhynchos = 4,
}

impl TryFrom<i64> for AlgaeType {
    type Error = ConfigImportErrors;
    fn try_from(value: i64) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(AlgaeType::Sphere),
            2 => Ok(AlgaeType::IridaeaFlaccidaCloseToUlva),
            3 => Ok(AlgaeType::PelvetiopsisLimitata),
            4 => Ok(AlgaeType::GigartinaLeptorhynchos),
            _ => Err(ConfigImportErrors::UnsupportedValue {
                value: ConfigValue::from(value),
            }),
        }
    }
}
impl TryFrom<&ConfigValue> for AlgaeType {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => AlgaeType::try_from(*value),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "Integer".into(),
            }),
        }
    }
}

impl TryFrom<&ConfigValue> for Vec<AlgaeType> {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::IntegerCollection(values) => values
                .iter()
                .map(|value| AlgaeType::try_from(*value))
                .collect(),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "IntegerCollection".into(),
            }),
        }
    }
}
