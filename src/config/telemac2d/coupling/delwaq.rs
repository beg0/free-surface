//! # Config entries for section Telemac2d / coupling / delwaq
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

pub struct Delwaq {
    pub bottom_surfaces_delwaq_file: String,
    pub delwaq_printout_period: i64,
    pub delwaq_steering_file: String,
    pub diffusivity_delwaq_file: String,
    pub diffusivity_for_delwaq: bool,
    pub exchange_areas_delwaq_file: String,
    pub exchanges_between_nodes_delwaq_file: String,
    pub nodes_distances_delwaq_file: String,
    pub salinity_delwaq_file: String,
    pub salinity_for_delwaq: bool,
    pub temperature_delwaq_file: String,
    pub temperature_for_delwaq: bool,
    pub velocity_delwaq_file: String,
    pub velocity_for_delwaq: bool,
    pub vertical_fluxes_delwaq_file: String,
    pub volumes_delwaq_file: String,
}

impl Delwaq {
    /// Create a Delwaq from a [casfile]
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
    /// let cfg = Delwaq::try_from_config(casfile).unwrap();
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
        let bottom_surfaces_delwaq_file_key = String::from("BOTTOM SURFACES DELWAQ FILE");
        let bottom_surfaces_delwaq_file_config = config
            .get(&bottom_surfaces_delwaq_file_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: bottom_surfaces_delwaq_file_key,
            })?;
        let bottom_surfaces_delwaq_file = String::try_from(bottom_surfaces_delwaq_file_config)?;
        let delwaq_printout_period_key = String::from("DELWAQ PRINTOUT PERIOD");
        let delwaq_printout_period_config =
            config
                .get(&delwaq_printout_period_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: delwaq_printout_period_key,
                })?;
        let delwaq_printout_period = i64::try_from(delwaq_printout_period_config)?;
        let delwaq_steering_file_key = String::from("DELWAQ STEERING FILE");
        let delwaq_steering_file_config =
            config
                .get(&delwaq_steering_file_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: delwaq_steering_file_key,
                })?;
        let delwaq_steering_file = String::try_from(delwaq_steering_file_config)?;
        let diffusivity_delwaq_file_key = String::from("DIFFUSIVITY DELWAQ FILE");
        let diffusivity_delwaq_file_config =
            config
                .get(&diffusivity_delwaq_file_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: diffusivity_delwaq_file_key,
                })?;
        let diffusivity_delwaq_file = String::try_from(diffusivity_delwaq_file_config)?;
        let diffusivity_for_delwaq_key = String::from("DIFFUSIVITY FOR DELWAQ");
        let diffusivity_for_delwaq_config =
            config
                .get(&diffusivity_for_delwaq_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: diffusivity_for_delwaq_key,
                })?;
        let diffusivity_for_delwaq = bool::try_from(diffusivity_for_delwaq_config)?;
        let exchange_areas_delwaq_file_key = String::from("EXCHANGE AREAS DELWAQ FILE");
        let exchange_areas_delwaq_file_config = config.get(&exchange_areas_delwaq_file_key).ok_or(
            ConfigImportErrors::MissingValue {
                key: exchange_areas_delwaq_file_key,
            },
        )?;
        let exchange_areas_delwaq_file = String::try_from(exchange_areas_delwaq_file_config)?;
        let exchanges_between_nodes_delwaq_file_key =
            String::from("EXCHANGES BETWEEN NODES DELWAQ FILE");
        let exchanges_between_nodes_delwaq_file_config = config
            .get(&exchanges_between_nodes_delwaq_file_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: exchanges_between_nodes_delwaq_file_key,
            })?;
        let exchanges_between_nodes_delwaq_file =
            String::try_from(exchanges_between_nodes_delwaq_file_config)?;
        let nodes_distances_delwaq_file_key = String::from("NODES DISTANCES DELWAQ FILE");
        let nodes_distances_delwaq_file_config = config
            .get(&nodes_distances_delwaq_file_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: nodes_distances_delwaq_file_key,
            })?;
        let nodes_distances_delwaq_file = String::try_from(nodes_distances_delwaq_file_config)?;
        let salinity_delwaq_file_key = String::from("SALINITY DELWAQ FILE");
        let salinity_delwaq_file_config =
            config
                .get(&salinity_delwaq_file_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: salinity_delwaq_file_key,
                })?;
        let salinity_delwaq_file = String::try_from(salinity_delwaq_file_config)?;
        let salinity_for_delwaq_key = String::from("SALINITY FOR DELWAQ");
        let salinity_for_delwaq_config =
            config
                .get(&salinity_for_delwaq_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: salinity_for_delwaq_key,
                })?;
        let salinity_for_delwaq = bool::try_from(salinity_for_delwaq_config)?;
        let temperature_delwaq_file_key = String::from("TEMPERATURE DELWAQ FILE");
        let temperature_delwaq_file_config =
            config
                .get(&temperature_delwaq_file_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: temperature_delwaq_file_key,
                })?;
        let temperature_delwaq_file = String::try_from(temperature_delwaq_file_config)?;
        let temperature_for_delwaq_key = String::from("TEMPERATURE FOR DELWAQ");
        let temperature_for_delwaq_config =
            config
                .get(&temperature_for_delwaq_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: temperature_for_delwaq_key,
                })?;
        let temperature_for_delwaq = bool::try_from(temperature_for_delwaq_config)?;
        let velocity_delwaq_file_key = String::from("VELOCITY DELWAQ FILE");
        let velocity_delwaq_file_config =
            config
                .get(&velocity_delwaq_file_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: velocity_delwaq_file_key,
                })?;
        let velocity_delwaq_file = String::try_from(velocity_delwaq_file_config)?;
        let velocity_for_delwaq_key = String::from("VELOCITY FOR DELWAQ");
        let velocity_for_delwaq_config =
            config
                .get(&velocity_for_delwaq_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: velocity_for_delwaq_key,
                })?;
        let velocity_for_delwaq = bool::try_from(velocity_for_delwaq_config)?;
        let vertical_fluxes_delwaq_file_key = String::from("VERTICAL FLUXES DELWAQ FILE");
        let vertical_fluxes_delwaq_file_config = config
            .get(&vertical_fluxes_delwaq_file_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: vertical_fluxes_delwaq_file_key,
            })?;
        let vertical_fluxes_delwaq_file = String::try_from(vertical_fluxes_delwaq_file_config)?;
        let volumes_delwaq_file_key = String::from("VOLUMES DELWAQ FILE");
        let volumes_delwaq_file_config =
            config
                .get(&volumes_delwaq_file_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: volumes_delwaq_file_key,
                })?;
        let volumes_delwaq_file = String::try_from(volumes_delwaq_file_config)?;

        Ok(Self {
            bottom_surfaces_delwaq_file,
            delwaq_printout_period,
            delwaq_steering_file,
            diffusivity_delwaq_file,
            diffusivity_for_delwaq,
            exchange_areas_delwaq_file,
            exchanges_between_nodes_delwaq_file,
            nodes_distances_delwaq_file,
            salinity_delwaq_file,
            salinity_for_delwaq,
            temperature_delwaq_file,
            temperature_for_delwaq,
            velocity_delwaq_file,
            velocity_for_delwaq,
            vertical_fluxes_delwaq_file,
            volumes_delwaq_file,
        })
    }
}
