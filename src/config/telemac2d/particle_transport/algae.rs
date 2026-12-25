//! # Config entries for section Telemac2d / particle_transport / algae
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

pub struct Algae {
    pub algae_release_type: AlgaeReleaseType,
    pub algae_transport_model: bool,
    pub algae_type: AlgaeType,
    pub density_of_algae: f64,
    pub diameter_of_algae: f64,
    pub duration_before_algae_release: f64,
    pub number_of_algae_classes: i64,
    pub rate_of_degradation_for_algae: f64,
    pub thickness_of_algae: f64,
    pub wave_orbital_velocity_threshold_for_algae_1: f64,
    pub wave_orbital_velocity_threshold_for_algae_2: f64,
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
        let algae_release_type_config =
            config
                .get(&algae_release_type_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: algae_release_type_key,
                })?;
        let algae_release_type = AlgaeReleaseType::try_from(algae_release_type_config)?;
        let algae_transport_model_key = String::from("ALGAE TRANSPORT MODEL");
        let algae_transport_model_config =
            config
                .get(&algae_transport_model_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: algae_transport_model_key,
                })?;
        let algae_transport_model = bool::try_from(algae_transport_model_config)?;
        let algae_type_key = String::from("ALGAE TYPE");
        let algae_type_config =
            config
                .get(&algae_type_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: algae_type_key,
                })?;
        let algae_type = AlgaeType::try_from(algae_type_config)?;
        let density_of_algae_key = String::from("DENSITY OF ALGAE");
        let density_of_algae_config =
            config
                .get(&density_of_algae_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: density_of_algae_key,
                })?;
        let density_of_algae = f64::try_from(density_of_algae_config)?;
        let diameter_of_algae_key = String::from("DIAMETER OF ALGAE");
        let diameter_of_algae_config =
            config
                .get(&diameter_of_algae_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: diameter_of_algae_key,
                })?;
        let diameter_of_algae = f64::try_from(diameter_of_algae_config)?;
        let duration_before_algae_release_key = String::from("DURATION BEFORE ALGAE RELEASE");
        let duration_before_algae_release_config = config
            .get(&duration_before_algae_release_key)
            .ok_or(ConfigImportErrors::MissingValue {
            key: duration_before_algae_release_key,
        })?;
        let duration_before_algae_release = f64::try_from(duration_before_algae_release_config)?;
        let number_of_algae_classes_key = String::from("NUMBER OF ALGAE CLASSES");
        let number_of_algae_classes_config =
            config
                .get(&number_of_algae_classes_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: number_of_algae_classes_key,
                })?;
        let number_of_algae_classes = i64::try_from(number_of_algae_classes_config)?;
        let rate_of_degradation_for_algae_key = String::from("RATE OF DEGRADATION FOR ALGAE");
        let rate_of_degradation_for_algae_config = config
            .get(&rate_of_degradation_for_algae_key)
            .ok_or(ConfigImportErrors::MissingValue {
            key: rate_of_degradation_for_algae_key,
        })?;
        let rate_of_degradation_for_algae = f64::try_from(rate_of_degradation_for_algae_config)?;
        let thickness_of_algae_key = String::from("THICKNESS OF ALGAE");
        let thickness_of_algae_config =
            config
                .get(&thickness_of_algae_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: thickness_of_algae_key,
                })?;
        let thickness_of_algae = f64::try_from(thickness_of_algae_config)?;
        let wave_orbital_velocity_threshold_for_algae_1_key =
            String::from("WAVE ORBITAL VELOCITY THRESHOLD FOR ALGAE 1");
        let wave_orbital_velocity_threshold_for_algae_1_config = config
            .get(&wave_orbital_velocity_threshold_for_algae_1_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: wave_orbital_velocity_threshold_for_algae_1_key,
            })?;
        let wave_orbital_velocity_threshold_for_algae_1 =
            f64::try_from(wave_orbital_velocity_threshold_for_algae_1_config)?;
        let wave_orbital_velocity_threshold_for_algae_2_key =
            String::from("WAVE ORBITAL VELOCITY THRESHOLD FOR ALGAE 2");
        let wave_orbital_velocity_threshold_for_algae_2_config = config
            .get(&wave_orbital_velocity_threshold_for_algae_2_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: wave_orbital_velocity_threshold_for_algae_2_key,
            })?;
        let wave_orbital_velocity_threshold_for_algae_2 =
            f64::try_from(wave_orbital_velocity_threshold_for_algae_2_config)?;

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
pub enum AlgaeReleaseType {
    /// "TIMED"
    Timed = 1,
    /// "DISLODGEMENT"
    Dislodgement = 2,
}

impl TryFrom<&ConfigValue> for AlgaeReleaseType {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => match value {
                1 => Ok(AlgaeReleaseType::Timed),
                2 => Ok(AlgaeReleaseType::Dislodgement),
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

impl TryFrom<&ConfigValue> for AlgaeType {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => match value {
                1 => Ok(AlgaeType::Sphere),
                2 => Ok(AlgaeType::IridaeaFlaccidaCloseToUlva),
                3 => Ok(AlgaeType::PelvetiopsisLimitata),
                4 => Ok(AlgaeType::GigartinaLeptorhynchos),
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
