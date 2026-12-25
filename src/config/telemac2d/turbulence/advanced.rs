//! # Config entries for section Telemac2d / turbulence / advanced
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

pub struct Advanced {
    pub advection_of_k_and_epsilon: bool,
    pub information_about_k_epsilon_model: bool,
    pub mixing_length_model_coefficients: f64,
    pub non_dimensional_dispersion_coefficients: f64,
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
        let advection_of_k_and_epsilon_config = config.get(&advection_of_k_and_epsilon_key).ok_or(
            ConfigImportErrors::MissingValue {
                key: advection_of_k_and_epsilon_key,
            },
        )?;
        let advection_of_k_and_epsilon = bool::try_from(advection_of_k_and_epsilon_config)?;
        let information_about_k_epsilon_model_key =
            String::from("INFORMATION ABOUT K-EPSILON MODEL");
        let information_about_k_epsilon_model_config = config
            .get(&information_about_k_epsilon_model_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: information_about_k_epsilon_model_key,
            })?;
        let information_about_k_epsilon_model =
            bool::try_from(information_about_k_epsilon_model_config)?;
        let mixing_length_model_coefficients_key = String::from("MIXING LENGTH MODEL COEFFICIENTS");
        let mixing_length_model_coefficients_config = config
            .get(&mixing_length_model_coefficients_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: mixing_length_model_coefficients_key,
            })?;
        let mixing_length_model_coefficients =
            f64::try_from(mixing_length_model_coefficients_config)?;
        let non_dimensional_dispersion_coefficients_key =
            String::from("NON-DIMENSIONAL DISPERSION COEFFICIENTS");
        let non_dimensional_dispersion_coefficients_config = config
            .get(&non_dimensional_dispersion_coefficients_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: non_dimensional_dispersion_coefficients_key,
            })?;
        let non_dimensional_dispersion_coefficients =
            f64::try_from(non_dimensional_dispersion_coefficients_config)?;
        let scheme_for_advection_of_k_epsilon_key =
            String::from("SCHEME FOR ADVECTION OF K-EPSILON");
        let scheme_for_advection_of_k_epsilon_config = config
            .get(&scheme_for_advection_of_k_epsilon_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: scheme_for_advection_of_k_epsilon_key,
            })?;
        let scheme_for_advection_of_k_epsilon =
            SchemeForAdvectionOfKEpsilon::try_from(scheme_for_advection_of_k_epsilon_config)?;
        let scheme_option_for_advection_of_k_epsilon_key =
            String::from("SCHEME OPTION FOR ADVECTION OF K-EPSILON");
        let scheme_option_for_advection_of_k_epsilon_config = config
            .get(&scheme_option_for_advection_of_k_epsilon_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: scheme_option_for_advection_of_k_epsilon_key,
            })?;
        let scheme_option_for_advection_of_k_epsilon =
            i64::try_from(scheme_option_for_advection_of_k_epsilon_config)?;
        let turbulence_regime_for_solid_boundaries_key =
            String::from("TURBULENCE REGIME FOR SOLID BOUNDARIES");
        let turbulence_regime_for_solid_boundaries_config = config
            .get(&turbulence_regime_for_solid_boundaries_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: turbulence_regime_for_solid_boundaries_key,
            })?;
        let turbulence_regime_for_solid_boundaries = TurbulenceRegimeForSolidBoundaries::try_from(
            turbulence_regime_for_solid_boundaries_config,
        )?;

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

impl TryFrom<&ConfigValue> for SchemeForAdvectionOfKEpsilon {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => match value {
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
                    value: config.clone(),
                }),
            },
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "Integer".into(),
            }),
        }
    }
}

pub enum TurbulenceRegimeForSolidBoundaries {
    /// "smooth"
    Smooth = 1,
    /// "rough"
    Rough = 2,
}

impl TryFrom<&ConfigValue> for TurbulenceRegimeForSolidBoundaries {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => match value {
                1 => Ok(TurbulenceRegimeForSolidBoundaries::Smooth),
                2 => Ok(TurbulenceRegimeForSolidBoundaries::Rough),
                _ => Err(ConfigImportErrors::UnsupportedValue {
                    value: config.clone(),
                }),
            },
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "Integer".into(),
            }),
        }
    }
}
