//! # Config entries for section Telemac2d / tides
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

pub mod boundary_conditions;
pub mod physical_parameters;
use boundary_conditions::BoundaryConditions;
use physical_parameters::PhysicalParameters;

#[derive(Debug)]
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
        let binary_database_1_for_tide = if let Some(binary_database_1_for_tide_config) =
            config.get(&binary_database_1_for_tide_key)
        {
            String::try_from(binary_database_1_for_tide_config)?
        } else {
            String::from("")
        };
        let binary_database_2_for_tide_key = String::from("BINARY DATABASE 2 FOR TIDE");
        let binary_database_2_for_tide = if let Some(binary_database_2_for_tide_config) =
            config.get(&binary_database_2_for_tide_key)
        {
            String::try_from(binary_database_2_for_tide_config)?
        } else {
            String::from("")
        };
        let boundary_conditions = BoundaryConditions::try_from_config(config)?;
        let coefficient_to_calibrate_sea_level_key =
            String::from("COEFFICIENT TO CALIBRATE SEA LEVEL");
        let coefficient_to_calibrate_sea_level =
            if let Some(coefficient_to_calibrate_sea_level_config) =
                config.get(&coefficient_to_calibrate_sea_level_key)
            {
                f64::try_from(coefficient_to_calibrate_sea_level_config)?
            } else {
                0_f64
            };
        let geographic_system_key = String::from("GEOGRAPHIC SYSTEM");
        let geographic_system =
            if let Some(geographic_system_config) = config.get(&geographic_system_key) {
                GeographicSystem::try_from(geographic_system_config)?
            } else {
                GeographicSystem::try_from(-1)?
            };
        let global_number_of_the_point_to_calibrate_high_water_key =
            String::from("GLOBAL NUMBER OF THE POINT TO CALIBRATE HIGH WATER");
        let global_number_of_the_point_to_calibrate_high_water =
            if let Some(global_number_of_the_point_to_calibrate_high_water_config) =
                config.get(&global_number_of_the_point_to_calibrate_high_water_key)
            {
                i64::try_from(global_number_of_the_point_to_calibrate_high_water_config)?
            } else {
                0_i64
            };
        let initial_velocities_computed_by_tpxo_key =
            String::from("INITIAL VELOCITIES COMPUTED BY TPXO");
        let initial_velocities_computed_by_tpxo =
            if let Some(initial_velocities_computed_by_tpxo_config) =
                config.get(&initial_velocities_computed_by_tpxo_key)
            {
                bool::try_from(initial_velocities_computed_by_tpxo_config)?
            } else {
                true
            };
        let lambert_93_conversion_file_key = String::from("LAMBERT 93 CONVERSION FILE");
        let lambert_93_conversion_file = if let Some(lambert_93_conversion_file_config) =
            config.get(&lambert_93_conversion_file_key)
        {
            String::try_from(lambert_93_conversion_file_config)?
        } else {
            String::from("")
        };
        let minimum_depth_to_compute_tidal_velocities_boundary_conditions_key =
            String::from("MINIMUM DEPTH TO COMPUTE TIDAL VELOCITIES BOUNDARY CONDITIONS");
        let minimum_depth_to_compute_tidal_velocities_boundary_conditions =
            if let Some(minimum_depth_to_compute_tidal_velocities_boundary_conditions_config) =
                config.get(&minimum_depth_to_compute_tidal_velocities_boundary_conditions_key)
            {
                f64::try_from(minimum_depth_to_compute_tidal_velocities_boundary_conditions_config)?
            } else {
                0.1_f64
            };
        let minimum_depth_to_compute_tidal_velocities_initial_conditions_key =
            String::from("MINIMUM DEPTH TO COMPUTE TIDAL VELOCITIES INITIAL CONDITIONS");
        let minimum_depth_to_compute_tidal_velocities_initial_conditions =
            if let Some(minimum_depth_to_compute_tidal_velocities_initial_conditions_config) =
                config.get(&minimum_depth_to_compute_tidal_velocities_initial_conditions_key)
            {
                f64::try_from(minimum_depth_to_compute_tidal_velocities_initial_conditions_config)?
            } else {
                0.1_f64
            };
        let minor_constituents_inference_key = String::from("MINOR CONSTITUENTS INFERENCE");
        let minor_constituents_inference = if let Some(minor_constituents_inference_config) =
            config.get(&minor_constituents_inference_key)
        {
            bool::try_from(minor_constituents_inference_config)?
        } else {
            false
        };
        let physical_parameters = PhysicalParameters::try_from_config(config)?;
        let zone_number_in_geographic_system_key = String::from("ZONE NUMBER IN GEOGRAPHIC SYSTEM");
        let zone_number_in_geographic_system =
            if let Some(zone_number_in_geographic_system_config) =
                config.get(&zone_number_in_geographic_system_key)
            {
                i64::try_from(zone_number_in_geographic_system_config)?
            } else {
                -1_i64
            };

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
#[derive(Debug)]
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

impl TryFrom<i64> for GeographicSystem {
    type Error = ConfigImportErrors;
    fn try_from(value: i64) -> Result<Self, Self::Error> {
        match value {
            -1 => Ok(GeographicSystem::NoDefaultValue),
            0 => Ok(GeographicSystem::DefinedByUser),
            1 => Ok(GeographicSystem::Wgs84LongitudeLatitudeInRealDegrees),
            2 => Ok(GeographicSystem::Wgs84NorthernUtm),
            3 => Ok(GeographicSystem::Wgs84SouthernUtm),
            4 => Ok(GeographicSystem::Lambert),
            5 => Ok(GeographicSystem::MercatorForTelemac),
            _ => Err(ConfigImportErrors::UnsupportedValue {
                value: ConfigValue::from(value),
            }),
        }
    }
}
impl TryFrom<&ConfigValue> for GeographicSystem {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => GeographicSystem::try_from(*value),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "Integer".into(),
            }),
        }
    }
}

impl TryFrom<&ConfigValue> for Vec<GeographicSystem> {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::IntegerCollection(values) => values
                .iter()
                .map(|value| GeographicSystem::try_from(*value))
                .collect(),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "IntegerCollection".into(),
            }),
        }
    }
}
