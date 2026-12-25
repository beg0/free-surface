//! # Config entries for section Telemac2d / tides / boundary_conditions
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

pub struct BoundaryConditions {
    pub ascii_database_for_tide: String,
    pub coefficient_to_calibrate_tidal_range: f64,
    pub coefficient_to_calibrate_tidal_velocities: f64,
    pub harmonic_constants_file: String,
    pub local_number_of_the_point_to_calibrate_high_water: i64,
    pub option_for_tidal_boundary_conditions: OptionForTidalBoundaryConditions,
    pub tidal_data_base: TidalDataBase,
    pub tidal_model_file: String,
    pub tidal_model_file_format: TidalModelFileFormat,
}

impl BoundaryConditions {
    /// Create a BoundaryConditions from a [casfile]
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
    /// let cfg = BoundaryConditions::try_from_config(casfile).unwrap();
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
        let ascii_database_for_tide_key = String::from("ASCII DATABASE FOR TIDE");
        let ascii_database_for_tide_config =
            config
                .get(&ascii_database_for_tide_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: ascii_database_for_tide_key,
                })?;
        let ascii_database_for_tide = String::try_from(ascii_database_for_tide_config)?;
        let coefficient_to_calibrate_tidal_range_key =
            String::from("COEFFICIENT TO CALIBRATE TIDAL RANGE");
        let coefficient_to_calibrate_tidal_range_config = config
            .get(&coefficient_to_calibrate_tidal_range_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: coefficient_to_calibrate_tidal_range_key,
            })?;
        let coefficient_to_calibrate_tidal_range =
            f64::try_from(coefficient_to_calibrate_tidal_range_config)?;
        let coefficient_to_calibrate_tidal_velocities_key =
            String::from("COEFFICIENT TO CALIBRATE TIDAL VELOCITIES");
        let coefficient_to_calibrate_tidal_velocities_config = config
            .get(&coefficient_to_calibrate_tidal_velocities_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: coefficient_to_calibrate_tidal_velocities_key,
            })?;
        let coefficient_to_calibrate_tidal_velocities =
            f64::try_from(coefficient_to_calibrate_tidal_velocities_config)?;
        let harmonic_constants_file_key = String::from("HARMONIC CONSTANTS FILE");
        let harmonic_constants_file_config =
            config
                .get(&harmonic_constants_file_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: harmonic_constants_file_key,
                })?;
        let harmonic_constants_file = String::try_from(harmonic_constants_file_config)?;
        let local_number_of_the_point_to_calibrate_high_water_key =
            String::from("LOCAL NUMBER OF THE POINT TO CALIBRATE HIGH WATER");
        let local_number_of_the_point_to_calibrate_high_water_config = config
            .get(&local_number_of_the_point_to_calibrate_high_water_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: local_number_of_the_point_to_calibrate_high_water_key,
            })?;
        let local_number_of_the_point_to_calibrate_high_water =
            i64::try_from(local_number_of_the_point_to_calibrate_high_water_config)?;
        let option_for_tidal_boundary_conditions_key =
            String::from("OPTION FOR TIDAL BOUNDARY CONDITIONS");
        let option_for_tidal_boundary_conditions_config = config
            .get(&option_for_tidal_boundary_conditions_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: option_for_tidal_boundary_conditions_key,
            })?;
        let option_for_tidal_boundary_conditions = OptionForTidalBoundaryConditions::try_from(
            option_for_tidal_boundary_conditions_config,
        )?;
        let tidal_data_base_key = String::from("TIDAL DATA BASE");
        let tidal_data_base_config =
            config
                .get(&tidal_data_base_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: tidal_data_base_key,
                })?;
        let tidal_data_base = TidalDataBase::try_from(tidal_data_base_config)?;
        let tidal_model_file_key = String::from("TIDAL MODEL FILE");
        let tidal_model_file_config =
            config
                .get(&tidal_model_file_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: tidal_model_file_key,
                })?;
        let tidal_model_file = String::try_from(tidal_model_file_config)?;
        let tidal_model_file_format_key = String::from("TIDAL MODEL FILE FORMAT");
        let tidal_model_file_format_config =
            config
                .get(&tidal_model_file_format_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: tidal_model_file_format_key,
                })?;
        let tidal_model_file_format =
            TidalModelFileFormat::try_from(tidal_model_file_format_config)?;

        Ok(Self {
            ascii_database_for_tide,
            coefficient_to_calibrate_tidal_range,
            coefficient_to_calibrate_tidal_velocities,
            harmonic_constants_file,
            local_number_of_the_point_to_calibrate_high_water,
            option_for_tidal_boundary_conditions,
            tidal_data_base,
            tidal_model_file,
            tidal_model_file_format,
        })
    }
}
pub enum OptionForTidalBoundaryConditions {
    /// "No tide"
    NoTide = 0,
    /// "Real tide (recommended methodology)"
    RealTideRecommendedMethodology = 1,
    /// "Astronomical tide"
    AstronomicalTide = 2,
    /// "Mean spring tide"
    MeanSpringTide = 3,
    /// "Mean tide"
    MeanTide = 4,
    /// "Mean neap tide"
    MeanNeapTide = 5,
    /// "Astronomical neap tide"
    AstronomicalNeapTide = 6,
    /// "Real tide (methodology before 2010)"
    RealTideMethodologyBefore2010 = 7,
}

impl TryFrom<&ConfigValue> for OptionForTidalBoundaryConditions {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => match value {
                0 => Ok(OptionForTidalBoundaryConditions::NoTide),
                1 => Ok(OptionForTidalBoundaryConditions::RealTideRecommendedMethodology),
                2 => Ok(OptionForTidalBoundaryConditions::AstronomicalTide),
                3 => Ok(OptionForTidalBoundaryConditions::MeanSpringTide),
                4 => Ok(OptionForTidalBoundaryConditions::MeanTide),
                5 => Ok(OptionForTidalBoundaryConditions::MeanNeapTide),
                6 => Ok(OptionForTidalBoundaryConditions::AstronomicalNeapTide),
                7 => Ok(OptionForTidalBoundaryConditions::RealTideMethodologyBefore2010),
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

pub enum TidalDataBase {
    /// "NO DEFAULT VALUE"
    NoDefaultValue = -1,
    /// "JMJ"
    Jmj = 1,
    /// "TPXO"
    Tpxo = 2,
    /// "MISCELLANEOUS (LEGOS-NEA, FES20XX, PREVIMER...)"
    MiscellaneousLegosNeaFes20xxPrevimer = 3,
}

impl TryFrom<&ConfigValue> for TidalDataBase {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => match value {
                -1 => Ok(TidalDataBase::NoDefaultValue),
                1 => Ok(TidalDataBase::Jmj),
                2 => Ok(TidalDataBase::Tpxo),
                3 => Ok(TidalDataBase::MiscellaneousLegosNeaFes20xxPrevimer),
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

pub enum TidalModelFileFormat {
    Serafin,
    Serafind,
    Med,
}

impl TryFrom<&ConfigValue> for TidalModelFileFormat {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::String(value) => match value.as_str() {
                "SERAFIN" => Ok(TidalModelFileFormat::Serafin),
                "SERAFIND" => Ok(TidalModelFileFormat::Serafind),
                "MED" => Ok(TidalModelFileFormat::Med),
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
