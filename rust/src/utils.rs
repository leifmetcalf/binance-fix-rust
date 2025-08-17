// Generated from FIX XML specification
use crate::errors::ParseError;
use jiff::{Zoned, civil::DateTime, tz::TimeZone};

pub fn parse_timestamp(s: &str) -> Result<Zoned, ParseError> {
    // Parse FIX timestamp format: YYYYMMDD-HH:MM:SS.ffffff
    // Example: 20240612-08:52:21.613
    
    // Parse with fractional seconds using .%f
    let dt = DateTime::strptime("%Y%m%d-%H:%M:%S.%f", s)
        .map_err(|_| ParseError::InvalidFieldValue("timestamp"))?;
    
    // Convert to UTC timezone
    let utc = TimeZone::UTC;
    let zoned = dt.to_zoned(utc)
        .map_err(|_| ParseError::InvalidFieldValue("timestamp"))?;
    
    Ok(zoned)
}
