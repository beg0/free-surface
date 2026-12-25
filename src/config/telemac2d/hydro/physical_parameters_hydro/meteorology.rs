//! # Config entries for section Telemac2d / hydro / physical_parameters_hydro / meteorology
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

pub struct Meteorology {
    pub air_pressure: bool,
    pub air_temperature: f64,
    pub antecedent_moisture_conditions: i64,
    pub ascii_atmospheric_data_file: String,
    pub binary_atmospheric_data_file: String,
    pub binary_atmospheric_data_file_format: BinaryAtmosphericDataFileFormat,
    pub cloud_cover: f64,
    pub coefficient_of_wind_influence: f64,
    pub coefficient_of_wind_influence_varying_with_wind_speed: bool,
    pub duration_of_rain_or_evaporation_in_hours: f64,
    pub free_format_for_atmospheric_data_file: bool,
    pub horton_time_constant: f64,
    pub initial_water_content: f64,
    pub option_for_initial_abstraction_ratio: i64,
    pub option_for_wind: OptionForWind,
    pub rain_or_evaporation: bool,
    pub rain_or_evaporation_in_mm_per_day: f64,
    pub rainfall_runoff_model: RainfallRunoffModel,
    pub saturated_water_content: f64,
    pub solar_radiation: f64,
    pub speed_and_direction_of_wind: f64,
    pub suction: f64,
    pub threshold_depth_for_wind: f64,
    pub value_of_atmospheric_pressure: f64,
    pub vaporous_pressure: f64,
    pub wind: bool,
    pub wind_velocity_along_x: f64,
    pub wind_velocity_along_y: f64,
}

