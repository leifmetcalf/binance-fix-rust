// Generated from FIX XML specification
use crate::errors::ParseError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BeginString {
    #[default]
    Fix44,
}

impl TryFrom<&str> for BeginString {
    type Error = ParseError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "FIX.4.4" => Ok(BeginString::Fix44),
            _ => Err(ParseError::InvalidBeginString(value.to_string())),
        }
    }
}

impl From<BeginString> for &'static str {
    fn from(val: BeginString) -> Self {
        match val {
            BeginString::Fix44 => "FIX.4.4",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MsgType {
    #[default]
    Heartbeat,
    TestRequest,
    Reject,
    Logout,
    Logon,
    News,
    MarketDataRequest,
    MarketDataSnapshot,
    MarketDataIncrementalRefresh,
    MarketDataRequestReject,
    InstrumentListRequest,
    InstrumentList,
    LimitQuery,
    LimitResponse,
}

impl TryFrom<&str> for MsgType {
    type Error = ParseError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "0" => Ok(MsgType::Heartbeat),
            "1" => Ok(MsgType::TestRequest),
            "3" => Ok(MsgType::Reject),
            "5" => Ok(MsgType::Logout),
            "A" => Ok(MsgType::Logon),
            "B" => Ok(MsgType::News),
            "V" => Ok(MsgType::MarketDataRequest),
            "W" => Ok(MsgType::MarketDataSnapshot),
            "X" => Ok(MsgType::MarketDataIncrementalRefresh),
            "Y" => Ok(MsgType::MarketDataRequestReject),
            "x" => Ok(MsgType::InstrumentListRequest),
            "y" => Ok(MsgType::InstrumentList),
            "XLQ" => Ok(MsgType::LimitQuery),
            "XLR" => Ok(MsgType::LimitResponse),
            _ => Err(ParseError::InvalidMsgType(value.to_string())),
        }
    }
}

impl From<MsgType> for &'static str {
    fn from(val: MsgType) -> Self {
        match val {
            MsgType::Heartbeat => "0",
            MsgType::TestRequest => "1",
            MsgType::Reject => "3",
            MsgType::Logout => "5",
            MsgType::Logon => "A",
            MsgType::News => "B",
            MsgType::MarketDataRequest => "V",
            MsgType::MarketDataSnapshot => "W",
            MsgType::MarketDataIncrementalRefresh => "X",
            MsgType::MarketDataRequestReject => "Y",
            MsgType::InstrumentListRequest => "x",
            MsgType::InstrumentList => "y",
            MsgType::LimitQuery => "XLQ",
            MsgType::LimitResponse => "XLR",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EncryptMethod {
    #[default]
    None,
}

impl TryFrom<&str> for EncryptMethod {
    type Error = ParseError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "0" => Ok(EncryptMethod::None),
            _ => Err(ParseError::InvalidEncryptMethod(value.to_string())),
        }
    }
}

impl From<EncryptMethod> for &'static str {
    fn from(val: EncryptMethod) -> Self {
        match val {
            EncryptMethod::None => "0",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ResetSeqNumFlag {
    #[default]
    Yes,
    No,
}

impl TryFrom<&str> for ResetSeqNumFlag {
    type Error = ParseError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "Y" => Ok(ResetSeqNumFlag::Yes),
            "N" => Ok(ResetSeqNumFlag::No),
            _ => Err(ParseError::InvalidResetSeqNumFlag(value.to_string())),
        }
    }
}

impl From<ResetSeqNumFlag> for &'static str {
    fn from(val: ResetSeqNumFlag) -> Self {
        match val {
            ResetSeqNumFlag::Yes => "Y",
            ResetSeqNumFlag::No => "N",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SubscriptionRequestType {
    #[default]
    Subscribe,
    Unsubscribe,
}

impl TryFrom<&str> for SubscriptionRequestType {
    type Error = ParseError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "1" => Ok(SubscriptionRequestType::Subscribe),
            "2" => Ok(SubscriptionRequestType::Unsubscribe),
            _ => Err(ParseError::InvalidSubscriptionRequestType(value.to_string())),
        }
    }
}

impl From<SubscriptionRequestType> for &'static str {
    fn from(val: SubscriptionRequestType) -> Self {
        match val {
            SubscriptionRequestType::Subscribe => "1",
            SubscriptionRequestType::Unsubscribe => "2",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AggregatedBook {
    #[default]
    BookEntriesToBeAggregated,
}

impl TryFrom<&str> for AggregatedBook {
    type Error = ParseError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "Y" => Ok(AggregatedBook::BookEntriesToBeAggregated),
            _ => Err(ParseError::InvalidAggregatedBook(value.to_string())),
        }
    }
}

