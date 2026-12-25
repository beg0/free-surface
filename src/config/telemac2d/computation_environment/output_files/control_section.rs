//! # Config entries for section Telemac2d / computation_environment / output_files / control_section
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

#[derive(Debug)]
pub struct ControlSection {
    pub compatible_computation_of_fluxes: bool,
    pub control_sections: i64,
    pub fluxline: bool,
    pub fluxline_input_file: String,
    pub printing_cumulated_flowrates: bool,
    pub sections_input_file: String,
    pub sections_output_file: String,
}

impl ControlSection {
    /// Create a ControlSection from a [casfile]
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
    /// let cfg = ControlSection::try_from_config(casfile).unwrap();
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
        let compatible_computation_of_fluxes_key = String::from("COMPATIBLE COMPUTATION OF FLUXES");
        let compatible_computation_of_fluxes =
            if let Some(compatible_computation_of_fluxes_config) =
                config.get(&compatible_computation_of_fluxes_key)
            {
                bool::try_from(compatible_computation_of_fluxes_config)?
            } else {
                false
            };
        let control_sections_key = String::from("CONTROL SECTIONS");
        let control_sections =
            if let Some(control_sections_config) = config.get(&control_sections_key) {
                i64::try_from(control_sections_config)?
            } else {
                return Err(ConfigImportErrors::MissingValue {
                    key: control_sections_key,
                });
            };
        let fluxline_key = String::from("FLUXLINE");
        let fluxline = if let Some(fluxline_config) = config.get(&fluxline_key) {
            bool::try_from(fluxline_config)?
        } else {
            false
        };
        let fluxline_input_file_key = String::from("FLUXLINE INPUT FILE");
        let fluxline_input_file =
            if let Some(fluxline_input_file_config) = config.get(&fluxline_input_file_key) {
                String::try_from(fluxline_input_file_config)?
            } else {
                String::from("")
            };
        let printing_cumulated_flowrates_key = String::from("PRINTING CUMULATED FLOWRATES");
        let printing_cumulated_flowrates = if let Some(printing_cumulated_flowrates_config) =
            config.get(&printing_cumulated_flowrates_key)
        {
            bool::try_from(printing_cumulated_flowrates_config)?
        } else {
            false
        };
        let sections_input_file_key = String::from("SECTIONS INPUT FILE");
        let sections_input_file =
            if let Some(sections_input_file_config) = config.get(&sections_input_file_key) {
                String::try_from(sections_input_file_config)?
            } else {
                String::from("")
            };
        let sections_output_file_key = String::from("SECTIONS OUTPUT FILE");
        let sections_output_file =
            if let Some(sections_output_file_config) = config.get(&sections_output_file_key) {
                String::try_from(sections_output_file_config)?
            } else {
                String::from("")
            };

        Ok(Self {
            compatible_computation_of_fluxes,
            control_sections,
            fluxline,
            fluxline_input_file,
            printing_cumulated_flowrates,
            sections_input_file,
            sections_output_file,
        })
    }
}
