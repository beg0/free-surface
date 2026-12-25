//! # Config entries for section Telemac2d / computation_environment / output_files / fourier
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

pub struct Fourier {
    pub fourier_analysis_periods: f64,
    pub time_range_for_fourier_analysis: f64,
}

impl Fourier {
    /// Create a Fourier from a [casfile]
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
    /// let cfg = Fourier::try_from_config(casfile).unwrap();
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
        let fourier_analysis_periods_key = String::from("FOURIER ANALYSIS PERIODS");
        let fourier_analysis_periods_config =
            config
                .get(&fourier_analysis_periods_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: fourier_analysis_periods_key,
                })?;
        let fourier_analysis_periods = f64::try_from(fourier_analysis_periods_config)?;
        let time_range_for_fourier_analysis_key = String::from("TIME RANGE FOR FOURIER ANALYSIS");
        let time_range_for_fourier_analysis_config = config
            .get(&time_range_for_fourier_analysis_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: time_range_for_fourier_analysis_key,
            })?;
        let time_range_for_fourier_analysis =
            f64::try_from(time_range_for_fourier_analysis_config)?;

        Ok(Self {
            fourier_analysis_periods,
            time_range_for_fourier_analysis,
        })
    }
}
