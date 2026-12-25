//! # Config entries for section Telemac2d / numerical_parameters / automatic_differentiation
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

pub struct AutomaticDifferentiation {
    pub ad_linear_solver_derivative_convergence: bool,
    pub ad_linear_solver_reset_derivatives: bool,
    pub ad_names_of_derivatives: String,
    pub ad_number_of_derivatives: i64,
    pub ad_symbolic_linear_solver: bool,
}

impl AutomaticDifferentiation {
    /// Create a AutomaticDifferentiation from a [casfile]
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
    /// let cfg = AutomaticDifferentiation::try_from_config(casfile).unwrap();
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
        let ad_linear_solver_derivative_convergence_key =
            String::from("AD LINEAR SOLVER DERIVATIVE CONVERGENCE");
        let ad_linear_solver_derivative_convergence_config = config
            .get(&ad_linear_solver_derivative_convergence_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: ad_linear_solver_derivative_convergence_key,
            })?;
        let ad_linear_solver_derivative_convergence =
            bool::try_from(ad_linear_solver_derivative_convergence_config)?;
        let ad_linear_solver_reset_derivatives_key =
            String::from("AD LINEAR SOLVER RESET DERIVATIVES");
        let ad_linear_solver_reset_derivatives_config = config
            .get(&ad_linear_solver_reset_derivatives_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: ad_linear_solver_reset_derivatives_key,
            })?;
        let ad_linear_solver_reset_derivatives =
            bool::try_from(ad_linear_solver_reset_derivatives_config)?;
        let ad_names_of_derivatives_key = String::from("AD NAMES OF DERIVATIVES");
        let ad_names_of_derivatives_config =
            config
                .get(&ad_names_of_derivatives_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: ad_names_of_derivatives_key,
                })?;
        let ad_names_of_derivatives = String::try_from(ad_names_of_derivatives_config)?;
        let ad_number_of_derivatives_key = String::from("AD NUMBER OF DERIVATIVES");
        let ad_number_of_derivatives_config =
            config
                .get(&ad_number_of_derivatives_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: ad_number_of_derivatives_key,
                })?;
        let ad_number_of_derivatives = i64::try_from(ad_number_of_derivatives_config)?;
        let ad_symbolic_linear_solver_key = String::from("AD SYMBOLIC LINEAR SOLVER");
        let ad_symbolic_linear_solver_config =
            config
                .get(&ad_symbolic_linear_solver_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: ad_symbolic_linear_solver_key,
                })?;
        let ad_symbolic_linear_solver = bool::try_from(ad_symbolic_linear_solver_config)?;

        Ok(Self {
            ad_linear_solver_derivative_convergence,
            ad_linear_solver_reset_derivatives,
            ad_names_of_derivatives,
            ad_number_of_derivatives,
            ad_symbolic_linear_solver,
        })
    }
}
