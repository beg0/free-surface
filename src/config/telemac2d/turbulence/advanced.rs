//! # Config entries for section Telemac2d / turbulence / advanced
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

#[derive(Debug)]
pub struct Advanced {
    pub advection_of_k_and_epsilon: bool,
    pub information_about_k_epsilon_model: bool,
    pub mixing_length_model_coefficients: Vec<f64>,
    pub non_dimensional_dispersion_coefficients: Vec<f64>,
    pub scheme_for_advection_of_k_epsilon: SchemeForAdvectionOfKEpsilon,
    pub scheme_option_for_advection_of_k_epsilon: i64,
    pub turbulence_regime_for_solid_boundaries: TurbulenceRegimeForSolidBoundaries,
}

impl Advanced {
    /// Create a Advanced from a [casfile]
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
    /// let cfg = Advanced::try_from_config(casfile).unwrap();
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
        let advection_of_k_and_epsilon_key = String::from("ADVECTION OF K AND EPSILON");
        let advection_of_k_and_epsilon = if let Some(advection_of_k_and_epsilon_config) =
            config.get(&advection_of_k_and_epsilon_key)
        {
            bool::try_from(advection_of_k_and_epsilon_config)?
        } else {
            true
        };
        let information_about_k_epsilon_model_key =
            String::from("INFORMATION ABOUT K-EPSILON MODEL");
        let information_about_k_epsilon_model =
            if let Some(information_about_k_epsilon_model_config) =
                config.get(&information_about_k_epsilon_model_key)
            {
                bool::try_from(information_about_k_epsilon_model_config)?
            } else {
                true
            };
        let mixing_length_model_coefficients_key = String::from("MIXING LENGTH MODEL COEFFICIENTS");
        let mixing_length_model_coefficients =
            if let Some(mixing_length_model_coefficients_config) =
                config.get(&mixing_length_model_coefficients_key)
            {
                Vec::<f64>::try_from(mixing_length_model_coefficients_config)?
            } else {
                vec![0.1066667, 0.0666667]
            };
        let non_dimensional_dispersion_coefficients_key =
            String::from("NON-DIMENSIONAL DISPERSION COEFFICIENTS");
        let non_dimensional_dispersion_coefficients =
            if let Some(non_dimensional_dispersion_coefficients_config) =
                config.get(&non_dimensional_dispersion_coefficients_key)
            {
                Vec::<f64>::try_from(non_dimensional_dispersion_coefficients_config)?
            } else {
                vec![6.0, 0.6]
            };
        let scheme_for_advection_of_k_epsilon_key =
            String::from("SCHEME FOR ADVECTION OF K-EPSILON");
        let scheme_for_advection_of_k_epsilon =
            if let Some(scheme_for_advection_of_k_epsilon_config) =
                config.get(&scheme_for_advection_of_k_epsilon_key)
            {
                SchemeForAdvectionOfKEpsilon::try_from(scheme_for_advection_of_k_epsilon_config)?
            } else {
                SchemeForAdvectionOfKEpsilon::try_from(1)?
            };
        let scheme_option_for_advection_of_k_epsilon_key =
            String::from("SCHEME OPTION FOR ADVECTION OF K-EPSILON");
        let scheme_option_for_advection_of_k_epsilon =
            if let Some(scheme_option_for_advection_of_k_epsilon_config) =
                config.get(&scheme_option_for_advection_of_k_epsilon_key)
            {
                i64::try_from(scheme_option_for_advection_of_k_epsilon_config)?
            } else {
                1_i64
            };
        let turbulence_regime_for_solid_boundaries_key =
            String::from("TURBULENCE REGIME FOR SOLID BOUNDARIES");
        let turbulence_regime_for_solid_boundaries =
            if let Some(turbulence_regime_for_solid_boundaries_config) =
                config.get(&turbulence_regime_for_solid_boundaries_key)
            {
                TurbulenceRegimeForSolidBoundaries::try_from(
                    turbulence_regime_for_solid_boundaries_config,
                )?
            } else {
                TurbulenceRegimeForSolidBoundaries::try_from(2)?
            };

