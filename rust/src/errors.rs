// Generated from FIX XML specification
use thiserror::Error;

#[derive(Error, Debug)]
pub enum ParseError {
    #[error("Unknown tag: {0}")]
    UnknownTag(u32),
    
    #[error("Invalid tag format")]
    InvalidTagFormat,
    
    #[error("Invalid field value for {0}")]
    InvalidFieldValue(&'static str),
    
    #[error("Missing required field: {0}")]
    MissingRequired(&'static str),
    
    #[error("Unexpected end of message")]
    UnexpectedEnd,
    
    #[error("Unexpected field in group")]
    UnexpectedFieldInGroup,

    #[error("Unexpected field in message")]
    UnexpectedFieldInMessage,

    #[error("Invalid BeginString: {0}")]
    InvalidBeginString(String),

    #[error("Invalid MsgType: {0}")]
    InvalidMsgType(String),

    #[error("Invalid EncryptMethod: {0}")]
    InvalidEncryptMethod(String),

    #[error("Invalid ResetSeqNumFlag: {0}")]
    InvalidResetSeqNumFlag(String),

    #[error("Invalid SubscriptionRequestType: {0}")]
    InvalidSubscriptionRequestType(String),

    #[error("Invalid AggregatedBook: {0}")]
    InvalidAggregatedBook(String),

    #[error("Invalid MDEntryType: {0}")]
    InvalidMDEntryType(String),

    #[error("Invalid MDUpdateAction: {0}")]
    InvalidMDUpdateAction(String),

    #[error("Invalid MDReqRejReason: {0}")]
    InvalidMDReqRejReason(String),

    #[error("Invalid SessionRejectReason: {0}")]
    InvalidSessionRejectReason(String),

    #[error("Invalid InstrumentListRequestType: {0}")]
    InvalidInstrumentListRequestType(String),

    #[error("Invalid LastFragment: {0}")]
    InvalidLastFragment(String),

    #[error("Invalid AggressorSide: {0}")]
    InvalidAggressorSide(String),

    #[error("Invalid LimitType: {0}")]
    InvalidLimitType(String),

    #[error("Invalid LimitResetIntervalResolution: {0}")]
    InvalidLimitResetIntervalResolution(String),

    #[error("Invalid MessageHandling: {0}")]
    InvalidMessageHandling(String),

}
