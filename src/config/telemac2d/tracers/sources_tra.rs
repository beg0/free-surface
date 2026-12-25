//! # Config entries for section Telemac2d / tracers / sources_tra
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

#[derive(Debug)]
pub struct SourcesTra {
    pub values_of_the_tracers_at_the_sources: f64,
}

impl SourcesTra {
    /// Create a SourcesTra from a [casfile]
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
    /// let cfg = SourcesTra::try_from_config(casfile).unwrap();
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
        let values_of_the_tracers_at_the_sources_key =
            String::from("VALUES OF THE TRACERS AT THE SOURCES");
        let values_of_the_tracers_at_the_sources =
            if let Some(values_of_the_tracers_at_the_sources_config) =
                config.get(&values_of_the_tracers_at_the_sources_key)
            {
                f64::try_from(values_of_the_tracers_at_the_sources_config)?
            } else {
                return Err(ConfigImportErrors::MissingValue {
                    key: values_of_the_tracers_at_the_sources_key,
                });
            };

        Ok(Self {
            values_of_the_tracers_at_the_sources,
        })
    }
}
