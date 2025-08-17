// Generated from FIX XML specification
use crate::errors::ParseError;
use crate::enums::*;
use crate::tags::Tag;

#[derive(Debug, Clone)]
pub enum Field {
    BeginString(BeginString),
    BodyLength(u64),
    CheckSum(String),
    Currency(String),
    MsgSeqNum(u32),
    MsgType(MsgType),
    RefSeqNum(i64),
    SenderCompID(String),
    SendingTime(jiff::Zoned),
    Symbol(String),
    TargetCompID(String),
    Text(String),
    TransactTime(jiff::Zoned),
    RawDataLength(u64),
    RawData(String),
    EncryptMethod(EncryptMethod),
    HeartBtInt(i64),
    TestReqID(String),
    ResetSeqNumFlag(ResetSeqNumFlag),
    NoRelatedSym(u64),
    Headline(String),
    MDReqID(String),
    SubscriptionRequestType(SubscriptionRequestType),
    MarketDepth(i64),
    AggregatedBook(AggregatedBook),
    NoMDEntryTypes(u64),
    NoMDEntries(u64),
    MDEntryType(MDEntryType),
    MDEntryPx(f64),
    MDEntrySize(f64),
    MDUpdateAction(MDUpdateAction),
    MDReqRejReason(MDReqRejReason),
    InstrumentReqID(String),
    RefTagID(i64),
    RefMsgType(String),
    SessionRejectReason(SessionRejectReason),
    Username(String),
    InstrumentListRequestType(InstrumentListRequestType),
    MinTradeVol(f64),
    LastFragment(LastFragment),
    MinPriceIncrement(f64),
    TradeID(i64),
    MaxTradeVol(f64),
    AggressorSide(AggressorSide),
    ReqID(String),
    RecvWindow(i64),
    NoLimitIndicators(u64),
    LimitType(LimitType),
    LimitCount(i64),
    LimitMax(i64),
    LimitResetInterval(i64),
    LimitResetIntervalResolution(LimitResetIntervalResolution),
    ErrorCode(i64),
    MessageHandling(MessageHandling),
    UUID(String),
    MinQtyIncrement(f64),
    MarketMinTradeVol(f64),
    MarketMaxTradeVol(f64),
    MarketMinQtyIncrement(f64),
    FirstBookUpdateID(i64),
    LastBookUpdateID(i64),
}

