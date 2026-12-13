use chrono::{Datelike, Local, NaiveDate};

pub fn required(value: &str, field: &str) -> Result<String, String> {
    let value = value.trim();
    if value.is_empty() {
        Err(format!("Lauks \"{field}\" nedrīkst būt tukšs."))
    } else {
        Ok(value.to_owned())
    }
}
pub fn year(value: &str) -> Result<i32, String> {
    let max = Local::now().year();
    value
        .trim()
        .parse::<i32>()
        .ok()
        .filter(|y| (1886..=max).contains(y))
        .ok_or_else(|| format!("Izlaiduma gadam jābūt diapazonā 1886–{max}."))
}
pub fn registration(value: &str) -> Result<String, String> {
    let value = value.trim().to_ascii_uppercase();
    if value.is_empty()
        || value.len() > 10
        || !value.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
        || !value.chars().any(|c| c.is_ascii_alphanumeric())
    {
        Err("Reģistrācijas numurs: 1-10 simboli (burti, cipari un defise).".into())
    } else {
        Ok(value)
    }
}
pub fn date(value: &str) -> Result<String, String> {
    let value = value.trim();
    let d = NaiveDate::parse_from_str(value, "%Y-%m-%d")
        .map_err(|_| "Nekorekts datums. Formāts: GGGG-MM-DD.".to_owned())?;
    if d.year() < 1 || d.year() > 9999 || d.format("%Y-%m-%d").to_string() != value {
        return Err("Datuma formāts: GGGG-MM-DD.".into());
    }
    Ok(value.into())
}
pub fn cost(value: &str) -> Result<i64, String> {
    let error = || "Izmaksām jābūt nenegatīvam skaitlim ar ne vairāk kā 2 decimālzīmēm.".to_owned();
    let value = value.trim().replace(',', ".");
    let (whole, fraction) = value.split_once('.').unwrap_or((&value, ""));
    if whole.is_empty()
        || !whole.bytes().all(|c| c.is_ascii_digit())
        || fraction.len() > 2
        || !fraction.bytes().all(|c| c.is_ascii_digit())
    {
        return Err(error());
    }
    let euros = whole.parse::<i64>().map_err(|_| error())?;
    let cents = match fraction.len() {
        0 => 0,
        1 => fraction.parse::<i64>().map_err(|_| error())? * 10,
        _ => fraction.parse::<i64>().map_err(|_| error())?,
    };
    euros
        .checked_mul(100)
        .and_then(|n| n.checked_add(cents))
        .ok_or_else(error)
}
pub fn money(cents: i64) -> String {
    format!("{}.{:02}", cents / 100, cents % 100)
}