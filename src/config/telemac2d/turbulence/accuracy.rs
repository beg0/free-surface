//! # Config entries for section Telemac2d / turbulence / accuracy
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

pub struct Accuracy {
    pub accuracy_of_epsilon: f64,
    pub accuracy_of_k: f64,
    pub maximum_number_of_iterations_for_k_and_epsilon: i64,
}

impl Accuracy {
    /// Create a Accuracy from a [casfile]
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
    /// let cfg = Accuracy::try_from_config(casfile).unwrap();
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
        let accuracy_of_epsilon_key = String::from("ACCURACY OF EPSILON");
        let accuracy_of_epsilon_config =
            config
                .get(&accuracy_of_epsilon_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: accuracy_of_epsilon_key,
                })?;
        let accuracy_of_epsilon = f64::try_from(accuracy_of_epsilon_config)?;
        let accuracy_of_k_key = String::from("ACCURACY OF K");
        let accuracy_of_k_config =
            config
                .get(&accuracy_of_k_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: accuracy_of_k_key,
                })?;
        let accuracy_of_k = f64::try_from(accuracy_of_k_config)?;
        let maximum_number_of_iterations_for_k_and_epsilon_key =
            String::from("MAXIMUM NUMBER OF ITERATIONS FOR K AND EPSILON");
        let maximum_number_of_iterations_for_k_and_epsilon_config = config
            .get(&maximum_number_of_iterations_for_k_and_epsilon_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: maximum_number_of_iterations_for_k_and_epsilon_key,
            })?;
        let maximum_number_of_iterations_for_k_and_epsilon =
            i64::try_from(maximum_number_of_iterations_for_k_and_epsilon_config)?;

        Ok(Self {
            accuracy_of_epsilon,
            accuracy_of_k,
            maximum_number_of_iterations_for_k_and_epsilon,
        })
    }
}
