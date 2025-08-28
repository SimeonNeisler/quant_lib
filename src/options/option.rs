use chrono::DateTime;
use chrono_tz::Tz;

pub enum OptionType {
    Call,
    Put
}

pub enum ExerciseType {
    American,
    European
}

pub struct StockOption {
    ticker: String,
    option_type: OptionType,
    exercise_type: ExerciseType,
    strike: f32,
    expiration_date: DateTime<Tz>,
    premium: f32
}

impl StockOption {
    pub fn new(ticker: String, option_type: OptionType, exercise_type: ExerciseType, strike: f32, expiration_date: DateTime<Tz>, premium: f32) -> StockOption {
        StockOption {
            ticker,
            option_type,
            exercise_type,
            strike,
            expiration_date,
            premium
        }
    }
}