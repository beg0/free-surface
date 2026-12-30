//! # Config entries for section Telemac2d / hydro / physical_parameters_hydro / sources
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

#[derive(Debug)]
pub struct Sources {
    pub abscissae_of_sources: f64,
    pub global_numbers_of_source_nodes: i64,
    pub maximum_number_of_points_for_sources_regions: i64,
    pub ordinates_of_sources: f64,
    pub source_regions_data_file: String,
    pub sources_file: String,
    pub type_of_sources: TypeOfSources,
    pub velocities_of_the_sources_along_x: f64,
    pub velocities_of_the_sources_along_y: f64,
    pub water_discharge_of_sources: f64,
}

impl Sources {
    /// Create a Sources from a [casfile]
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
    /// let cfg = Sources::try_from_config(casfile).unwrap();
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
        let abscissae_of_sources_key = String::from("ABSCISSAE OF SOURCES");
        let abscissae_of_sources =
            if let Some(abscissae_of_sources_config) = config.get(&abscissae_of_sources_key) {
                f64::try_from(abscissae_of_sources_config)?
            } else {
                return Err(ConfigImportErrors::MissingValue {
                    key: abscissae_of_sources_key,
                });
            };
        let global_numbers_of_source_nodes_key = String::from("GLOBAL NUMBERS OF SOURCE NODES");
        let global_numbers_of_source_nodes = if let Some(global_numbers_of_source_nodes_config) =
            config.get(&global_numbers_of_source_nodes_key)
        {
            i64::try_from(global_numbers_of_source_nodes_config)?
        } else {
            return Err(ConfigImportErrors::MissingValue {
                key: global_numbers_of_source_nodes_key,
            });
        };
        let maximum_number_of_points_for_sources_regions_key =
            String::from("MAXIMUM NUMBER OF POINTS FOR SOURCES REGIONS");
        let maximum_number_of_points_for_sources_regions =
            if let Some(maximum_number_of_points_for_sources_regions_config) =
                config.get(&maximum_number_of_points_for_sources_regions_key)
            {
                i64::try_from(maximum_number_of_points_for_sources_regions_config)?
            } else {
                10_i64
            };
        let ordinates_of_sources_key = String::from("ORDINATES OF SOURCES");
        let ordinates_of_sources =
            if let Some(ordinates_of_sources_config) = config.get(&ordinates_of_sources_key) {
                f64::try_from(ordinates_of_sources_config)?
            } else {
                return Err(ConfigImportErrors::MissingValue {
                    key: ordinates_of_sources_key,
                });
            };
        let source_regions_data_file_key = String::from("SOURCE REGIONS DATA FILE");
        let source_regions_data_file = if let Some(source_regions_data_file_config) =
            config.get(&source_regions_data_file_key)
        {
            String::try_from(source_regions_data_file_config)?
        } else {
            String::from("")
        };
        let sources_file_key = String::from("SOURCES FILE");
        let sources_file = if let Some(sources_file_config) = config.get(&sources_file_key) {
            String::try_from(sources_file_config)?
        } else {
            String::from("")
        };
        let type_of_sources_key = String::from("TYPE OF SOURCES");
        let type_of_sources = if let Some(type_of_sources_config) = config.get(&type_of_sources_key)
        {
            TypeOfSources::try_from(type_of_sources_config)?
        } else {
            TypeOfSources::try_from(1)?
        };
        let velocities_of_the_sources_along_x_key =
            String::from("VELOCITIES OF THE SOURCES ALONG X");
        let velocities_of_the_sources_along_x =
            if let Some(velocities_of_the_sources_along_x_config) =
                config.get(&velocities_of_the_sources_along_x_key)
            {
                f64::try_from(velocities_of_the_sources_along_x_config)?
            } else {
                return Err(ConfigImportErrors::MissingValue {
                    key: velocities_of_the_sources_along_x_key,
                });
            };
        let velocities_of_the_sources_along_y_key =
            String::from("VELOCITIES OF THE SOURCES ALONG Y");
        let velocities_of_the_sources_along_y =
            if let Some(velocities_of_the_sources_along_y_config) =
                config.get(&velocities_of_the_sources_along_y_key)
            {
                f64::try_from(velocities_of_the_sources_along_y_config)?
            } else {
                return Err(ConfigImportErrors::MissingValue {
                    key: velocities_of_the_sources_along_y_key,
                });
            };
        let water_discharge_of_sources_key = String::from("WATER DISCHARGE OF SOURCES");
        let water_discharge_of_sources = if let Some(water_discharge_of_sources_config) =
            config.get(&water_discharge_of_sources_key)
        {
            f64::try_from(water_discharge_of_sources_config)?
        } else {
            return Err(ConfigImportErrors::MissingValue {
                key: water_discharge_of_sources_key,
            });
        };

        Ok(Self {
            abscissae_of_sources,
            global_numbers_of_source_nodes,
            maximum_number_of_points_for_sources_regions,
            ordinates_of_sources,
            source_regions_data_file,
            sources_file,
            type_of_sources,
            velocities_of_the_sources_along_x,
            velocities_of_the_sources_along_y,
            water_discharge_of_sources,
        })
    }
}
#[derive(Debug)]
pub enum TypeOfSources {
    /// "Normal"
    Normal = 1,
    /// "Dirac"
    Dirac = 2,
}

impl TryFrom<i64> for TypeOfSources {
    type Error = ConfigImportErrors;
    fn try_from(value: i64) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(TypeOfSources::Normal),
            2 => Ok(TypeOfSources::Dirac),
            _ => Err(ConfigImportErrors::UnsupportedValue {
                value: ConfigValue::from(value),
            }),
        }
    }
}
impl TryFrom<&ConfigValue> for TypeOfSources {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => TypeOfSources::try_from(*value),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "Integer".into(),
            }),
        }
    }
}

impl TryFrom<&ConfigValue> for Vec<TypeOfSources> {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::IntegerCollection(values) => values
                .iter()
                .map(|value| TypeOfSources::try_from(*value))
                .collect(),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "IntegerCollection".into(),
            }),
        }
    }
}
