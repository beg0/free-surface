//! # Config entries for section Telemac2d / general_parameters / time
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

#[derive(Debug)]
pub struct Time {
    pub control_of_limits: bool,
    pub desired_courant_number: f64,
    pub desired_fourier_number: f64,
    pub duration: f64,
    pub limit_values: Vec<f64>,
    pub number_of_time_steps: i64,
    pub original_date_of_time: Vec<i64>,
    pub original_hour_of_time: Vec<i64>,
    pub stop_criteria: Vec<f64>,
    pub stop_if_a_steady_state_is_reached: bool,
    pub time_step: f64,
    pub variable_time_step: bool,
}

impl Time {
    /// Create a Time from a [casfile]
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
    /// let cfg = Time::try_from_config(casfile).unwrap();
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
        let control_of_limits_key = String::from("CONTROL OF LIMITS");
        let control_of_limits =
            if let Some(control_of_limits_config) = config.get(&control_of_limits_key) {
                bool::try_from(control_of_limits_config)?
            } else {
                false
            };
        let desired_courant_number_key = String::from("DESIRED COURANT NUMBER");
        let desired_courant_number =
            if let Some(desired_courant_number_config) = config.get(&desired_courant_number_key) {
                f64::try_from(desired_courant_number_config)?
            } else {
                1_f64
            };
        let desired_fourier_number_key = String::from("DESIRED FOURIER NUMBER");
        let desired_fourier_number =
            if let Some(desired_fourier_number_config) = config.get(&desired_fourier_number_key) {
                f64::try_from(desired_fourier_number_config)?
            } else {
                1_f64
            };
        let duration_key = String::from("DURATION");
        let duration = if let Some(duration_config) = config.get(&duration_key) {
            f64::try_from(duration_config)?
        } else {
            0_f64
        };
        let limit_values_key = String::from("LIMIT VALUES");
        let limit_values = if let Some(limit_values_config) = config.get(&limit_values_key) {
            Vec::<f64>::try_from(limit_values_config)?
        } else {
            vec![
                -1000.0, 9000.0, -1000.0, 1000.0, -1000.0, 1000.0, -1000.0, 1000.0,
            ]
        };
        let number_of_time_steps_key = String::from("NUMBER OF TIME STEPS");
        let number_of_time_steps =
            if let Some(number_of_time_steps_config) = config.get(&number_of_time_steps_key) {
                i64::try_from(number_of_time_steps_config)?
            } else {
                1_i64
            };
        let original_date_of_time_key = String::from("ORIGINAL DATE OF TIME");
        let original_date_of_time =
            if let Some(original_date_of_time_config) = config.get(&original_date_of_time_key) {
                Vec::<i64>::try_from(original_date_of_time_config)?
            } else {
                vec![1900, 1, 1]
            };
        let original_hour_of_time_key = String::from("ORIGINAL HOUR OF TIME");
        let original_hour_of_time =
            if let Some(original_hour_of_time_config) = config.get(&original_hour_of_time_key) {
                Vec::<i64>::try_from(original_hour_of_time_config)?
            } else {
                vec![0, 0, 0]
            };
        let stop_criteria_key = String::from("STOP CRITERIA");
        let stop_criteria = if let Some(stop_criteria_config) = config.get(&stop_criteria_key) {
            Vec::<f64>::try_from(stop_criteria_config)?
        } else {
            vec![0.0001, 0.0001, 0.0001]
        };
        let stop_if_a_steady_state_is_reached_key =
            String::from("STOP IF A STEADY STATE IS REACHED");
        let stop_if_a_steady_state_is_reached =
            if let Some(stop_if_a_steady_state_is_reached_config) =
                config.get(&stop_if_a_steady_state_is_reached_key)
            {
                bool::try_from(stop_if_a_steady_state_is_reached_config)?
            } else {
                false
            };
        let time_step_key = String::from("TIME STEP");
        let time_step = if let Some(time_step_config) = config.get(&time_step_key) {
            f64::try_from(time_step_config)?
        } else {
            1_f64
        };
        let variable_time_step_key = String::from("VARIABLE TIME-STEP");
        let variable_time_step =
            if let Some(variable_time_step_config) = config.get(&variable_time_step_key) {
                bool::try_from(variable_time_step_config)?
            } else {
                false
            };

        Ok(Self {
            control_of_limits,
            desired_courant_number,
            desired_fourier_number,
            duration,
            limit_values,
            number_of_time_steps,
            original_date_of_time,
            original_hour_of_time,
            stop_criteria,
            stop_if_a_steady_state_is_reached,
            time_step,
            variable_time_step,
        })
    }
}