        Ok(Self {
            advection_of_k_and_epsilon,
            information_about_k_epsilon_model,
            mixing_length_model_coefficients,
            non_dimensional_dispersion_coefficients,
            scheme_for_advection_of_k_epsilon,
            scheme_option_for_advection_of_k_epsilon,
            turbulence_regime_for_solid_boundaries,
        })
    }
}
#[derive(Debug)]
pub enum SchemeForAdvectionOfKEpsilon {
    /// "NO ADVECTION"
    NoAdvection = 0,
    /// "CHARACTERISTICS"
    Characteristics = 1,
    /// "EXPLICIT + SUPG"
    ExplicitPlusSupg = 2,
    /// "EXPLICIT LEO POSTMA"
    ExplicitLeoPostma = 3,
    /// "EXPLICIT + MURD SCHEME N"
    ExplicitPlusMurdSchemeN = 4,
    /// "EXPLICIT + MURD SCHEME PSI"
    ExplicitPlusMurdSchemePsi = 5,
    /// "LEO POSTMA FOR TIDAL FLATS"
    LeoPostmaForTidalFlats = 13,
    /// "N-SCHEME FOR TIDAL FLATS"
    NSchemeForTidalFlats = 14,
    /// "ERIA SCHEME FOR TIDAL FLATS"
    EriaSchemeForTidalFlats = 15,
}

impl TryFrom<i64> for SchemeForAdvectionOfKEpsilon {
    type Error = ConfigImportErrors;
    fn try_from(value: i64) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(SchemeForAdvectionOfKEpsilon::NoAdvection),
            1 => Ok(SchemeForAdvectionOfKEpsilon::Characteristics),
            2 => Ok(SchemeForAdvectionOfKEpsilon::ExplicitPlusSupg),
            3 => Ok(SchemeForAdvectionOfKEpsilon::ExplicitLeoPostma),
            4 => Ok(SchemeForAdvectionOfKEpsilon::ExplicitPlusMurdSchemeN),
            5 => Ok(SchemeForAdvectionOfKEpsilon::ExplicitPlusMurdSchemePsi),
            13 => Ok(SchemeForAdvectionOfKEpsilon::LeoPostmaForTidalFlats),
            14 => Ok(SchemeForAdvectionOfKEpsilon::NSchemeForTidalFlats),
            15 => Ok(SchemeForAdvectionOfKEpsilon::EriaSchemeForTidalFlats),
            _ => Err(ConfigImportErrors::UnsupportedValue {
                value: ConfigValue::from(value),
            }),
        }
    }
}
impl TryFrom<&ConfigValue> for SchemeForAdvectionOfKEpsilon {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => SchemeForAdvectionOfKEpsilon::try_from(*value),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "Integer".into(),
            }),
        }
    }
}

impl TryFrom<&ConfigValue> for Vec<SchemeForAdvectionOfKEpsilon> {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::IntegerCollection(values) => values
                .iter()
                .map(|value| SchemeForAdvectionOfKEpsilon::try_from(*value))
                .collect(),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "IntegerCollection".into(),
            }),
        }
    }
}

#[derive(Debug)]
pub enum TurbulenceRegimeForSolidBoundaries {
    /// "smooth"
    Smooth = 1,
    /// "rough"
    Rough = 2,
}

impl TryFrom<i64> for TurbulenceRegimeForSolidBoundaries {
    type Error = ConfigImportErrors;
    fn try_from(value: i64) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(TurbulenceRegimeForSolidBoundaries::Smooth),
            2 => Ok(TurbulenceRegimeForSolidBoundaries::Rough),
            _ => Err(ConfigImportErrors::UnsupportedValue {
                value: ConfigValue::from(value),
            }),
        }
    }
}
impl TryFrom<&ConfigValue> for TurbulenceRegimeForSolidBoundaries {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => TurbulenceRegimeForSolidBoundaries::try_from(*value),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "Integer".into(),
            }),
        }
    }
}

impl TryFrom<&ConfigValue> for Vec<TurbulenceRegimeForSolidBoundaries> {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::IntegerCollection(values) => values
                .iter()
                .map(|value| TurbulenceRegimeForSolidBoundaries::try_from(*value))
                .collect(),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "IntegerCollection".into(),
            }),
        }
    }
}