impl From<AggregatedBook> for &'static str {
    fn from(val: AggregatedBook) -> Self {
        match val {
            AggregatedBook::BookEntriesToBeAggregated => "Y",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MDEntryType {
    #[default]
    Bid,
    Offer,
    Trade,
}

impl TryFrom<&str> for MDEntryType {
    type Error = ParseError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "0" => Ok(MDEntryType::Bid),
            "1" => Ok(MDEntryType::Offer),
            "2" => Ok(MDEntryType::Trade),
            _ => Err(ParseError::InvalidMDEntryType(value.to_string())),
        }
    }
}

impl From<MDEntryType> for &'static str {
    fn from(val: MDEntryType) -> Self {
        match val {
            MDEntryType::Bid => "0",
            MDEntryType::Offer => "1",
            MDEntryType::Trade => "2",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MDUpdateAction {
    #[default]
    New,
    Change,
    Delete,
}

impl TryFrom<&str> for MDUpdateAction {
    type Error = ParseError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "0" => Ok(MDUpdateAction::New),
            "1" => Ok(MDUpdateAction::Change),
            "2" => Ok(MDUpdateAction::Delete),
            _ => Err(ParseError::InvalidMDUpdateAction(value.to_string())),
        }
    }
}

impl From<MDUpdateAction> for &'static str {
    fn from(val: MDUpdateAction) -> Self {
        match val {
            MDUpdateAction::New => "0",
            MDUpdateAction::Change => "1",
            MDUpdateAction::Delete => "2",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MDReqRejReason {
    #[default]
    DuplicateMdreqid,
    TooManySubscriptions,
}

impl TryFrom<&str> for MDReqRejReason {
    type Error = ParseError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "1" => Ok(MDReqRejReason::DuplicateMdreqid),
            "2" => Ok(MDReqRejReason::TooManySubscriptions),
            _ => Err(ParseError::InvalidMDReqRejReason(value.to_string())),
        }
    }
}

impl From<MDReqRejReason> for &'static str {
    fn from(val: MDReqRejReason) -> Self {
        match val {
            MDReqRejReason::DuplicateMdreqid => "1",
            MDReqRejReason::TooManySubscriptions => "2",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SessionRejectReason {
    #[default]
    InvalidTagNumber,
    RequiredTagMissing,
    TagNotDefinedForThisMessageType,
    UndefinedTag,
    ValueIsIncorrect,
    IncorrectDataFormatForValue,
    SignatureProblem,
    SendingtimeAccuracyProblem,
    TagAppearsMoreThanOnce,
    TagSpecifiedOutOfRequiredOrder,
    RepeatingGroupFieldsOutOfOrder,
    IncorrectNumingroupCountForRepeatingGroup,
    Other,
}

impl TryFrom<&str> for SessionRejectReason {
    type Error = ParseError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "0" => Ok(SessionRejectReason::InvalidTagNumber),
            "1" => Ok(SessionRejectReason::RequiredTagMissing),
            "2" => Ok(SessionRejectReason::TagNotDefinedForThisMessageType),
            "3" => Ok(SessionRejectReason::UndefinedTag),
            "5" => Ok(SessionRejectReason::ValueIsIncorrect),
            "6" => Ok(SessionRejectReason::IncorrectDataFormatForValue),
            "8" => Ok(SessionRejectReason::SignatureProblem),
            "10" => Ok(SessionRejectReason::SendingtimeAccuracyProblem),
            "13" => Ok(SessionRejectReason::TagAppearsMoreThanOnce),
            "14" => Ok(SessionRejectReason::TagSpecifiedOutOfRequiredOrder),
            "15" => Ok(SessionRejectReason::RepeatingGroupFieldsOutOfOrder),
            "16" => Ok(SessionRejectReason::IncorrectNumingroupCountForRepeatingGroup),
            "99" => Ok(SessionRejectReason::Other),
            _ => Err(ParseError::InvalidSessionRejectReason(value.to_string())),
        }
    }
}

