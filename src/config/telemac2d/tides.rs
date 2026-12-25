//! # Config entries for section Telemac2d / tides
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

pub mod boundary_conditions;
pub mod physical_parameters;
use boundary_conditions::BoundaryConditions;
use physical_parameters::PhysicalParameters;

pub struct Tides {
    pub binary_database_1_for_tide: String,
    pub binary_database_2_for_tide: String,
    pub boundary_conditions: BoundaryConditions,
    pub coefficient_to_calibrate_sea_level: f64,
    pub geographic_system: GeographicSystem,
    pub global_number_of_the_point_to_calibrate_high_water: i64,
    pub initial_velocities_computed_by_tpxo: bool,
    pub lambert_93_conversion_file: String,
    pub minimum_depth_to_compute_tidal_velocities_boundary_conditions: f64,
    pub minimum_depth_to_compute_tidal_velocities_initial_conditions: f64,
    pub minor_constituents_inference: bool,
    pub physical_parameters: PhysicalParameters,
    pub zone_number_in_geographic_system: i64,
}

impl Tides {
    /// Create a Tides from a [casfile]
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
    /// let cfg = Tides::try_from_config(casfile).unwrap();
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
        let binary_database_1_for_tide_key = String::from("BINARY DATABASE 1 FOR TIDE");
        let binary_database_1_for_tide_config = config.get(&binary_database_1_for_tide_key).ok_or(
            ConfigImportErrors::MissingValue {
                key: binary_database_1_for_tide_key,
            },
        )?;
        let binary_database_1_for_tide = String::try_from(binary_database_1_for_tide_config)?;
        let binary_database_2_for_tide_key = String::from("BINARY DATABASE 2 FOR TIDE");
        let binary_database_2_for_tide_config = config.get(&binary_database_2_for_tide_key).ok_or(
            ConfigImportErrors::MissingValue {
                key: binary_database_2_for_tide_key,
            },
        )?;
        let binary_database_2_for_tide = String::try_from(binary_database_2_for_tide_config)?;
        let boundary_conditions = BoundaryConditions::try_from_config(config)?;
        let coefficient_to_calibrate_sea_level_key =
            String::from("COEFFICIENT TO CALIBRATE SEA LEVEL");
        let coefficient_to_calibrate_sea_level_config = config
            .get(&coefficient_to_calibrate_sea_level_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: coefficient_to_calibrate_sea_level_key,
            })?;
        let coefficient_to_calibrate_sea_level =
            f64::try_from(coefficient_to_calibrate_sea_level_config)?;
        let geographic_system_key = String::from("GEOGRAPHIC SYSTEM");
        let geographic_system_config =
            config
                .get(&geographic_system_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: geographic_system_key,
                })?;
        let geographic_system = GeographicSystem::try_from(geographic_system_config)?;
        let global_number_of_the_point_to_calibrate_high_water_key =
            String::from("GLOBAL NUMBER OF THE POINT TO CALIBRATE HIGH WATER");
        let global_number_of_the_point_to_calibrate_high_water_config = config
            .get(&global_number_of_the_point_to_calibrate_high_water_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: global_number_of_the_point_to_calibrate_high_water_key,
            })?;
        let global_number_of_the_point_to_calibrate_high_water =
            i64::try_from(global_number_of_the_point_to_calibrate_high_water_config)?;
        let initial_velocities_computed_by_tpxo_key =
            String::from("INITIAL VELOCITIES COMPUTED BY TPXO");
        let initial_velocities_computed_by_tpxo_config = config
            .get(&initial_velocities_computed_by_tpxo_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: initial_velocities_computed_by_tpxo_key,
            })?;
        let initial_velocities_computed_by_tpxo =
            bool::try_from(initial_velocities_computed_by_tpxo_config)?;
        let lambert_93_conversion_file_key = String::from("LAMBERT 93 CONVERSION FILE");
        let lambert_93_conversion_file_config = config.get(&lambert_93_conversion_file_key).ok_or(
            ConfigImportErrors::MissingValue {
                key: lambert_93_conversion_file_key,
            },
        )?;
        let lambert_93_conversion_file = String::try_from(lambert_93_conversion_file_config)?;
        let minimum_depth_to_compute_tidal_velocities_boundary_conditions_key =
            String::from("MINIMUM DEPTH TO COMPUTE TIDAL VELOCITIES BOUNDARY CONDITIONS");
        let minimum_depth_to_compute_tidal_velocities_boundary_conditions_config = config
            .get(&minimum_depth_to_compute_tidal_velocities_boundary_conditions_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: minimum_depth_to_compute_tidal_velocities_boundary_conditions_key,
            })?;
        let minimum_depth_to_compute_tidal_velocities_boundary_conditions =
            f64::try_from(minimum_depth_to_compute_tidal_velocities_boundary_conditions_config)?;
        let minimum_depth_to_compute_tidal_velocities_initial_conditions_key =
            String::from("MINIMUM DEPTH TO COMPUTE TIDAL VELOCITIES INITIAL CONDITIONS");
        let minimum_depth_to_compute_tidal_velocities_initial_conditions_config = config
            .get(&minimum_depth_to_compute_tidal_velocities_initial_conditions_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: minimum_depth_to_compute_tidal_velocities_initial_conditions_key,
            })?;
        let minimum_depth_to_compute_tidal_velocities_initial_conditions =
            f64::try_from(minimum_depth_to_compute_tidal_velocities_initial_conditions_config)?;
        let minor_constituents_inference_key = String::from("MINOR CONSTITUENTS INFERENCE");
        let minor_constituents_inference_config = config
            .get(&minor_constituents_inference_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: minor_constituents_inference_key,
            })?;
        let minor_constituents_inference = bool::try_from(minor_constituents_inference_config)?;
        let physical_parameters = PhysicalParameters::try_from_config(config)?;
        let zone_number_in_geographic_system_key = String::from("ZONE NUMBER IN GEOGRAPHIC SYSTEM");
        let zone_number_in_geographic_system_config = config
            .get(&zone_number_in_geographic_system_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: zone_number_in_geographic_system_key,
            })?;
        let zone_number_in_geographic_system =
            i64::try_from(zone_number_in_geographic_system_config)?;

        Ok(Self {
            binary_database_1_for_tide,
            binary_database_2_for_tide,
            boundary_conditions,
            coefficient_to_calibrate_sea_level,
            geographic_system,
            global_number_of_the_point_to_calibrate_high_water,
            initial_velocities_computed_by_tpxo,
            lambert_93_conversion_file,
            minimum_depth_to_compute_tidal_velocities_boundary_conditions,
            minimum_depth_to_compute_tidal_velocities_initial_conditions,
            minor_constituents_inference,
            physical_parameters,
            zone_number_in_geographic_system,
        })
    }
}
pub enum GeographicSystem {
    /// "NO DEFAULT VALUE"
    NoDefaultValue = -1,
    /// "DEFINED BY USER"
    DefinedByUser = 0,
    /// "WGS84 LONGITUDE/LATITUDE IN REAL DEGREES"
    Wgs84LongitudeLatitudeInRealDegrees = 1,
    /// "WGS84 NORTHERN UTM"
    Wgs84NorthernUtm = 2,
    /// "WGS84 SOUTHERN UTM"
    Wgs84SouthernUtm = 3,
    /// "LAMBERT"
    Lambert = 4,
    /// "MERCATOR FOR TELEMAC"
    MercatorForTelemac = 5,
}

impl TryFrom<&ConfigValue> for GeographicSystem {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => match value {
                -1 => Ok(GeographicSystem::NoDefaultValue),
                0 => Ok(GeographicSystem::DefinedByUser),
                1 => Ok(GeographicSystem::Wgs84LongitudeLatitudeInRealDegrees),
                2 => Ok(GeographicSystem::Wgs84NorthernUtm),
                3 => Ok(GeographicSystem::Wgs84SouthernUtm),
                4 => Ok(GeographicSystem::Lambert),
                5 => Ok(GeographicSystem::MercatorForTelemac),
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
