//! # Config entries for section Telemac2d / tidal_flats_info
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

#[derive(Debug)]
pub struct TidalFlatsInfo {
    pub h_clipping: bool,
    pub minimum_value_of_depth: f64,
    pub option_for_the_treatment_of_tidal_flats: OptionForTheTreatmentOfTidalFlats,
    pub threshold_depth_for_receding_procedure: f64,
    pub threshold_for_negative_depths: f64,
    pub tidal_flats: bool,
    pub treatment_of_negative_depths: TreatmentOfNegativeDepths,
}

impl TidalFlatsInfo {
    /// Create a TidalFlatsInfo from a [casfile]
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
    /// let cfg = TidalFlatsInfo::try_from_config(casfile).unwrap();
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
        let h_clipping_key = String::from("H CLIPPING");
        let h_clipping = if let Some(h_clipping_config) = config.get(&h_clipping_key) {
            bool::try_from(h_clipping_config)?
        } else {
            false
        };
        let minimum_value_of_depth_key = String::from("MINIMUM VALUE OF DEPTH");
        let minimum_value_of_depth =
            if let Some(minimum_value_of_depth_config) = config.get(&minimum_value_of_depth_key) {
                f64::try_from(minimum_value_of_depth_config)?
            } else {
                0_f64
            };
        let option_for_the_treatment_of_tidal_flats_key =
            String::from("OPTION FOR THE TREATMENT OF TIDAL FLATS");
        let option_for_the_treatment_of_tidal_flats =
            if let Some(option_for_the_treatment_of_tidal_flats_config) =
                config.get(&option_for_the_treatment_of_tidal_flats_key)
            {
                OptionForTheTreatmentOfTidalFlats::try_from(
                    option_for_the_treatment_of_tidal_flats_config,
                )?
            } else {
                OptionForTheTreatmentOfTidalFlats::try_from(1)?
            };
        let threshold_depth_for_receding_procedure_key =
            String::from("THRESHOLD DEPTH FOR RECEDING PROCEDURE");
        let threshold_depth_for_receding_procedure =
            if let Some(threshold_depth_for_receding_procedure_config) =
                config.get(&threshold_depth_for_receding_procedure_key)
            {
                f64::try_from(threshold_depth_for_receding_procedure_config)?
            } else {
                0_f64
            };
        let threshold_for_negative_depths_key = String::from("THRESHOLD FOR NEGATIVE DEPTHS");
        let threshold_for_negative_depths = if let Some(threshold_for_negative_depths_config) =
            config.get(&threshold_for_negative_depths_key)
        {
            f64::try_from(threshold_for_negative_depths_config)?
        } else {
            0_f64
        };
        let tidal_flats_key = String::from("TIDAL FLATS");
        let tidal_flats = if let Some(tidal_flats_config) = config.get(&tidal_flats_key) {
            bool::try_from(tidal_flats_config)?
        } else {
            true
        };
        let treatment_of_negative_depths_key = String::from("TREATMENT OF NEGATIVE DEPTHS");
        let treatment_of_negative_depths = if let Some(treatment_of_negative_depths_config) =
            config.get(&treatment_of_negative_depths_key)
        {
            TreatmentOfNegativeDepths::try_from(treatment_of_negative_depths_config)?
        } else {
            TreatmentOfNegativeDepths::try_from(1)?
        };

        Ok(Self {
            h_clipping,
            minimum_value_of_depth,
            option_for_the_treatment_of_tidal_flats,
            threshold_depth_for_receding_procedure,
            threshold_for_negative_depths,
            tidal_flats,
            treatment_of_negative_depths,
        })
    }
}
#[derive(Debug)]
pub enum OptionForTheTreatmentOfTidalFlats {
    /// "EQUATIONS SOLVED EVERYWHERE WITH CORRECTION ON TIDAL FLATS"
    EquationsSolvedEverywhereWithCorrectionOnTidalFlats = 1,
    /// "DRY ELEMENTS FROZEN"
    DryElementsFrozen = 2,
    /// "LIKE 1 BUT WITH POROSITY (DEFINA METHOD)"
    Like1ButWithPorosityDefinaMethod = 3,
}

impl TryFrom<i64> for OptionForTheTreatmentOfTidalFlats {
    type Error = ConfigImportErrors;
    fn try_from(value: i64) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(OptionForTheTreatmentOfTidalFlats::EquationsSolvedEverywhereWithCorrectionOnTidalFlats),
            2 => Ok(OptionForTheTreatmentOfTidalFlats::DryElementsFrozen),
            3 => Ok(OptionForTheTreatmentOfTidalFlats::Like1ButWithPorosityDefinaMethod),
            _ => Err(ConfigImportErrors::UnsupportedValue {
                value: ConfigValue::from(value),
            }),
        }
    }
}
impl TryFrom<&ConfigValue> for OptionForTheTreatmentOfTidalFlats {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => OptionForTheTreatmentOfTidalFlats::try_from(*value),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "Integer".into(),
            }),
        }
    }
}

impl TryFrom<&ConfigValue> for Vec<OptionForTheTreatmentOfTidalFlats> {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::IntegerCollection(values) => values
                .iter()
                .map(|value| OptionForTheTreatmentOfTidalFlats::try_from(*value))
                .collect(),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "IntegerCollection".into(),
            }),
        }
    }
}

#[derive(Debug)]
pub enum TreatmentOfNegativeDepths {
    /// "NO TREATMENT"
    NoTreatment = 0,
    /// "SMOOTHING"
    Smoothing = 1,
    /// "FLUX CONTROL"
    FluxControl = 2,
    /// "FLUX CONTROL (ERIA)"
    FluxControlEria = 3,
}

impl TryFrom<i64> for TreatmentOfNegativeDepths {
    type Error = ConfigImportErrors;
    fn try_from(value: i64) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(TreatmentOfNegativeDepths::NoTreatment),
            1 => Ok(TreatmentOfNegativeDepths::Smoothing),
            2 => Ok(TreatmentOfNegativeDepths::FluxControl),
            3 => Ok(TreatmentOfNegativeDepths::FluxControlEria),
            _ => Err(ConfigImportErrors::UnsupportedValue {
                value: ConfigValue::from(value),
            }),
        }
    }
}
impl TryFrom<&ConfigValue> for TreatmentOfNegativeDepths {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => TreatmentOfNegativeDepths::try_from(*value),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "Integer".into(),
            }),
        }
    }
}

impl TryFrom<&ConfigValue> for Vec<TreatmentOfNegativeDepths> {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::IntegerCollection(values) => values
                .iter()
                .map(|value| TreatmentOfNegativeDepths::try_from(*value))
                .collect(),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "IntegerCollection".into(),
            }),
        }
    }
}