impl From<SessionRejectReason> for &'static str {
    fn from(val: SessionRejectReason) -> Self {
        match val {
            SessionRejectReason::InvalidTagNumber => "0",
            SessionRejectReason::RequiredTagMissing => "1",
            SessionRejectReason::TagNotDefinedForThisMessageType => "2",
            SessionRejectReason::UndefinedTag => "3",
            SessionRejectReason::ValueIsIncorrect => "5",
            SessionRejectReason::IncorrectDataFormatForValue => "6",
            SessionRejectReason::SignatureProblem => "8",
            SessionRejectReason::SendingtimeAccuracyProblem => "10",
            SessionRejectReason::TagAppearsMoreThanOnce => "13",
            SessionRejectReason::TagSpecifiedOutOfRequiredOrder => "14",
            SessionRejectReason::RepeatingGroupFieldsOutOfOrder => "15",
            SessionRejectReason::IncorrectNumingroupCountForRepeatingGroup => "16",
            SessionRejectReason::Other => "99",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum InstrumentListRequestType {
    #[default]
    SingleInstrument,
    AllInstruments,
}

impl TryFrom<&str> for InstrumentListRequestType {
    type Error = ParseError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "0" => Ok(InstrumentListRequestType::SingleInstrument),
            "4" => Ok(InstrumentListRequestType::AllInstruments),
            _ => Err(ParseError::InvalidInstrumentListRequestType(value.to_string())),
        }
    }
}

impl From<InstrumentListRequestType> for &'static str {
    fn from(val: InstrumentListRequestType) -> Self {
        match val {
            InstrumentListRequestType::SingleInstrument => "0",
            InstrumentListRequestType::AllInstruments => "4",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LastFragment {
    #[default]
    NotLastMessage,
    LastMessage,
}

impl TryFrom<&str> for LastFragment {
    type Error = ParseError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "N" => Ok(LastFragment::NotLastMessage),
            "Y" => Ok(LastFragment::LastMessage),
            _ => Err(ParseError::InvalidLastFragment(value.to_string())),
        }
    }
}

impl From<LastFragment> for &'static str {
    fn from(val: LastFragment) -> Self {
        match val {
            LastFragment::NotLastMessage => "N",
            LastFragment::LastMessage => "Y",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AggressorSide {
    #[default]
    Buy,
    Sell,
}

impl TryFrom<&str> for AggressorSide {
    type Error = ParseError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "1" => Ok(AggressorSide::Buy),
            "2" => Ok(AggressorSide::Sell),
            _ => Err(ParseError::InvalidAggressorSide(value.to_string())),
        }
    }
}

impl From<AggressorSide> for &'static str {
    fn from(val: AggressorSide) -> Self {
        match val {
            AggressorSide::Buy => "1",
            AggressorSide::Sell => "2",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LimitType {
    #[default]
    MessageLimit,
    SubscriptionLimit,
}

impl TryFrom<&str> for LimitType {
    type Error = ParseError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "2" => Ok(LimitType::MessageLimit),
            "3" => Ok(LimitType::SubscriptionLimit),
            _ => Err(ParseError::InvalidLimitType(value.to_string())),
        }
    }
}

impl From<LimitType> for &'static str {
    fn from(val: LimitType) -> Self {
        match val {
            LimitType::MessageLimit => "2",
            LimitType::SubscriptionLimit => "3",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LimitResetIntervalResolution {
    #[default]
    Second,
    Minute,
    Hour,
    Day,
}

impl TryFrom<&str> for LimitResetIntervalResolution {
    type Error = ParseError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "s" => Ok(LimitResetIntervalResolution::Second),
            "m" => Ok(LimitResetIntervalResolution::Minute),
            "h" => Ok(LimitResetIntervalResolution::Hour),
            "d" => Ok(LimitResetIntervalResolution::Day),
            _ => Err(ParseError::InvalidLimitResetIntervalResolution(value.to_string())),
        }
    }
}

impl From<LimitResetIntervalResolution> for &'static str {
    fn from(val: LimitResetIntervalResolution) -> Self {
        match val {
            LimitResetIntervalResolution::Second => "s",
            LimitResetIntervalResolution::Minute => "m",
            LimitResetIntervalResolution::Hour => "h",
            LimitResetIntervalResolution::Day => "d",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MessageHandling {
    #[default]
    Unordered,
    Sequential,
}

impl TryFrom<&str> for MessageHandling {
    type Error = ParseError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "1" => Ok(MessageHandling::Unordered),
            "2" => Ok(MessageHandling::Sequential),
            _ => Err(ParseError::InvalidMessageHandling(value.to_string())),
        }
    }
}

impl From<MessageHandling> for &'static str {
    fn from(val: MessageHandling) -> Self {
        match val {
            MessageHandling::Unordered => "1",
            MessageHandling::Sequential => "2",
        }
    }
}
