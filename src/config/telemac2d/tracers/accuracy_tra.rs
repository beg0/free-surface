//! # Config entries for section Telemac2d / tracers / accuracy_tra
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

#[derive(Debug)]
pub struct AccuracyTra {
    pub accuracy_for_diffusion_of_tracers: f64,
    pub maximum_number_of_iterations_for_diffusion_of_tracers: i64,
}

impl AccuracyTra {
    /// Create a AccuracyTra from a [casfile]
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
    /// let cfg = AccuracyTra::try_from_config(casfile).unwrap();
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
        let accuracy_for_diffusion_of_tracers_key =
            String::from("ACCURACY FOR DIFFUSION OF TRACERS");
        let accuracy_for_diffusion_of_tracers =
            if let Some(accuracy_for_diffusion_of_tracers_config) =
                config.get(&accuracy_for_diffusion_of_tracers_key)
            {
                f64::try_from(accuracy_for_diffusion_of_tracers_config)?
            } else {
                0.000001_f64
            };
        let maximum_number_of_iterations_for_diffusion_of_tracers_key =
            String::from("MAXIMUM NUMBER OF ITERATIONS FOR DIFFUSION OF TRACERS");
        let maximum_number_of_iterations_for_diffusion_of_tracers =
            if let Some(maximum_number_of_iterations_for_diffusion_of_tracers_config) =
                config.get(&maximum_number_of_iterations_for_diffusion_of_tracers_key)
            {
                i64::try_from(maximum_number_of_iterations_for_diffusion_of_tracers_config)?
            } else {
                60_i64
            };

        Ok(Self {
            accuracy_for_diffusion_of_tracers,
            maximum_number_of_iterations_for_diffusion_of_tracers,
        })
    }
}
