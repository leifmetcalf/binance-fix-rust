// Generated from FIX XML specification
use crate::errors::ParseError;
use crate::parser::Parser;
use crate::fields::Field;
use crate::tags::Tag;
use crate::enums::*;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct LimitResponseLimitIndicators {
    pub limit_type: LimitType,
    pub limit_count: i64,
    pub limit_max: i64,
    pub limit_reset_interval: Option<i64>,
    pub limit_reset_interval_resolution: Option<LimitResetIntervalResolution>,
}

pub fn parse_group_limit_response_no_limit_indicators(parser: &mut Parser, count: u64) -> Result<Vec<LimitResponseLimitIndicators>, ParseError> {
    if count == 0 {
        return Ok(Vec::new());
    }

    let mut entries = Vec::with_capacity(count as usize);
    let mut current_entry = LimitResponseLimitIndicators::default();
    let mut entries_parsed = 0;

    // Parse first field to identify delimiter
    let first_field = parser.next_field()
        .ok_or(ParseError::UnexpectedEnd)??;
    let delimiter_tag = match &first_field {
        Field::LimitType(_) => Tag::LimitType,
        Field::LimitCount(_) => Tag::LimitCount,
        Field::LimitMax(_) => Tag::LimitMax,
        Field::LimitResetInterval(_) => Tag::LimitResetInterval,
        Field::LimitResetIntervalResolution(_) => Tag::LimitResetIntervalResolution,
        _ => return Err(ParseError::UnexpectedFieldInGroup),
    };

    // Process first field
    match first_field {
        Field::LimitType(v) => current_entry.limit_type = v,
        Field::LimitCount(v) => current_entry.limit_count = v,
        Field::LimitMax(v) => current_entry.limit_max = v,
        Field::LimitResetInterval(v) => current_entry.limit_reset_interval = Some(v),
        Field::LimitResetIntervalResolution(v) => current_entry.limit_reset_interval_resolution = Some(v),
        _ => {}
    }

    // Continue parsing
    loop {
        // First peek to see if the next field belongs to this group
        let belongs_to_group = if let Some(field_result) = parser.peek_field() {
            match field_result {
                Ok(field) => match &field {
                    Field::LimitType(_) => true,
                    Field::LimitCount(_) => true,
                    Field::LimitMax(_) => true,
                    Field::LimitResetInterval(_) => true,
                    Field::LimitResetIntervalResolution(_) => true,
                    _ => false,
                },
                Err(_) => false,
            }
        } else {
            false
        };

        if !belongs_to_group {
            // Next field doesn't belong to this group, we're done
            break;
        }

        // Now actually consume the field
        if let Some(field_result) = parser.next_field() {
            let field = field_result?;
            
            // Check if this starts a new entry
            let is_delimiter = match &field {
                Field::LimitType(_) if Tag::LimitType == delimiter_tag => true,
                Field::LimitCount(_) if Tag::LimitCount == delimiter_tag => true,
                Field::LimitMax(_) if Tag::LimitMax == delimiter_tag => true,
                Field::LimitResetInterval(_) if Tag::LimitResetInterval == delimiter_tag => true,
                Field::LimitResetIntervalResolution(_) if Tag::LimitResetIntervalResolution == delimiter_tag => true,
                _ => false,
            };

            if is_delimiter && entries_parsed < count - 1 {
                // Save current entry and start new one
                entries.push(current_entry);
                current_entry = LimitResponseLimitIndicators::default();
                entries_parsed += 1;
            }

            // Process field
            match field {
                Field::LimitType(v) => current_entry.limit_type = v,
                Field::LimitCount(v) => current_entry.limit_count = v,
                Field::LimitMax(v) => current_entry.limit_max = v,
                Field::LimitResetInterval(v) => current_entry.limit_reset_interval = Some(v),
                Field::LimitResetIntervalResolution(v) => current_entry.limit_reset_interval_resolution = Some(v),
                _ => {} // Already checked with peek, shouldn't happen
            }
        } else {
            break;
        }
    }

    // Add the last entry
    entries.push(current_entry);

    Ok(entries)
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct InstrumentListRelatedSym {
    pub symbol: String,
    pub currency: String,
    pub min_trade_vol: f64,
    pub max_trade_vol: f64,
    pub min_qty_increment: f64,
    pub market_min_trade_vol: f64,
    pub market_max_trade_vol: f64,
    pub market_min_qty_increment: f64,
    pub min_price_increment: f64,
}

pub fn parse_group_instrument_list_no_related_sym(parser: &mut Parser, count: u64) -> Result<Vec<InstrumentListRelatedSym>, ParseError> {
    if count == 0 {
        return Ok(Vec::new());
    }

    let mut entries = Vec::with_capacity(count as usize);
    let mut current_entry = InstrumentListRelatedSym::default();
    let mut entries_parsed = 0;

    // Parse first field to identify delimiter
    let first_field = parser.next_field()
        .ok_or(ParseError::UnexpectedEnd)??;
    let delimiter_tag = match &first_field {
        Field::Symbol(_) => Tag::Symbol,
        Field::Currency(_) => Tag::Currency,
        Field::MinTradeVol(_) => Tag::MinTradeVol,
        Field::MaxTradeVol(_) => Tag::MaxTradeVol,
        Field::MinQtyIncrement(_) => Tag::MinQtyIncrement,
        Field::MarketMinTradeVol(_) => Tag::MarketMinTradeVol,
        Field::MarketMaxTradeVol(_) => Tag::MarketMaxTradeVol,
        Field::MarketMinQtyIncrement(_) => Tag::MarketMinQtyIncrement,
        Field::MinPriceIncrement(_) => Tag::MinPriceIncrement,
        _ => return Err(ParseError::UnexpectedFieldInGroup),
    };

    // Process first field
    match first_field {
        Field::Symbol(v) => current_entry.symbol = v,
        Field::Currency(v) => current_entry.currency = v,
        Field::MinTradeVol(v) => current_entry.min_trade_vol = v,
        Field::MaxTradeVol(v) => current_entry.max_trade_vol = v,
        Field::MinQtyIncrement(v) => current_entry.min_qty_increment = v,
        Field::MarketMinTradeVol(v) => current_entry.market_min_trade_vol = v,
        Field::MarketMaxTradeVol(v) => current_entry.market_max_trade_vol = v,
        Field::MarketMinQtyIncrement(v) => current_entry.market_min_qty_increment = v,
        Field::MinPriceIncrement(v) => current_entry.min_price_increment = v,
        _ => {}
    }

    // Continue parsing
    loop {
        // First peek to see if the next field belongs to this group
        let belongs_to_group = if let Some(field_result) = parser.peek_field() {
            match field_result {
                Ok(field) => match &field {
                    Field::Symbol(_) => true,
                    Field::Currency(_) => true,
                    Field::MinTradeVol(_) => true,
                    Field::MaxTradeVol(_) => true,
                    Field::MinQtyIncrement(_) => true,
                    Field::MarketMinTradeVol(_) => true,
                    Field::MarketMaxTradeVol(_) => true,
                    Field::MarketMinQtyIncrement(_) => true,
                    Field::MinPriceIncrement(_) => true,
                    _ => false,
                },
                Err(_) => false,
            }
        } else {
            false
        };

        if !belongs_to_group {
            // Next field doesn't belong to this group, we're done
            break;
        }

        // Now actually consume the field
        if let Some(field_result) = parser.next_field() {
            let field = field_result?;
            
            // Check if this starts a new entry
            let is_delimiter = match &field {
                Field::Symbol(_) if Tag::Symbol == delimiter_tag => true,
                Field::Currency(_) if Tag::Currency == delimiter_tag => true,
                Field::MinTradeVol(_) if Tag::MinTradeVol == delimiter_tag => true,
                Field::MaxTradeVol(_) if Tag::MaxTradeVol == delimiter_tag => true,
                Field::MinQtyIncrement(_) if Tag::MinQtyIncrement == delimiter_tag => true,
                Field::MarketMinTradeVol(_) if Tag::MarketMinTradeVol == delimiter_tag => true,
                Field::MarketMaxTradeVol(_) if Tag::MarketMaxTradeVol == delimiter_tag => true,
                Field::MarketMinQtyIncrement(_) if Tag::MarketMinQtyIncrement == delimiter_tag => true,
                Field::MinPriceIncrement(_) if Tag::MinPriceIncrement == delimiter_tag => true,
                _ => false,
            };

            if is_delimiter && entries_parsed < count - 1 {
                // Save current entry and start new one
                entries.push(current_entry);
                current_entry = InstrumentListRelatedSym::default();
                entries_parsed += 1;
            }

            // Process field
            match field {
                Field::Symbol(v) => current_entry.symbol = v,
                Field::Currency(v) => current_entry.currency = v,
                Field::MinTradeVol(v) => current_entry.min_trade_vol = v,
                Field::MaxTradeVol(v) => current_entry.max_trade_vol = v,
                Field::MinQtyIncrement(v) => current_entry.min_qty_increment = v,
                Field::MarketMinTradeVol(v) => current_entry.market_min_trade_vol = v,
                Field::MarketMaxTradeVol(v) => current_entry.market_max_trade_vol = v,
                Field::MarketMinQtyIncrement(v) => current_entry.market_min_qty_increment = v,
                Field::MinPriceIncrement(v) => current_entry.min_price_increment = v,
                _ => {} // Already checked with peek, shouldn't happen
            }
        } else {
            break;
        }
    }

    // Add the last entry
    entries.push(current_entry);

    Ok(entries)
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct MarketDataRequestRelatedSym {
    pub symbol: String,
}

pub fn parse_group_market_data_request_no_related_sym(parser: &mut Parser, count: u64) -> Result<Vec<MarketDataRequestRelatedSym>, ParseError> {
    if count == 0 {
        return Ok(Vec::new());
    }

    let mut entries = Vec::with_capacity(count as usize);
    let mut current_entry = MarketDataRequestRelatedSym::default();
    let mut entries_parsed = 0;

    // Parse first field to identify delimiter
    let first_field = parser.next_field()
        .ok_or(ParseError::UnexpectedEnd)??;
    let delimiter_tag = match &first_field {
        Field::Symbol(_) => Tag::Symbol,
        _ => return Err(ParseError::UnexpectedFieldInGroup),
    };

    // Process first field
    match first_field {
        Field::Symbol(v) => current_entry.symbol = v,
        _ => {}
    }

    // Continue parsing
    loop {
        // First peek to see if the next field belongs to this group
        let belongs_to_group = if let Some(field_result) = parser.peek_field() {
            match field_result {
                Ok(field) => match &field {
                    Field::Symbol(_) => true,
                    _ => false,
                },
                Err(_) => false,
            }
        } else {
            false
        };

        if !belongs_to_group {
            // Next field doesn't belong to this group, we're done
            break;
        }

        // Now actually consume the field
        if let Some(field_result) = parser.next_field() {
            let field = field_result?;
            
            // Check if this starts a new entry
            let is_delimiter = match &field {
                Field::Symbol(_) if Tag::Symbol == delimiter_tag => true,
                _ => false,
            };

            if is_delimiter && entries_parsed < count - 1 {
                // Save current entry and start new one
                entries.push(current_entry);
                current_entry = MarketDataRequestRelatedSym::default();
                entries_parsed += 1;
            }

            // Process field
            match field {
                Field::Symbol(v) => current_entry.symbol = v,
                _ => {} // Already checked with peek, shouldn't happen
            }
        } else {
            break;
        }
    }

    // Add the last entry
    entries.push(current_entry);

    Ok(entries)
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct MarketDataRequestMDEntryTypes {
    pub md_entry_type: MDEntryType,
}

pub fn parse_group_market_data_request_no_md_entry_types(parser: &mut Parser, count: u64) -> Result<Vec<MarketDataRequestMDEntryTypes>, ParseError> {
    if count == 0 {
        return Ok(Vec::new());
    }

    let mut entries = Vec::with_capacity(count as usize);
    let mut current_entry = MarketDataRequestMDEntryTypes::default();
    let mut entries_parsed = 0;

    // Parse first field to identify delimiter
    let first_field = parser.next_field()
        .ok_or(ParseError::UnexpectedEnd)??;
    let delimiter_tag = match &first_field {
        Field::MDEntryType(_) => Tag::MDEntryType,
        _ => return Err(ParseError::UnexpectedFieldInGroup),
    };

    // Process first field
    match first_field {
        Field::MDEntryType(v) => current_entry.md_entry_type = v,
        _ => {}
    }

    // Continue parsing
    loop {
        // First peek to see if the next field belongs to this group
        let belongs_to_group = if let Some(field_result) = parser.peek_field() {
            match field_result {
                Ok(field) => match &field {
                    Field::MDEntryType(_) => true,
                    _ => false,
                },
                Err(_) => false,
            }
        } else {
            false
        };

        if !belongs_to_group {
            // Next field doesn't belong to this group, we're done
            break;
        }

        // Now actually consume the field
        if let Some(field_result) = parser.next_field() {
            let field = field_result?;
            
            // Check if this starts a new entry
            let is_delimiter = match &field {
                Field::MDEntryType(_) if Tag::MDEntryType == delimiter_tag => true,
                _ => false,
            };

            if is_delimiter && entries_parsed < count - 1 {
                // Save current entry and start new one
                entries.push(current_entry);
                current_entry = MarketDataRequestMDEntryTypes::default();
                entries_parsed += 1;
            }

            // Process field
            match field {
                Field::MDEntryType(v) => current_entry.md_entry_type = v,
                _ => {} // Already checked with peek, shouldn't happen
            }
        } else {
            break;
        }
    }

    // Add the last entry
    entries.push(current_entry);

    Ok(entries)
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct MarketDataSnapshotMDEntries {
    pub md_entry_type: MDEntryType,
    pub md_entry_px: f64,
    pub md_entry_size: f64,
}

pub fn parse_group_market_data_snapshot_no_md_entries(parser: &mut Parser, count: u64) -> Result<Vec<MarketDataSnapshotMDEntries>, ParseError> {
    if count == 0 {
        return Ok(Vec::new());
    }

    let mut entries = Vec::with_capacity(count as usize);
    let mut current_entry = MarketDataSnapshotMDEntries::default();
    let mut entries_parsed = 0;

    // Parse first field to identify delimiter
    let first_field = parser.next_field()
        .ok_or(ParseError::UnexpectedEnd)??;
    let delimiter_tag = match &first_field {
        Field::MDEntryType(_) => Tag::MDEntryType,
        Field::MDEntryPx(_) => Tag::MDEntryPx,
        Field::MDEntrySize(_) => Tag::MDEntrySize,
        _ => return Err(ParseError::UnexpectedFieldInGroup),
    };

    // Process first field
    match first_field {
        Field::MDEntryType(v) => current_entry.md_entry_type = v,
        Field::MDEntryPx(v) => current_entry.md_entry_px = v,
        Field::MDEntrySize(v) => current_entry.md_entry_size = v,
        _ => {}
    }

    // Continue parsing
    loop {
        // First peek to see if the next field belongs to this group
        let belongs_to_group = if let Some(field_result) = parser.peek_field() {
            match field_result {
                Ok(field) => match &field {
                    Field::MDEntryType(_) => true,
                    Field::MDEntryPx(_) => true,
                    Field::MDEntrySize(_) => true,
                    _ => false,
                },
                Err(_) => false,
            }
        } else {
            false
        };

        if !belongs_to_group {
            // Next field doesn't belong to this group, we're done
            break;
        }

        // Now actually consume the field
        if let Some(field_result) = parser.next_field() {
            let field = field_result?;
            
            // Check if this starts a new entry
            let is_delimiter = match &field {
                Field::MDEntryType(_) if Tag::MDEntryType == delimiter_tag => true,
                Field::MDEntryPx(_) if Tag::MDEntryPx == delimiter_tag => true,
                Field::MDEntrySize(_) if Tag::MDEntrySize == delimiter_tag => true,
                _ => false,
            };

            if is_delimiter && entries_parsed < count - 1 {
                // Save current entry and start new one
                entries.push(current_entry);
                current_entry = MarketDataSnapshotMDEntries::default();
                entries_parsed += 1;
            }

            // Process field
            match field {
                Field::MDEntryType(v) => current_entry.md_entry_type = v,
                Field::MDEntryPx(v) => current_entry.md_entry_px = v,
                Field::MDEntrySize(v) => current_entry.md_entry_size = v,
                _ => {} // Already checked with peek, shouldn't happen
            }
        } else {
            break;
        }
    }

    // Add the last entry
    entries.push(current_entry);

    Ok(entries)
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct MarketDataIncrementalRefreshMDEntries {
    pub md_update_action: MDUpdateAction,
    pub md_entry_px: f64,
    pub md_entry_size: Option<f64>,
    pub md_entry_type: MDEntryType,
    pub symbol: Option<String>,
    pub transact_time: Option<jiff::Zoned>,
    pub trade_id: Option<i64>,
    pub aggressor_side: Option<AggressorSide>,
    pub first_book_update_id: Option<i64>,
    pub last_book_update_id: Option<i64>,
}

pub fn parse_group_market_data_incremental_refresh_no_md_entries(parser: &mut Parser, count: u64) -> Result<Vec<MarketDataIncrementalRefreshMDEntries>, ParseError> {
    if count == 0 {
        return Ok(Vec::new());
    }

    let mut entries = Vec::with_capacity(count as usize);
    let mut current_entry = MarketDataIncrementalRefreshMDEntries::default();
    let mut entries_parsed = 0;

    // Parse first field to identify delimiter
    let first_field = parser.next_field()
        .ok_or(ParseError::UnexpectedEnd)??;
    let delimiter_tag = match &first_field {
        Field::MDUpdateAction(_) => Tag::MDUpdateAction,
        Field::MDEntryPx(_) => Tag::MDEntryPx,
        Field::MDEntrySize(_) => Tag::MDEntrySize,
        Field::MDEntryType(_) => Tag::MDEntryType,
        Field::Symbol(_) => Tag::Symbol,
        Field::TransactTime(_) => Tag::TransactTime,
        Field::TradeID(_) => Tag::TradeID,
        Field::AggressorSide(_) => Tag::AggressorSide,
        Field::FirstBookUpdateID(_) => Tag::FirstBookUpdateID,
        Field::LastBookUpdateID(_) => Tag::LastBookUpdateID,
        _ => return Err(ParseError::UnexpectedFieldInGroup),
    };

    // Process first field
    match first_field {
        Field::MDUpdateAction(v) => current_entry.md_update_action = v,
        Field::MDEntryPx(v) => current_entry.md_entry_px = v,
        Field::MDEntrySize(v) => current_entry.md_entry_size = Some(v),
        Field::MDEntryType(v) => current_entry.md_entry_type = v,
        Field::Symbol(v) => current_entry.symbol = Some(v),
        Field::TransactTime(v) => current_entry.transact_time = Some(v),
        Field::TradeID(v) => current_entry.trade_id = Some(v),
        Field::AggressorSide(v) => current_entry.aggressor_side = Some(v),
        Field::FirstBookUpdateID(v) => current_entry.first_book_update_id = Some(v),
        Field::LastBookUpdateID(v) => current_entry.last_book_update_id = Some(v),
        _ => {}
    }

    // Continue parsing
    loop {
        // First peek to see if the next field belongs to this group
        let belongs_to_group = if let Some(field_result) = parser.peek_field() {
            match field_result {
                Ok(field) => match &field {
                    Field::MDUpdateAction(_) => true,
                    Field::MDEntryPx(_) => true,
                    Field::MDEntrySize(_) => true,
                    Field::MDEntryType(_) => true,
                    Field::Symbol(_) => true,
                    Field::TransactTime(_) => true,
                    Field::TradeID(_) => true,
                    Field::AggressorSide(_) => true,
                    Field::FirstBookUpdateID(_) => true,
                    Field::LastBookUpdateID(_) => true,
                    _ => false,
                },
                Err(_) => false,
            }
        } else {
            false
        };

        if !belongs_to_group {
            // Next field doesn't belong to this group, we're done
            break;
        }

        // Now actually consume the field
        if let Some(field_result) = parser.next_field() {
            let field = field_result?;
            
            // Check if this starts a new entry
            let is_delimiter = match &field {
                Field::MDUpdateAction(_) if Tag::MDUpdateAction == delimiter_tag => true,
                Field::MDEntryPx(_) if Tag::MDEntryPx == delimiter_tag => true,
                Field::MDEntrySize(_) if Tag::MDEntrySize == delimiter_tag => true,
                Field::MDEntryType(_) if Tag::MDEntryType == delimiter_tag => true,
                Field::Symbol(_) if Tag::Symbol == delimiter_tag => true,
                Field::TransactTime(_) if Tag::TransactTime == delimiter_tag => true,
                Field::TradeID(_) if Tag::TradeID == delimiter_tag => true,
                Field::AggressorSide(_) if Tag::AggressorSide == delimiter_tag => true,
                Field::FirstBookUpdateID(_) if Tag::FirstBookUpdateID == delimiter_tag => true,
                Field::LastBookUpdateID(_) if Tag::LastBookUpdateID == delimiter_tag => true,
                _ => false,
            };

            if is_delimiter && entries_parsed < count - 1 {
                // Save current entry and start new one
                entries.push(current_entry);
                current_entry = MarketDataIncrementalRefreshMDEntries::default();
                entries_parsed += 1;
            }

            // Process field
            match field {
                Field::MDUpdateAction(v) => current_entry.md_update_action = v,
                Field::MDEntryPx(v) => current_entry.md_entry_px = v,
                Field::MDEntrySize(v) => current_entry.md_entry_size = Some(v),
                Field::MDEntryType(v) => current_entry.md_entry_type = v,
                Field::Symbol(v) => current_entry.symbol = Some(v),
                Field::TransactTime(v) => current_entry.transact_time = Some(v),
                Field::TradeID(v) => current_entry.trade_id = Some(v),
                Field::AggressorSide(v) => current_entry.aggressor_side = Some(v),
                Field::FirstBookUpdateID(v) => current_entry.first_book_update_id = Some(v),
                Field::LastBookUpdateID(v) => current_entry.last_book_update_id = Some(v),
                _ => {} // Already checked with peek, shouldn't happen
            }
        } else {
            break;
        }
    }

    // Add the last entry
    entries.push(current_entry);

    Ok(entries)
}