impl Meteorology {
    /// Create a Meteorology from a [casfile]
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
    /// let cfg = Meteorology::try_from_config(casfile).unwrap();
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
        let air_pressure_key = String::from("AIR PRESSURE");
        let air_pressure_config =
            config
                .get(&air_pressure_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: air_pressure_key,
                })?;
        let air_pressure = bool::try_from(air_pressure_config)?;
        let air_temperature_key = String::from("AIR TEMPERATURE");
        let air_temperature_config =
            config
                .get(&air_temperature_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: air_temperature_key,
                })?;
        let air_temperature = f64::try_from(air_temperature_config)?;
        let antecedent_moisture_conditions_key = String::from("ANTECEDENT MOISTURE CONDITIONS");
        let antecedent_moisture_conditions_config = config
            .get(&antecedent_moisture_conditions_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: antecedent_moisture_conditions_key,
            })?;
        let antecedent_moisture_conditions = i64::try_from(antecedent_moisture_conditions_config)?;
        let ascii_atmospheric_data_file_key = String::from("ASCII ATMOSPHERIC DATA FILE");
        let ascii_atmospheric_data_file_config = config
            .get(&ascii_atmospheric_data_file_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: ascii_atmospheric_data_file_key,
            })?;
        let ascii_atmospheric_data_file = String::try_from(ascii_atmospheric_data_file_config)?;
        let binary_atmospheric_data_file_key = String::from("BINARY ATMOSPHERIC DATA FILE");
        let binary_atmospheric_data_file_config = config
            .get(&binary_atmospheric_data_file_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: binary_atmospheric_data_file_key,
            })?;
        let binary_atmospheric_data_file = String::try_from(binary_atmospheric_data_file_config)?;
        let binary_atmospheric_data_file_format_key =
            String::from("BINARY ATMOSPHERIC DATA FILE FORMAT");
        let binary_atmospheric_data_file_format_config = config
            .get(&binary_atmospheric_data_file_format_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: binary_atmospheric_data_file_format_key,
            })?;
        let binary_atmospheric_data_file_format =
            BinaryAtmosphericDataFileFormat::try_from(binary_atmospheric_data_file_format_config)?;
        let cloud_cover_key = String::from("CLOUD COVER");
        let cloud_cover_config =
            config
                .get(&cloud_cover_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: cloud_cover_key,
                })?;
        let cloud_cover = f64::try_from(cloud_cover_config)?;
        let coefficient_of_wind_influence_key = String::from("COEFFICIENT OF WIND INFLUENCE");
        let coefficient_of_wind_influence_config = config
            .get(&coefficient_of_wind_influence_key)
            .ok_or(ConfigImportErrors::MissingValue {
            key: coefficient_of_wind_influence_key,
        })?;
        let coefficient_of_wind_influence = f64::try_from(coefficient_of_wind_influence_config)?;
        let coefficient_of_wind_influence_varying_with_wind_speed_key =
            String::from("COEFFICIENT OF WIND INFLUENCE VARYING WITH WIND SPEED");
        let coefficient_of_wind_influence_varying_with_wind_speed_config = config
            .get(&coefficient_of_wind_influence_varying_with_wind_speed_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: coefficient_of_wind_influence_varying_with_wind_speed_key,
            })?;
        let coefficient_of_wind_influence_varying_with_wind_speed =
            bool::try_from(coefficient_of_wind_influence_varying_with_wind_speed_config)?;
        let duration_of_rain_or_evaporation_in_hours_key =
            String::from("DURATION OF RAIN OR EVAPORATION IN HOURS");
        let duration_of_rain_or_evaporation_in_hours_config = config
            .get(&duration_of_rain_or_evaporation_in_hours_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: duration_of_rain_or_evaporation_in_hours_key,
            })?;
        let duration_of_rain_or_evaporation_in_hours =
            f64::try_from(duration_of_rain_or_evaporation_in_hours_config)?;
        let free_format_for_atmospheric_data_file_key =
            String::from("FREE FORMAT FOR ATMOSPHERIC DATA FILE");
        let free_format_for_atmospheric_data_file_config = config
            .get(&free_format_for_atmospheric_data_file_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: free_format_for_atmospheric_data_file_key,
            })?;
        let free_format_for_atmospheric_data_file =
            bool::try_from(free_format_for_atmospheric_data_file_config)?;
        let horton_time_constant_key = String::from("HORTON TIME CONSTANT");
        let horton_time_constant_config =
            config
                .get(&horton_time_constant_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: horton_time_constant_key,
                })?;
        let horton_time_constant = f64::try_from(horton_time_constant_config)?;
        let initial_water_content_key = String::from("INITIAL WATER CONTENT");
        let initial_water_content_config =
            config
                .get(&initial_water_content_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: initial_water_content_key,
                })?;
        let initial_water_content = f64::try_from(initial_water_content_config)?;
        let option_for_initial_abstraction_ratio_key =
            String::from("OPTION FOR INITIAL ABSTRACTION RATIO");
        let option_for_initial_abstraction_ratio_config = config
            .get(&option_for_initial_abstraction_ratio_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: option_for_initial_abstraction_ratio_key,
            })?;
        let option_for_initial_abstraction_ratio =
            i64::try_from(option_for_initial_abstraction_ratio_config)?;
        let option_for_wind_key = String::from("OPTION FOR WIND");
        let option_for_wind_config =
            config
                .get(&option_for_wind_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: option_for_wind_key,
                })?;
        let option_for_wind = OptionForWind::try_from(option_for_wind_config)?;
        let rain_or_evaporation_key = String::from("RAIN OR EVAPORATION");
        let rain_or_evaporation_config =
            config
                .get(&rain_or_evaporation_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: rain_or_evaporation_key,
                })?;
        let rain_or_evaporation = bool::try_from(rain_or_evaporation_config)?;
        let rain_or_evaporation_in_mm_per_day_key =
            String::from("RAIN OR EVAPORATION IN MM PER DAY");
        let rain_or_evaporation_in_mm_per_day_config = config
            .get(&rain_or_evaporation_in_mm_per_day_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: rain_or_evaporation_in_mm_per_day_key,
            })?;
        let rain_or_evaporation_in_mm_per_day =
            f64::try_from(rain_or_evaporation_in_mm_per_day_config)?;
        let rainfall_runoff_model_key = String::from("RAINFALL-RUNOFF MODEL");
        let rainfall_runoff_model_config =
            config
                .get(&rainfall_runoff_model_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: rainfall_runoff_model_key,
                })?;
        let rainfall_runoff_model = RainfallRunoffModel::try_from(rainfall_runoff_model_config)?;
        let saturated_water_content_key = String::from("SATURATED WATER CONTENT");
        let saturated_water_content_config =
            config
                .get(&saturated_water_content_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: saturated_water_content_key,
                })?;
        let saturated_water_content = f64::try_from(saturated_water_content_config)?;
        let solar_radiation_key = String::from("SOLAR RADIATION");
        let solar_radiation_config =
            config
                .get(&solar_radiation_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: solar_radiation_key,
                })?;
        let solar_radiation = f64::try_from(solar_radiation_config)?;
        let speed_and_direction_of_wind_key = String::from("SPEED AND DIRECTION OF WIND");
        let speed_and_direction_of_wind_config = config
            .get(&speed_and_direction_of_wind_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: speed_and_direction_of_wind_key,
            })?;
        let speed_and_direction_of_wind = f64::try_from(speed_and_direction_of_wind_config)?;
        let suction_key = String::from("SUCTION");
        let suction_config = config
            .get(&suction_key)
            .ok_or(ConfigImportErrors::MissingValue { key: suction_key })?;
        let suction = f64::try_from(suction_config)?;
        let threshold_depth_for_wind_key = String::from("THRESHOLD DEPTH FOR WIND");
        let threshold_depth_for_wind_config =
            config
                .get(&threshold_depth_for_wind_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: threshold_depth_for_wind_key,
                })?;
        let threshold_depth_for_wind = f64::try_from(threshold_depth_for_wind_config)?;
        let value_of_atmospheric_pressure_key = String::from("VALUE OF ATMOSPHERIC PRESSURE");
        let value_of_atmospheric_pressure_config = config
            .get(&value_of_atmospheric_pressure_key)
            .ok_or(ConfigImportErrors::MissingValue {
            key: value_of_atmospheric_pressure_key,
        })?;
        let value_of_atmospheric_pressure = f64::try_from(value_of_atmospheric_pressure_config)?;
        let vaporous_pressure_key = String::from("VAPOROUS PRESSURE");
        let vaporous_pressure_config =
            config
                .get(&vaporous_pressure_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: vaporous_pressure_key,
                })?;
        let vaporous_pressure = f64::try_from(vaporous_pressure_config)?;
        let wind_key = String::from("WIND");
        let wind_config = config
            .get(&wind_key)
            .ok_or(ConfigImportErrors::MissingValue { key: wind_key })?;
        let wind = bool::try_from(wind_config)?;
        let wind_velocity_along_x_key = String::from("WIND VELOCITY ALONG X");
        let wind_velocity_along_x_config =
            config
                .get(&wind_velocity_along_x_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: wind_velocity_along_x_key,
                })?;
        let wind_velocity_along_x = f64::try_from(wind_velocity_along_x_config)?;
        let wind_velocity_along_y_key = String::from("WIND VELOCITY ALONG Y");
        let wind_velocity_along_y_config =
            config
                .get(&wind_velocity_along_y_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: wind_velocity_along_y_key,
                })?;
        let wind_velocity_along_y = f64::try_from(wind_velocity_along_y_config)?;

        Ok(Self {
            air_pressure,
            air_temperature,
            antecedent_moisture_conditions,
            ascii_atmospheric_data_file,
            binary_atmospheric_data_file,
            binary_atmospheric_data_file_format,
            cloud_cover,
            coefficient_of_wind_influence,
            coefficient_of_wind_influence_varying_with_wind_speed,
            duration_of_rain_or_evaporation_in_hours,
            free_format_for_atmospheric_data_file,
            horton_time_constant,
            initial_water_content,
            option_for_initial_abstraction_ratio,
            option_for_wind,
            rain_or_evaporation,
            rain_or_evaporation_in_mm_per_day,
            rainfall_runoff_model,
            saturated_water_content,
            solar_radiation,
            speed_and_direction_of_wind,
            suction,
            threshold_depth_for_wind,
            value_of_atmospheric_pressure,
            vaporous_pressure,
            wind,
            wind_velocity_along_x,
            wind_velocity_along_y,
        })
    }
}
pub enum BinaryAtmosphericDataFileFormat {
    Serafin,
    Serafind,
    Med,
}

