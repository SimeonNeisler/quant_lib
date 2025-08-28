use chrono::{TimeZone, NaiveDate, NaiveTime, NaiveDateTime};
use chrono_tz::America::New_York;


mod options;

fn main() {
    println!("Hello, world!");

    let ny_date_time = New_York.with_ymd_and_hms(2025, 8, 21, 16, 0, 0).unwrap();
    let nvda_call: options::StockOption = options::StockOption::new("NVDA".to_string(), options::OptionType::Call, options::ExerciseType::American, 180.0, ny_date_time, 5.0);


}