impl<'a> TryFrom<(&'a str, &'a str)> for Field {
    type Error = ParseError;

    fn try_from((tag_str, value_str): (&'a str, &'a str)) -> Result<Self, Self::Error> {
        let tag_num: u32 = tag_str.parse()
            .map_err(|_| ParseError::InvalidTagFormat)?;
        let tag = Tag::try_from(tag_num)?;

        match tag {
            Tag::BeginString => Ok(Field::BeginString(BeginString::try_from(value_str)?)),
            Tag::BodyLength => Ok(Field::BodyLength(
                value_str.parse()
                    .map_err(|_| ParseError::InvalidFieldValue("BodyLength"))?
            )),
            Tag::CheckSum => Ok(Field::CheckSum(value_str.to_string())),
            Tag::Currency => Ok(Field::Currency(value_str.to_string())),
            Tag::MsgSeqNum => Ok(Field::MsgSeqNum(
                value_str.parse()
                    .map_err(|_| ParseError::InvalidFieldValue("MsgSeqNum"))?
            )),
            Tag::MsgType => Ok(Field::MsgType(MsgType::try_from(value_str)?)),
            Tag::RefSeqNum => Ok(Field::RefSeqNum(
                value_str.parse()
                    .map_err(|_| ParseError::InvalidFieldValue("RefSeqNum"))?
            )),
            Tag::SenderCompID => Ok(Field::SenderCompID(value_str.to_string())),
            Tag::SendingTime => Ok(Field::SendingTime(
                crate::utils::parse_timestamp(value_str)?
            )),
            Tag::Symbol => Ok(Field::Symbol(value_str.to_string())),
            Tag::TargetCompID => Ok(Field::TargetCompID(value_str.to_string())),
            Tag::Text => Ok(Field::Text(value_str.to_string())),
            Tag::TransactTime => Ok(Field::TransactTime(
                crate::utils::parse_timestamp(value_str)?
            )),
            Tag::RawDataLength => Ok(Field::RawDataLength(
                value_str.parse()
                    .map_err(|_| ParseError::InvalidFieldValue("RawDataLength"))?
            )),
            Tag::RawData => Ok(Field::RawData(value_str.to_string())),
            Tag::EncryptMethod => Ok(Field::EncryptMethod(EncryptMethod::try_from(value_str)?)),
            Tag::HeartBtInt => Ok(Field::HeartBtInt(
                value_str.parse()
                    .map_err(|_| ParseError::InvalidFieldValue("HeartBtInt"))?
            )),
            Tag::TestReqID => Ok(Field::TestReqID(value_str.to_string())),
            Tag::ResetSeqNumFlag => Ok(Field::ResetSeqNumFlag(ResetSeqNumFlag::try_from(value_str)?)),
            Tag::NoRelatedSym => Ok(Field::NoRelatedSym(
                value_str.parse()
                    .map_err(|_| ParseError::InvalidFieldValue("NoRelatedSym"))?
            )),
            Tag::Headline => Ok(Field::Headline(value_str.to_string())),
            Tag::MDReqID => Ok(Field::MDReqID(value_str.to_string())),
            Tag::SubscriptionRequestType => Ok(Field::SubscriptionRequestType(SubscriptionRequestType::try_from(value_str)?)),
            Tag::MarketDepth => Ok(Field::MarketDepth(
                value_str.parse()
                    .map_err(|_| ParseError::InvalidFieldValue("MarketDepth"))?
            )),
            Tag::AggregatedBook => Ok(Field::AggregatedBook(AggregatedBook::try_from(value_str)?)),
            Tag::NoMDEntryTypes => Ok(Field::NoMDEntryTypes(
                value_str.parse()
                    .map_err(|_| ParseError::InvalidFieldValue("NoMDEntryTypes"))?
            )),
            Tag::NoMDEntries => Ok(Field::NoMDEntries(
                value_str.parse()
                    .map_err(|_| ParseError::InvalidFieldValue("NoMDEntries"))?
            )),
            Tag::MDEntryType => Ok(Field::MDEntryType(MDEntryType::try_from(value_str)?)),
            Tag::MDEntryPx => Ok(Field::MDEntryPx(
                value_str.parse()
                    .map_err(|_| ParseError::InvalidFieldValue("MDEntryPx"))?
            )),
            Tag::MDEntrySize => Ok(Field::MDEntrySize(
                value_str.parse()
                    .map_err(|_| ParseError::InvalidFieldValue("MDEntrySize"))?
            )),
            Tag::MDUpdateAction => Ok(Field::MDUpdateAction(MDUpdateAction::try_from(value_str)?)),
            Tag::MDReqRejReason => Ok(Field::MDReqRejReason(MDReqRejReason::try_from(value_str)?)),
            Tag::InstrumentReqID => Ok(Field::InstrumentReqID(value_str.to_string())),
            Tag::RefTagID => Ok(Field::RefTagID(
                value_str.parse()
                    .map_err(|_| ParseError::InvalidFieldValue("RefTagID"))?
            )),
            Tag::RefMsgType => Ok(Field::RefMsgType(value_str.to_string())),
            Tag::SessionRejectReason => Ok(Field::SessionRejectReason(SessionRejectReason::try_from(value_str)?)),
            Tag::Username => Ok(Field::Username(value_str.to_string())),
            Tag::InstrumentListRequestType => Ok(Field::InstrumentListRequestType(InstrumentListRequestType::try_from(value_str)?)),
            Tag::MinTradeVol => Ok(Field::MinTradeVol(
                value_str.parse()
                    .map_err(|_| ParseError::InvalidFieldValue("MinTradeVol"))?
            )),
            Tag::LastFragment => Ok(Field::LastFragment(LastFragment::try_from(value_str)?)),
            Tag::MinPriceIncrement => Ok(Field::MinPriceIncrement(
                value_str.parse()
                    .map_err(|_| ParseError::InvalidFieldValue("MinPriceIncrement"))?
            )),
            Tag::TradeID => Ok(Field::TradeID(
                value_str.parse()
                    .map_err(|_| ParseError::InvalidFieldValue("TradeID"))?
            )),
            Tag::MaxTradeVol => Ok(Field::MaxTradeVol(
                value_str.parse()
                    .map_err(|_| ParseError::InvalidFieldValue("MaxTradeVol"))?
            )),
            Tag::AggressorSide => Ok(Field::AggressorSide(AggressorSide::try_from(value_str)?)),
            Tag::ReqID => Ok(Field::ReqID(value_str.to_string())),
            Tag::RecvWindow => Ok(Field::RecvWindow(
                value_str.parse()
                    .map_err(|_| ParseError::InvalidFieldValue("RecvWindow"))?
            )),
            Tag::NoLimitIndicators => Ok(Field::NoLimitIndicators(
                value_str.parse()
                    .map_err(|_| ParseError::InvalidFieldValue("NoLimitIndicators"))?
            )),
            Tag::LimitType => Ok(Field::LimitType(LimitType::try_from(value_str)?)),
            Tag::LimitCount => Ok(Field::LimitCount(
                value_str.parse()
                    .map_err(|_| ParseError::InvalidFieldValue("LimitCount"))?
            )),
            Tag::LimitMax => Ok(Field::LimitMax(
                value_str.parse()
                    .map_err(|_| ParseError::InvalidFieldValue("LimitMax"))?
            )),
            Tag::LimitResetInterval => Ok(Field::LimitResetInterval(
                value_str.parse()
                    .map_err(|_| ParseError::InvalidFieldValue("LimitResetInterval"))?
            )),
            Tag::LimitResetIntervalResolution => Ok(Field::LimitResetIntervalResolution(LimitResetIntervalResolution::try_from(value_str)?)),
            Tag::ErrorCode => Ok(Field::ErrorCode(
                value_str.parse()
                    .map_err(|_| ParseError::InvalidFieldValue("ErrorCode"))?
            )),
            Tag::MessageHandling => Ok(Field::MessageHandling(MessageHandling::try_from(value_str)?)),
            Tag::UUID => Ok(Field::UUID(value_str.to_string())),
            Tag::MinQtyIncrement => Ok(Field::MinQtyIncrement(
                value_str.parse()
                    .map_err(|_| ParseError::InvalidFieldValue("MinQtyIncrement"))?
            )),
            Tag::MarketMinTradeVol => Ok(Field::MarketMinTradeVol(
                value_str.parse()
                    .map_err(|_| ParseError::InvalidFieldValue("MarketMinTradeVol"))?
            )),
            Tag::MarketMaxTradeVol => Ok(Field::MarketMaxTradeVol(
                value_str.parse()
                    .map_err(|_| ParseError::InvalidFieldValue("MarketMaxTradeVol"))?
            )),
            Tag::MarketMinQtyIncrement => Ok(Field::MarketMinQtyIncrement(
                value_str.parse()
                    .map_err(|_| ParseError::InvalidFieldValue("MarketMinQtyIncrement"))?
            )),
            Tag::FirstBookUpdateID => Ok(Field::FirstBookUpdateID(
                value_str.parse()
                    .map_err(|_| ParseError::InvalidFieldValue("FirstBookUpdateID"))?
            )),
            Tag::LastBookUpdateID => Ok(Field::LastBookUpdateID(
                value_str.parse()
                    .map_err(|_| ParseError::InvalidFieldValue("LastBookUpdateID"))?
            )),
        }
    }
}
