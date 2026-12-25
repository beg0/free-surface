//! # Config entries for section Telemac2d / general_parameters / location
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

#[derive(Debug)]
pub struct Location {
    pub latitude_of_origin_point: f64,
    pub longitude_of_origin_point: f64,
    pub north: f64,
    pub spatial_projection_type: SpatialProjectionType,
    pub spherical_coordinates: bool,
}

impl Location {
    /// Create a Location from a [casfile]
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
    /// let cfg = Location::try_from_config(casfile).unwrap();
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
        let latitude_of_origin_point_key = String::from("LATITUDE OF ORIGIN POINT");
        let latitude_of_origin_point = if let Some(latitude_of_origin_point_config) =
            config.get(&latitude_of_origin_point_key)
        {
            f64::try_from(latitude_of_origin_point_config)?
        } else {
            48_f64
        };
        let longitude_of_origin_point_key = String::from("LONGITUDE OF ORIGIN POINT");
        let longitude_of_origin_point = if let Some(longitude_of_origin_point_config) =
            config.get(&longitude_of_origin_point_key)
        {
            f64::try_from(longitude_of_origin_point_config)?
        } else {
            0_f64
        };
        let north_key = String::from("NORTH");
        let north = if let Some(north_config) = config.get(&north_key) {
            f64::try_from(north_config)?
        } else {
            0_f64
        };
        let spatial_projection_type_key = String::from("SPATIAL PROJECTION TYPE");
        let spatial_projection_type = if let Some(spatial_projection_type_config) =
            config.get(&spatial_projection_type_key)
        {
            SpatialProjectionType::try_from(spatial_projection_type_config)?
        } else {
            SpatialProjectionType::try_from(1)?
        };
        let spherical_coordinates_key = String::from("SPHERICAL COORDINATES");
        let spherical_coordinates =
            if let Some(spherical_coordinates_config) = config.get(&spherical_coordinates_key) {
                bool::try_from(spherical_coordinates_config)?
            } else {
                false
            };

        Ok(Self {
            latitude_of_origin_point,
            longitude_of_origin_point,
            north,
            spatial_projection_type,
            spherical_coordinates,
        })
    }
}
#[derive(Debug)]
pub enum SpatialProjectionType {
    /// "CARTESIAN, NOT GEOREFERENCED"
    CartesianNotGeoreferenced = 1,
    /// "MERCATOR"
    Mercator = 2,
    /// "LATITUDE LONGITUDE"
    LatitudeLongitude = 3,
}

impl TryFrom<i64> for SpatialProjectionType {
    type Error = ConfigImportErrors;
    fn try_from(value: i64) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(SpatialProjectionType::CartesianNotGeoreferenced),
            2 => Ok(SpatialProjectionType::Mercator),
            3 => Ok(SpatialProjectionType::LatitudeLongitude),
            _ => Err(ConfigImportErrors::UnsupportedValue {
                value: ConfigValue::from(value),
            }),
        }
    }
}
impl TryFrom<&ConfigValue> for SpatialProjectionType {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => SpatialProjectionType::try_from(*value),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "Integer".into(),
            }),
        }
    }
}

impl TryFrom<&ConfigValue> for Vec<SpatialProjectionType> {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::IntegerCollection(values) => values
                .iter()
                .map(|value| SpatialProjectionType::try_from(*value))
                .collect(),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "IntegerCollection".into(),
            }),
        }
    }
}
