//! # Config entries for section Telemac2d / hydro / physical_parameters_hydro
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

pub mod advanced_phy;
pub mod estimation;
pub mod friction;
pub mod meteorology;
pub mod non_newtonian;
pub mod sources;
pub mod water_quality_info;
pub mod wave;
use advanced_phy::AdvancedPhy;
use estimation::Estimation;
use friction::Friction;
use meteorology::Meteorology;
use non_newtonian::NonNewtonian;
use sources::Sources;
use water_quality_info::WaterQualityInfo;
use wave::Wave;

#[derive(Debug)]
pub struct PhysicalParametersHydro {
    pub advanced_phy: AdvancedPhy,
    pub estimation: Estimation,
    pub friction: Friction,
    pub meteorology: Meteorology,
    pub non_newtonian: NonNewtonian,
    pub sources: Sources,
    pub water_quality_info: WaterQualityInfo,
    pub wave: Wave,
}

impl PhysicalParametersHydro {
    /// Create a PhysicalParametersHydro from a [casfile]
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
    /// let cfg = PhysicalParametersHydro::try_from_config(casfile).unwrap();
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
        let advanced_phy = AdvancedPhy::try_from_config(config)?;
        let estimation = Estimation::try_from_config(config)?;
        let friction = Friction::try_from_config(config)?;
        let meteorology = Meteorology::try_from_config(config)?;
        let non_newtonian = NonNewtonian::try_from_config(config)?;
        let sources = Sources::try_from_config(config)?;
        let water_quality_info = WaterQualityInfo::try_from_config(config)?;
        let wave = Wave::try_from_config(config)?;

        Ok(Self {
            advanced_phy,
            estimation,
            friction,
            meteorology,
            non_newtonian,
            sources,
            water_quality_info,
            wave,
        })
    }
}
