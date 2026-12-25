//! # Config entries for section Telemac2d / hydro / physical_parameters_hydro / sources
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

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
        let abscissae_of_sources_config =
            config
                .get(&abscissae_of_sources_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: abscissae_of_sources_key,
                })?;
        let abscissae_of_sources = f64::try_from(abscissae_of_sources_config)?;
        let global_numbers_of_source_nodes_key = String::from("GLOBAL NUMBERS OF SOURCE NODES");
        let global_numbers_of_source_nodes_config = config
            .get(&global_numbers_of_source_nodes_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: global_numbers_of_source_nodes_key,
            })?;
        let global_numbers_of_source_nodes = i64::try_from(global_numbers_of_source_nodes_config)?;
        let maximum_number_of_points_for_sources_regions_key =
            String::from("MAXIMUM NUMBER OF POINTS FOR SOURCES REGIONS");
        let maximum_number_of_points_for_sources_regions_config = config
            .get(&maximum_number_of_points_for_sources_regions_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: maximum_number_of_points_for_sources_regions_key,
            })?;
        let maximum_number_of_points_for_sources_regions =
            i64::try_from(maximum_number_of_points_for_sources_regions_config)?;
        let ordinates_of_sources_key = String::from("ORDINATES OF SOURCES");
        let ordinates_of_sources_config =
            config
                .get(&ordinates_of_sources_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: ordinates_of_sources_key,
                })?;
        let ordinates_of_sources = f64::try_from(ordinates_of_sources_config)?;
        let source_regions_data_file_key = String::from("SOURCE REGIONS DATA FILE");
        let source_regions_data_file_config =
            config
                .get(&source_regions_data_file_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: source_regions_data_file_key,
                })?;
        let source_regions_data_file = String::try_from(source_regions_data_file_config)?;
        let sources_file_key = String::from("SOURCES FILE");
        let sources_file_config =
            config
                .get(&sources_file_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: sources_file_key,
                })?;
        let sources_file = String::try_from(sources_file_config)?;
        let type_of_sources_key = String::from("TYPE OF SOURCES");
        let type_of_sources_config =
            config
                .get(&type_of_sources_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: type_of_sources_key,
                })?;
        let type_of_sources = TypeOfSources::try_from(type_of_sources_config)?;
        let velocities_of_the_sources_along_x_key =
            String::from("VELOCITIES OF THE SOURCES ALONG X");
        let velocities_of_the_sources_along_x_config = config
            .get(&velocities_of_the_sources_along_x_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: velocities_of_the_sources_along_x_key,
            })?;
        let velocities_of_the_sources_along_x =
            f64::try_from(velocities_of_the_sources_along_x_config)?;
        let velocities_of_the_sources_along_y_key =
            String::from("VELOCITIES OF THE SOURCES ALONG Y");
        let velocities_of_the_sources_along_y_config = config
            .get(&velocities_of_the_sources_along_y_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: velocities_of_the_sources_along_y_key,
            })?;
        let velocities_of_the_sources_along_y =
            f64::try_from(velocities_of_the_sources_along_y_config)?;
        let water_discharge_of_sources_key = String::from("WATER DISCHARGE OF SOURCES");
        let water_discharge_of_sources_config = config.get(&water_discharge_of_sources_key).ok_or(
            ConfigImportErrors::MissingValue {
                key: water_discharge_of_sources_key,
            },
        )?;
        let water_discharge_of_sources = f64::try_from(water_discharge_of_sources_config)?;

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
pub enum TypeOfSources {
    /// "Normal"
    Normal = 1,
    /// "Dirac"
    Dirac = 2,
}

impl TryFrom<&ConfigValue> for TypeOfSources {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => match value {
                1 => Ok(TypeOfSources::Normal),
                2 => Ok(TypeOfSources::Dirac),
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
