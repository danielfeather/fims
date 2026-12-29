use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Frequency {
    Daily,
    Weekly,
    Monthly,
    Annually,
}

#[derive(Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum BusinessDayConvention {
    None,
    Preceding,
    #[default]
    Following,
}

#[derive(Serialize, Deserialize, Default)]
#[serde(rename_all = "UPPERCASE")]
pub enum Currency {
    #[default]
    GBP,
    EUR,
    USD,
}

#[derive(Serialize, Deserialize, Validate)]
pub struct ExpenseForm {
    name: String,
    currency: Currency,
    amount: u16,
    frequency: Frequency,
    start_day: String,
    start_month: String,
    start_year: String,
    end_date: Option<String>,
}
