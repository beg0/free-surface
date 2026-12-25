//! # Config entries for section Telemac2d / computation_environment / initialization / global
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

pub struct Global {
    pub checking_the_mesh: bool,
    pub maximum_number_of_boundaries: i64,
    pub maximum_number_of_sources: i64,
    pub maximum_number_of_tracers: i64,
    pub parallel_processors: i64,
    pub security_coefficient_for_scaract: f64,
    pub vector_length: i64,
}

impl Global {
    /// Create a Global from a [casfile]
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
    /// let cfg = Global::try_from_config(casfile).unwrap();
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
        let checking_the_mesh_key = String::from("CHECKING THE MESH");
        let checking_the_mesh_config =
            config
                .get(&checking_the_mesh_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: checking_the_mesh_key,
                })?;
        let checking_the_mesh = bool::try_from(checking_the_mesh_config)?;
        let maximum_number_of_boundaries_key = String::from("MAXIMUM NUMBER OF BOUNDARIES");
        let maximum_number_of_boundaries_config = config
            .get(&maximum_number_of_boundaries_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: maximum_number_of_boundaries_key,
            })?;
        let maximum_number_of_boundaries = i64::try_from(maximum_number_of_boundaries_config)?;
        let maximum_number_of_sources_key = String::from("MAXIMUM NUMBER OF SOURCES");
        let maximum_number_of_sources_config =
            config
                .get(&maximum_number_of_sources_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: maximum_number_of_sources_key,
                })?;
        let maximum_number_of_sources = i64::try_from(maximum_number_of_sources_config)?;
        let maximum_number_of_tracers_key = String::from("MAXIMUM NUMBER OF TRACERS");
        let maximum_number_of_tracers_config =
            config
                .get(&maximum_number_of_tracers_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: maximum_number_of_tracers_key,
                })?;
        let maximum_number_of_tracers = i64::try_from(maximum_number_of_tracers_config)?;
        let parallel_processors_key = String::from("PARALLEL PROCESSORS");
        let parallel_processors_config =
            config
                .get(&parallel_processors_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: parallel_processors_key,
                })?;
        let parallel_processors = i64::try_from(parallel_processors_config)?;
        let security_coefficient_for_scaract_key = String::from("SECURITY COEFFICIENT FOR SCARACT");
        let security_coefficient_for_scaract_config = config
            .get(&security_coefficient_for_scaract_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: security_coefficient_for_scaract_key,
            })?;
        let security_coefficient_for_scaract =
            f64::try_from(security_coefficient_for_scaract_config)?;
        let vector_length_key = String::from("VECTOR LENGTH");
        let vector_length_config =
            config
                .get(&vector_length_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: vector_length_key,
                })?;
        let vector_length = i64::try_from(vector_length_config)?;

        Ok(Self {
            checking_the_mesh,
            maximum_number_of_boundaries,
            maximum_number_of_sources,
            maximum_number_of_tracers,
            parallel_processors,
            security_coefficient_for_scaract,
            vector_length,
        })
    }
}
