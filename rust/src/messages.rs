// Generated from FIX XML specification
use crate::errors::ParseError;
use crate::parser::Parser;
use crate::fields::Field;
use crate::enums::*;
use crate::groups::*;
use jiff::Zoned;

/// Trait for parsing message bodies
pub trait ParseMessageBody: Sized {
    fn parse_body(parser: &mut Parser) -> Result<Self, ParseError>;
}

/// Main message structure with header fields and body
#[derive(Debug, Clone, PartialEq)]
pub struct Message {
    pub sender_comp_id: String,
    pub target_comp_id: String,
    pub msg_seq_num: u32,
    pub sending_time: Zoned,
    pub body: MessageContent,
}

/// Enum containing all possible message bodies
#[derive(Debug, Clone, PartialEq)]
pub enum MessageContent {
    Heartbeat(Heartbeat),
    TestRequest(TestRequest),
    Reject(Reject),
    Logout(Logout),
    Logon(Logon),
    LimitQuery(LimitQuery),
    LimitResponse(LimitResponse),
    InstrumentListRequest(InstrumentListRequest),
    InstrumentList(InstrumentList),
    MarketDataRequest(MarketDataRequest),
    MarketDataRequestReject(MarketDataRequestReject),
    MarketDataSnapshot(MarketDataSnapshot),
    MarketDataIncrementalRefresh(MarketDataIncrementalRefresh),
    News(News),
}

