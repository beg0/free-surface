//! # Config entries for section Telemac2d / tracers / numerical
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

#[derive(Debug)]
pub struct Numerical {
    pub advection_of_tracers: bool,
    pub coefficient_for_diffusion_of_tracers: f64,
    pub diffusion_of_tracers: bool,
    pub implicitation_coefficient_of_tracers: f64,
    pub mass_lumping_on_tracers: f64,
    pub option_for_the_diffusion_of_tracers: OptionForTheDiffusionOfTracers,
    pub scheme_for_advection_of_tracers: SchemeForAdvectionOfTracers,
    pub scheme_option_for_advection_of_tracers: i64,
}

impl Numerical {
    /// Create a Numerical from a [casfile]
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
    /// let cfg = Numerical::try_from_config(casfile).unwrap();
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
        let advection_of_tracers_key = String::from("ADVECTION OF TRACERS");
        let advection_of_tracers =
            if let Some(advection_of_tracers_config) = config.get(&advection_of_tracers_key) {
                bool::try_from(advection_of_tracers_config)?
            } else {
                true
            };
        let coefficient_for_diffusion_of_tracers_key =
            String::from("COEFFICIENT FOR DIFFUSION OF TRACERS");
        let coefficient_for_diffusion_of_tracers =
            if let Some(coefficient_for_diffusion_of_tracers_config) =
                config.get(&coefficient_for_diffusion_of_tracers_key)
            {
                f64::try_from(coefficient_for_diffusion_of_tracers_config)?
            } else {
                0.000001_f64
            };
        let diffusion_of_tracers_key = String::from("DIFFUSION OF TRACERS");
        let diffusion_of_tracers =
            if let Some(diffusion_of_tracers_config) = config.get(&diffusion_of_tracers_key) {
                bool::try_from(diffusion_of_tracers_config)?
            } else {
                true
            };
        let implicitation_coefficient_of_tracers_key =
            String::from("IMPLICITATION COEFFICIENT OF TRACERS");
        let implicitation_coefficient_of_tracers =
            if let Some(implicitation_coefficient_of_tracers_config) =
                config.get(&implicitation_coefficient_of_tracers_key)
            {
                f64::try_from(implicitation_coefficient_of_tracers_config)?
            } else {
                0.6_f64
            };
        let mass_lumping_on_tracers_key = String::from("MASS-LUMPING ON TRACERS");
        let mass_lumping_on_tracers = if let Some(mass_lumping_on_tracers_config) =
            config.get(&mass_lumping_on_tracers_key)
        {
            f64::try_from(mass_lumping_on_tracers_config)?
        } else {
            0_f64
        };
        let option_for_the_diffusion_of_tracers_key =
            String::from("OPTION FOR THE DIFFUSION OF TRACERS");
        let option_for_the_diffusion_of_tracers =
            if let Some(option_for_the_diffusion_of_tracers_config) =
                config.get(&option_for_the_diffusion_of_tracers_key)
            {
                OptionForTheDiffusionOfTracers::try_from(
                    option_for_the_diffusion_of_tracers_config,
                )?
            } else {
                OptionForTheDiffusionOfTracers::try_from(1)?
            };
        let scheme_for_advection_of_tracers_key = String::from("SCHEME FOR ADVECTION OF TRACERS");
        let scheme_for_advection_of_tracers = if let Some(scheme_for_advection_of_tracers_config) =
            config.get(&scheme_for_advection_of_tracers_key)
        {
            SchemeForAdvectionOfTracers::try_from(scheme_for_advection_of_tracers_config)?
        } else {
            SchemeForAdvectionOfTracers::try_from(1)?
        };
        let scheme_option_for_advection_of_tracers_key =
            String::from("SCHEME OPTION FOR ADVECTION OF TRACERS");
        let scheme_option_for_advection_of_tracers =
            if let Some(scheme_option_for_advection_of_tracers_config) =
                config.get(&scheme_option_for_advection_of_tracers_key)
            {
                i64::try_from(scheme_option_for_advection_of_tracers_config)?
            } else {
                1_i64
            };

        Ok(Self {
            advection_of_tracers,
            coefficient_for_diffusion_of_tracers,
            diffusion_of_tracers,
            implicitation_coefficient_of_tracers,
            mass_lumping_on_tracers,
            option_for_the_diffusion_of_tracers,
            scheme_for_advection_of_tracers,
            scheme_option_for_advection_of_tracers,
        })
    }
}
#[derive(Debug)]
pub enum OptionForTheDiffusionOfTracers {
    /// "div( nu grad(T) )"
    DivNuGradT = 1,
    /// "1/h div ( h nu grad(T)"
    InverseOfhDivHNuGradT = 2,
}

impl TryFrom<i64> for OptionForTheDiffusionOfTracers {
    type Error = ConfigImportErrors;
    fn try_from(value: i64) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(OptionForTheDiffusionOfTracers::DivNuGradT),
            2 => Ok(OptionForTheDiffusionOfTracers::InverseOfhDivHNuGradT),
            _ => Err(ConfigImportErrors::UnsupportedValue {
                value: ConfigValue::from(value),
            }),
        }
    }
}
impl TryFrom<&ConfigValue> for OptionForTheDiffusionOfTracers {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => OptionForTheDiffusionOfTracers::try_from(*value),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "Integer".into(),
            }),
        }
    }
}

impl TryFrom<&ConfigValue> for Vec<OptionForTheDiffusionOfTracers> {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::IntegerCollection(values) => values
                .iter()
                .map(|value| OptionForTheDiffusionOfTracers::try_from(*value))
                .collect(),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "IntegerCollection".into(),
            }),
        }
    }
}

#[derive(Debug)]
pub enum SchemeForAdvectionOfTracers {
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

impl TryFrom<i64> for SchemeForAdvectionOfTracers {
    type Error = ConfigImportErrors;
    fn try_from(value: i64) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(SchemeForAdvectionOfTracers::NoAdvection),
            1 => Ok(SchemeForAdvectionOfTracers::Characteristics),
            2 => Ok(SchemeForAdvectionOfTracers::ExplicitPlusSupg),
            3 => Ok(SchemeForAdvectionOfTracers::ExplicitLeoPostma),
            4 => Ok(SchemeForAdvectionOfTracers::ExplicitPlusMurdSchemeN),
            5 => Ok(SchemeForAdvectionOfTracers::ExplicitPlusMurdSchemePsi),
            13 => Ok(SchemeForAdvectionOfTracers::LeoPostmaForTidalFlats),
            14 => Ok(SchemeForAdvectionOfTracers::NSchemeForTidalFlats),
            15 => Ok(SchemeForAdvectionOfTracers::EriaSchemeForTidalFlats),
            _ => Err(ConfigImportErrors::UnsupportedValue {
                value: ConfigValue::from(value),
            }),
        }
    }
}
impl TryFrom<&ConfigValue> for SchemeForAdvectionOfTracers {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => SchemeForAdvectionOfTracers::try_from(*value),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "Integer".into(),
            }),
        }
    }
}

impl TryFrom<&ConfigValue> for Vec<SchemeForAdvectionOfTracers> {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::IntegerCollection(values) => values
                .iter()
                .map(|value| SchemeForAdvectionOfTracers::try_from(*value))
                .collect(),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "IntegerCollection".into(),
            }),
        }
    }
}