impl TryFrom<&ConfigValue> for BinaryAtmosphericDataFileFormat {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::String(value) => match value.as_str() {
                "SERAFIN" => Ok(BinaryAtmosphericDataFileFormat::Serafin),
                "SERAFIND" => Ok(BinaryAtmosphericDataFileFormat::Serafind),
                "MED" => Ok(BinaryAtmosphericDataFileFormat::Med),
                _ => Err(ConfigImportErrors::UnsupportedValue {
                    value: config.clone(),
                }),
            },
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "String".into(),
            }),
        }
    }
}

pub enum OptionForWind {
    /// "constant in time and space"
    ConstantInTimeAndSpace = 1,
    /// "variable in time given by formated file"
    VariableInTimeGivenByFormatedFile = 2,
    /// "variable in time and space given by formated file"
    VariableInTimeAndSpaceGivenByFormatedFile = 3,
}

impl TryFrom<&ConfigValue> for OptionForWind {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => match value {
                1 => Ok(OptionForWind::ConstantInTimeAndSpace),
                2 => Ok(OptionForWind::VariableInTimeGivenByFormatedFile),
                3 => Ok(OptionForWind::VariableInTimeAndSpaceGivenByFormatedFile),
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

pub enum RainfallRunoffModel {
    /// "No infiltration"
    NoInfiltration = 0,
    /// "CN runoff model"
    CnRunoffModel = 1,
    /// "Horton model"
    HortonModel = 2,
    /// "Green Ampt model"
    GreenAmptModel = 3,
}

impl TryFrom<&ConfigValue> for RainfallRunoffModel {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => match value {
                0 => Ok(RainfallRunoffModel::NoInfiltration),
                1 => Ok(RainfallRunoffModel::CnRunoffModel),
                2 => Ok(RainfallRunoffModel::HortonModel),
                3 => Ok(RainfallRunoffModel::GreenAmptModel),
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