impl Message {
    /// Parse a message from a buffer, returning Ok(None) if incomplete
    /// Returns Ok(Some((message, bytes_consumed))) if a complete message was parsed
    pub fn parse_from_buffer(buffer: &[u8]) -> Result<Option<(Self, usize)>, ParseError> {
        let buffer_str = std::str::from_utf8(buffer)
            .map_err(|_| ParseError::InvalidFieldValue("UTF-8"))?;
        let mut parser = Parser::new(buffer_str);
        
        // Parse BeginString (8)
        let _begin_string = match parser.next_field() {
            Some(Ok(Field::BeginString(v))) => v,
            Some(Ok(_)) => return Err(ParseError::UnexpectedFieldInMessage),
            Some(Err(e)) => return Err(e),
            None => return Ok(None), // Incomplete message
        };
        
        // Parse BodyLength (9)
        let body_length = match parser.next_field() {
            Some(Ok(Field::BodyLength(v))) => v as usize,
            Some(Ok(_)) => return Err(ParseError::UnexpectedFieldInMessage),
            Some(Err(e)) => return Err(e),
            None => return Ok(None), // Incomplete message
        };
        
        // Calculate how many bytes we've consumed so far
        let header_consumed = buffer_str.len() - parser.remaining.len();
        
        // Check if we have the complete message body + checksum
        // Body length doesn't include BeginString, BodyLength, or CheckSum
        // CheckSum is always "10=NNN\x01" (7 bytes)
        let total_msg_len = header_consumed + body_length + 7;
        if buffer.len() < total_msg_len {
            return Ok(None); // Incomplete message
        }
        
        // Create a new parser for just the body portion
        let body_data = &buffer_str[header_consumed..header_consumed + body_length];
        let mut parser = Parser::new(body_data);
        
        // Parse header fields from the body
        // MsgType (35) is guaranteed to be third
        let msg_type = match parser.next_field() {
            Some(Ok(Field::MsgType(v))) => v,
            Some(Ok(_)) => return Err(ParseError::UnexpectedFieldInMessage),
            Some(Err(e)) => return Err(e),
            None => return Err(ParseError::UnexpectedEnd),
        };
        
        // Parse remaining header fields (34, 49, 52, 56) which can be in any order
        let mut msg_seq_num = None;
        let mut sender_comp_id = None;
        let mut sending_time = None;
        let mut target_comp_id = None;
        
        // We need to parse exactly 4 more header fields
        for _ in 0..4 {
            match parser.next_field() {
                Some(Ok(Field::MsgSeqNum(v))) => msg_seq_num = Some(v),
                Some(Ok(Field::SenderCompID(v))) => sender_comp_id = Some(v),
                Some(Ok(Field::SendingTime(v))) => sending_time = Some(v),
                Some(Ok(Field::TargetCompID(v))) => target_comp_id = Some(v),
                Some(Ok(_)) => return Err(ParseError::UnexpectedFieldInMessage),
                Some(Err(e)) => return Err(e),
                None => return Err(ParseError::UnexpectedEnd),
            }
        }
        
        // Ensure all required header fields were present
        let msg_seq_num = msg_seq_num.ok_or(ParseError::MissingRequired("MsgSeqNum"))?;
        let sender_comp_id = sender_comp_id.ok_or(ParseError::MissingRequired("SenderCompID"))?;
        let sending_time = sending_time.ok_or(ParseError::MissingRequired("SendingTime"))?;
        let target_comp_id = target_comp_id.ok_or(ParseError::MissingRequired("TargetCompID"))?;
        
        // Parse body based on message type
        let body = match msg_type {
            MsgType::Heartbeat => {
                match Heartbeat::parse_body(&mut parser) {
                    Ok(msg) => MessageContent::Heartbeat(msg),
                    Err(e) => return Err(e),
                }
            }
            MsgType::TestRequest => {
                match TestRequest::parse_body(&mut parser) {
                    Ok(msg) => MessageContent::TestRequest(msg),
                    Err(e) => return Err(e),
                }
            }
            MsgType::Reject => {
                match Reject::parse_body(&mut parser) {
                    Ok(msg) => MessageContent::Reject(msg),
                    Err(e) => return Err(e),
                }
            }
            MsgType::Logout => {
                match Logout::parse_body(&mut parser) {
                    Ok(msg) => MessageContent::Logout(msg),
                    Err(e) => return Err(e),
                }
            }
            MsgType::Logon => {
                match Logon::parse_body(&mut parser) {
                    Ok(msg) => MessageContent::Logon(msg),
                    Err(e) => return Err(e),
                }
            }
            MsgType::LimitQuery => {
                match LimitQuery::parse_body(&mut parser) {
                    Ok(msg) => MessageContent::LimitQuery(msg),
                    Err(e) => return Err(e),
                }
            }
            MsgType::LimitResponse => {
                match LimitResponse::parse_body(&mut parser) {
                    Ok(msg) => MessageContent::LimitResponse(msg),
                    Err(e) => return Err(e),
                }
            }
            MsgType::InstrumentListRequest => {
                match InstrumentListRequest::parse_body(&mut parser) {
                    Ok(msg) => MessageContent::InstrumentListRequest(msg),
                    Err(e) => return Err(e),
                }
            }
            MsgType::InstrumentList => {
                match InstrumentList::parse_body(&mut parser) {
                    Ok(msg) => MessageContent::InstrumentList(msg),
                    Err(e) => return Err(e),
                }
            }
            MsgType::MarketDataRequest => {
                match MarketDataRequest::parse_body(&mut parser) {
                    Ok(msg) => MessageContent::MarketDataRequest(msg),
                    Err(e) => return Err(e),
                }
            }
            MsgType::MarketDataRequestReject => {
                match MarketDataRequestReject::parse_body(&mut parser) {
                    Ok(msg) => MessageContent::MarketDataRequestReject(msg),
                    Err(e) => return Err(e),
                }
            }
            MsgType::MarketDataSnapshot => {
                match MarketDataSnapshot::parse_body(&mut parser) {
                    Ok(msg) => MessageContent::MarketDataSnapshot(msg),
                    Err(e) => return Err(e),
                }
            }
            MsgType::MarketDataIncrementalRefresh => {
                match MarketDataIncrementalRefresh::parse_body(&mut parser) {
                    Ok(msg) => MessageContent::MarketDataIncrementalRefresh(msg),
                    Err(e) => return Err(e),
                }
            }
            MsgType::News => {
                match News::parse_body(&mut parser) {
                    Ok(msg) => MessageContent::News(msg),
                    Err(e) => return Err(e),
                }
            }
        };
        
        // Verify checksum is present (we don't validate the value, just that it's there)
        let checksum_data = &buffer_str[header_consumed + body_length..total_msg_len];
        if !checksum_data.starts_with("10=") || !checksum_data.ends_with('\x01') {
            return Err(ParseError::UnexpectedFieldInMessage);
        }
        
        Ok(Some((Message {
            sender_comp_id,
            target_comp_id,
            msg_seq_num,
            sending_time,
            body,
        }, total_msg_len)))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Heartbeat {
    pub test_req_id: Option<String>,
}

impl ParseMessageBody for Heartbeat {
    fn parse_body(parser: &mut Parser) -> Result<Self, ParseError> {
        let mut test_req_id = None;

        while let Some(field) = parser.next_field() {
            match field? {
                Field::TestReqID(v) => test_req_id = Some(v),
                // Allow standard FIX header/trailer fields
                Field::BeginString(_) | Field::BodyLength(_) | Field::MsgType(_) |
                Field::SenderCompID(_) | Field::TargetCompID(_) | Field::MsgSeqNum(_) |
                Field::SendingTime(_) | Field::CheckSum(_) => {}
                _ => return Err(ParseError::UnexpectedFieldInMessage),
            }
        }

        Ok(Heartbeat {
            test_req_id,
        })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct TestRequest {
    pub test_req_id: String,
}

impl ParseMessageBody for TestRequest {
    fn parse_body(parser: &mut Parser) -> Result<Self, ParseError> {
        let mut test_req_id = None;

        while let Some(field) = parser.next_field() {
            match field? {
                Field::TestReqID(v) => test_req_id = Some(v),
                // Allow standard FIX header/trailer fields
                Field::BeginString(_) | Field::BodyLength(_) | Field::MsgType(_) |
                Field::SenderCompID(_) | Field::TargetCompID(_) | Field::MsgSeqNum(_) |
                Field::SendingTime(_) | Field::CheckSum(_) => {}
                _ => return Err(ParseError::UnexpectedFieldInMessage),
            }
        }

        Ok(TestRequest {
            test_req_id: test_req_id
                .ok_or(ParseError::MissingRequired("TestReqID"))?,
        })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Reject {
    pub ref_seq_num: Option<i64>,
    pub ref_tag_id: Option<i64>,
    pub ref_msg_type: Option<String>,
    pub session_reject_reason: Option<SessionRejectReason>,
    pub error_code: Option<i64>,
    pub text: Option<String>,
}

impl ParseMessageBody for Reject {
    fn parse_body(parser: &mut Parser) -> Result<Self, ParseError> {
        let mut ref_seq_num = None;
        let mut ref_tag_id = None;
        let mut ref_msg_type = None;
        let mut session_reject_reason = None;
        let mut error_code = None;
        let mut text = None;

        while let Some(field) = parser.next_field() {
            match field? {
                Field::RefSeqNum(v) => ref_seq_num = Some(v),
                Field::RefTagID(v) => ref_tag_id = Some(v),
                Field::RefMsgType(v) => ref_msg_type = Some(v),
                Field::SessionRejectReason(v) => session_reject_reason = Some(v),
                Field::ErrorCode(v) => error_code = Some(v),
                Field::Text(v) => text = Some(v),
                // Allow standard FIX header/trailer fields
                Field::BeginString(_) | Field::BodyLength(_) | Field::MsgType(_) |
                Field::SenderCompID(_) | Field::TargetCompID(_) | Field::MsgSeqNum(_) |
                Field::SendingTime(_) | Field::CheckSum(_) => {}
                _ => return Err(ParseError::UnexpectedFieldInMessage),
            }
        }

        Ok(Reject {
            ref_seq_num,
            ref_tag_id,
            ref_msg_type,
            session_reject_reason,
            error_code,
            text,
        })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Logout {
    pub text: Option<String>,
}

impl ParseMessageBody for Logout {
    fn parse_body(parser: &mut Parser) -> Result<Self, ParseError> {
        let mut text = None;

        while let Some(field) = parser.next_field() {
            match field? {
                Field::Text(v) => text = Some(v),
                // Allow standard FIX header/trailer fields
                Field::BeginString(_) | Field::BodyLength(_) | Field::MsgType(_) |
                Field::SenderCompID(_) | Field::TargetCompID(_) | Field::MsgSeqNum(_) |
                Field::SendingTime(_) | Field::CheckSum(_) => {}
                _ => return Err(ParseError::UnexpectedFieldInMessage),
            }
        }

        Ok(Logout {
            text,
        })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Logon {
    pub encrypt_method: Option<EncryptMethod>,
    pub heart_bt_int: i64,
    pub raw_data_length: Option<u64>,
    pub raw_data: Option<String>,
    pub reset_seq_num_flag: Option<ResetSeqNumFlag>,
    pub username: Option<String>,
    pub message_handling: Option<MessageHandling>,
    pub uuid: Option<String>,
}

impl ParseMessageBody for Logon {
    fn parse_body(parser: &mut Parser) -> Result<Self, ParseError> {
        let mut encrypt_method = None;
        let mut heart_bt_int = None;
        let mut raw_data_length = None;
        let mut raw_data = None;
        let mut reset_seq_num_flag = None;
        let mut username = None;
        let mut message_handling = None;
        let mut uuid = None;

        while let Some(field) = parser.next_field() {
            match field? {
                Field::EncryptMethod(v) => encrypt_method = Some(v),
                Field::HeartBtInt(v) => heart_bt_int = Some(v),
                Field::RawDataLength(v) => raw_data_length = Some(v),
                Field::RawData(v) => raw_data = Some(v),
                Field::ResetSeqNumFlag(v) => reset_seq_num_flag = Some(v),
                Field::Username(v) => username = Some(v),
                Field::MessageHandling(v) => message_handling = Some(v),
                Field::UUID(v) => uuid = Some(v),
                // Allow standard FIX header/trailer fields
                Field::BeginString(_) | Field::BodyLength(_) | Field::MsgType(_) |
                Field::SenderCompID(_) | Field::TargetCompID(_) | Field::MsgSeqNum(_) |
                Field::SendingTime(_) | Field::CheckSum(_) => {}
                _ => return Err(ParseError::UnexpectedFieldInMessage),
            }
        }

        Ok(Logon {
            encrypt_method,
            heart_bt_int: heart_bt_int
                .ok_or(ParseError::MissingRequired("HeartBtInt"))?,
            raw_data_length,
            raw_data,
            reset_seq_num_flag,
            username,
            message_handling,
            uuid,
        })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct LimitQuery {
    pub req_id: String,
}

impl ParseMessageBody for LimitQuery {
    fn parse_body(parser: &mut Parser) -> Result<Self, ParseError> {
        let mut req_id = None;

        while let Some(field) = parser.next_field() {
            match field? {
                Field::ReqID(v) => req_id = Some(v),
                // Allow standard FIX header/trailer fields
                Field::BeginString(_) | Field::BodyLength(_) | Field::MsgType(_) |
                Field::SenderCompID(_) | Field::TargetCompID(_) | Field::MsgSeqNum(_) |
                Field::SendingTime(_) | Field::CheckSum(_) => {}
                _ => return Err(ParseError::UnexpectedFieldInMessage),
            }
        }

        Ok(LimitQuery {
            req_id: req_id
                .ok_or(ParseError::MissingRequired("ReqID"))?,
        })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct LimitResponse {
    pub req_id: String,
    pub limit_indicators: Vec<LimitResponseLimitIndicators>,
}

impl ParseMessageBody for LimitResponse {
    fn parse_body(parser: &mut Parser) -> Result<Self, ParseError> {
        let mut req_id = None;
        let mut limit_indicators = Vec::new();

        while let Some(field) = parser.next_field() {
            match field? {
                Field::ReqID(v) => req_id = Some(v),
                Field::NoLimitIndicators(count) => {
                    limit_indicators = parse_group_limit_response_no_limit_indicators(parser, count)?;
                }
                // Allow standard FIX header/trailer fields
                Field::BeginString(_) | Field::BodyLength(_) | Field::MsgType(_) |
                Field::SenderCompID(_) | Field::TargetCompID(_) | Field::MsgSeqNum(_) |
                Field::SendingTime(_) | Field::CheckSum(_) => {}
                _ => return Err(ParseError::UnexpectedFieldInMessage),
            }
        }

        Ok(LimitResponse {
            req_id: req_id
                .ok_or(ParseError::MissingRequired("ReqID"))?,
            limit_indicators,
        })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct InstrumentListRequest {
    pub instrument_req_id: String,
    pub instrument_list_request_type: InstrumentListRequestType,
    pub symbol: Option<String>,
}

impl ParseMessageBody for InstrumentListRequest {
    fn parse_body(parser: &mut Parser) -> Result<Self, ParseError> {
        let mut instrument_req_id = None;
        let mut instrument_list_request_type = None;
        let mut symbol = None;

        while let Some(field) = parser.next_field() {
            match field? {
                Field::InstrumentReqID(v) => instrument_req_id = Some(v),
                Field::InstrumentListRequestType(v) => instrument_list_request_type = Some(v),
                Field::Symbol(v) => symbol = Some(v),
                // Allow standard FIX header/trailer fields
                Field::BeginString(_) | Field::BodyLength(_) | Field::MsgType(_) |
                Field::SenderCompID(_) | Field::TargetCompID(_) | Field::MsgSeqNum(_) |
                Field::SendingTime(_) | Field::CheckSum(_) => {}
                _ => return Err(ParseError::UnexpectedFieldInMessage),
            }
        }

        Ok(InstrumentListRequest {
            instrument_req_id: instrument_req_id
                .ok_or(ParseError::MissingRequired("InstrumentReqID"))?,
            instrument_list_request_type: instrument_list_request_type
                .ok_or(ParseError::MissingRequired("InstrumentListRequestType"))?,
            symbol,
        })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct InstrumentList {
    pub instrument_req_id: String,
    pub related_sym: Vec<InstrumentListRelatedSym>,
}

impl ParseMessageBody for InstrumentList {
    fn parse_body(parser: &mut Parser) -> Result<Self, ParseError> {
        let mut instrument_req_id = None;
        let mut related_sym = Vec::new();

        while let Some(field) = parser.next_field() {
            match field? {
                Field::InstrumentReqID(v) => instrument_req_id = Some(v),
                Field::NoRelatedSym(count) => {
                    related_sym = parse_group_instrument_list_no_related_sym(parser, count)?;
                }
                // Allow standard FIX header/trailer fields
                Field::BeginString(_) | Field::BodyLength(_) | Field::MsgType(_) |
                Field::SenderCompID(_) | Field::TargetCompID(_) | Field::MsgSeqNum(_) |
                Field::SendingTime(_) | Field::CheckSum(_) => {}
                _ => return Err(ParseError::UnexpectedFieldInMessage),
            }
        }

        Ok(InstrumentList {
            instrument_req_id: instrument_req_id
                .ok_or(ParseError::MissingRequired("InstrumentReqID"))?,
            related_sym,
        })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct MarketDataRequest {
    pub md_req_id: String,
    pub subscription_request_type: SubscriptionRequestType,
    pub market_depth: Option<i64>,
    pub aggregated_book: Option<AggregatedBook>,
    pub related_sym: Vec<MarketDataRequestRelatedSym>,
    pub md_entry_types: Vec<MarketDataRequestMDEntryTypes>,
}

impl ParseMessageBody for MarketDataRequest {
    fn parse_body(parser: &mut Parser) -> Result<Self, ParseError> {
        let mut md_req_id = None;
        let mut subscription_request_type = None;
        let mut market_depth = None;
        let mut aggregated_book = None;
        let mut related_sym = Vec::new();
        let mut md_entry_types = Vec::new();

        while let Some(field) = parser.next_field() {
            match field? {
                Field::MDReqID(v) => md_req_id = Some(v),
                Field::SubscriptionRequestType(v) => subscription_request_type = Some(v),
                Field::MarketDepth(v) => market_depth = Some(v),
                Field::AggregatedBook(v) => aggregated_book = Some(v),
                Field::NoRelatedSym(count) => {
                    related_sym = parse_group_market_data_request_no_related_sym(parser, count)?;
                }
                Field::NoMDEntryTypes(count) => {
                    md_entry_types = parse_group_market_data_request_no_md_entry_types(parser, count)?;
                }
                // Allow standard FIX header/trailer fields
                Field::BeginString(_) | Field::BodyLength(_) | Field::MsgType(_) |
                Field::SenderCompID(_) | Field::TargetCompID(_) | Field::MsgSeqNum(_) |
                Field::SendingTime(_) | Field::CheckSum(_) => {}
                _ => return Err(ParseError::UnexpectedFieldInMessage),
            }
        }

        Ok(MarketDataRequest {
            md_req_id: md_req_id
                .ok_or(ParseError::MissingRequired("MDReqID"))?,
            subscription_request_type: subscription_request_type
                .ok_or(ParseError::MissingRequired("SubscriptionRequestType"))?,
            market_depth,
            aggregated_book,
            related_sym,
            md_entry_types,
        })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct MarketDataRequestReject {
    pub md_req_id: String,
    pub md_req_rej_reason: Option<MDReqRejReason>,
    pub error_code: Option<i64>,
    pub text: Option<String>,
}

impl ParseMessageBody for MarketDataRequestReject {
    fn parse_body(parser: &mut Parser) -> Result<Self, ParseError> {
        let mut md_req_id = None;
        let mut md_req_rej_reason = None;
        let mut error_code = None;
        let mut text = None;

        while let Some(field) = parser.next_field() {
            match field? {
                Field::MDReqID(v) => md_req_id = Some(v),
                Field::MDReqRejReason(v) => md_req_rej_reason = Some(v),
                Field::ErrorCode(v) => error_code = Some(v),
                Field::Text(v) => text = Some(v),
                // Allow standard FIX header/trailer fields
                Field::BeginString(_) | Field::BodyLength(_) | Field::MsgType(_) |
                Field::SenderCompID(_) | Field::TargetCompID(_) | Field::MsgSeqNum(_) |
                Field::SendingTime(_) | Field::CheckSum(_) => {}
                _ => return Err(ParseError::UnexpectedFieldInMessage),
            }
        }

        Ok(MarketDataRequestReject {
            md_req_id: md_req_id
                .ok_or(ParseError::MissingRequired("MDReqID"))?,
            md_req_rej_reason,
            error_code,
            text,
        })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct MarketDataSnapshot {
    pub md_req_id: String,
    pub symbol: String,
    pub last_book_update_id: Option<i64>,
    pub md_entries: Vec<MarketDataSnapshotMDEntries>,
}

impl ParseMessageBody for MarketDataSnapshot {
    fn parse_body(parser: &mut Parser) -> Result<Self, ParseError> {
        let mut md_req_id = None;
        let mut symbol = None;
        let mut last_book_update_id = None;
        let mut md_entries = Vec::new();

        while let Some(field) = parser.next_field() {
            match field? {
                Field::MDReqID(v) => md_req_id = Some(v),
                Field::Symbol(v) => symbol = Some(v),
                Field::LastBookUpdateID(v) => last_book_update_id = Some(v),
                Field::NoMDEntries(count) => {
                    md_entries = parse_group_market_data_snapshot_no_md_entries(parser, count)?;
                }
                // Allow standard FIX header/trailer fields
                Field::BeginString(_) | Field::BodyLength(_) | Field::MsgType(_) |
                Field::SenderCompID(_) | Field::TargetCompID(_) | Field::MsgSeqNum(_) |
                Field::SendingTime(_) | Field::CheckSum(_) => {}
                _ => return Err(ParseError::UnexpectedFieldInMessage),
            }
        }

        Ok(MarketDataSnapshot {
            md_req_id: md_req_id
                .ok_or(ParseError::MissingRequired("MDReqID"))?,
            symbol: symbol
                .ok_or(ParseError::MissingRequired("Symbol"))?,
            last_book_update_id,
            md_entries,
        })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct MarketDataIncrementalRefresh {
    pub md_req_id: String,
    pub last_fragment: Option<LastFragment>,
    pub md_entries: Vec<MarketDataIncrementalRefreshMDEntries>,
}

impl ParseMessageBody for MarketDataIncrementalRefresh {
    fn parse_body(parser: &mut Parser) -> Result<Self, ParseError> {
        let mut md_req_id = None;
        let mut last_fragment = None;
        let mut md_entries = Vec::new();

        while let Some(field) = parser.next_field() {
            match field? {
                Field::MDReqID(v) => md_req_id = Some(v),
                Field::LastFragment(v) => last_fragment = Some(v),
                Field::NoMDEntries(count) => {
                    md_entries = parse_group_market_data_incremental_refresh_no_md_entries(parser, count)?;
                }
                // Allow standard FIX header/trailer fields
                Field::BeginString(_) | Field::BodyLength(_) | Field::MsgType(_) |
                Field::SenderCompID(_) | Field::TargetCompID(_) | Field::MsgSeqNum(_) |
                Field::SendingTime(_) | Field::CheckSum(_) => {}
                _ => return Err(ParseError::UnexpectedFieldInMessage),
            }
        }

        Ok(MarketDataIncrementalRefresh {
            md_req_id: md_req_id
                .ok_or(ParseError::MissingRequired("MDReqID"))?,
            last_fragment,
            md_entries,
        })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct News {
    pub headline: String,
}

impl ParseMessageBody for News {
    fn parse_body(parser: &mut Parser) -> Result<Self, ParseError> {
        let mut headline = None;

        while let Some(field) = parser.next_field() {
            match field? {
                Field::Headline(v) => headline = Some(v),
                // Allow standard FIX header/trailer fields
                Field::BeginString(_) | Field::BodyLength(_) | Field::MsgType(_) |
                Field::SenderCompID(_) | Field::TargetCompID(_) | Field::MsgSeqNum(_) |
                Field::SendingTime(_) | Field::CheckSum(_) => {}
                _ => return Err(ParseError::UnexpectedFieldInMessage),
            }
        }

        Ok(News {
            headline: headline
                .ok_or(ParseError::MissingRequired("Headline"))?,
        })
    }
}
