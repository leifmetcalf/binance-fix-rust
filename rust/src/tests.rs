#[cfg(test)]
mod tests {
    use crate::messages::*;
    use crate::parser::Parser;
    use crate::fields::Field;
    use crate::enums::*;
    
    // Helper to convert pipe-delimited FIX message to SOH-delimited
    fn pipe_to_soh(msg: &str) -> String {
        msg.replace('|', "\x01")
    }
    
    // Helper to parse a complete message from a string
    fn parse_message(msg: &str) -> Message {
        Message::parse_from_buffer(msg.as_bytes())
            .expect("parse error")
            .expect("incomplete message")
            .0
    }

    #[test]
    fn test_logon_request_parsing() {
        // Sample Logon request from fix-api.md
        let msg = pipe_to_soh("8=FIX.4.4|9=248|35=A|34=1|49=5JQmUOsm|52=20240612-08:52:21.613|56=SPOT|95=88|96=KhJLbZqADWknfTAcp0ZjyNz36Kxa4ffvpNf9nTIc+K5l35h+vA1vzDRvLAEQckyl6VDOwJ53NOBnmmRYxQvQBQ==|98=0|108=30|141=Y|553=W5rcOD30c0gT4jHK8oX5d5NbzWoa0k4SFVoTHIFNJVZ3NuRpYb6ZyJznj8THyx5d|25035=1|10=000|");
        
        let expected = Logon {
            encrypt_method: Some(EncryptMethod::None),
            heart_bt_int: 30,
            raw_data_length: Some(88),
            raw_data: Some("KhJLbZqADWknfTAcp0ZjyNz36Kxa4ffvpNf9nTIc+K5l35h+vA1vzDRvLAEQckyl6VDOwJ53NOBnmmRYxQvQBQ==".to_string()),
            reset_seq_num_flag: Some(ResetSeqNumFlag::Yes),
            username: Some("W5rcOD30c0gT4jHK8oX5d5NbzWoa0k4SFVoTHIFNJVZ3NuRpYb6ZyJznj8THyx5d".to_string()),
            message_handling: Some(MessageHandling::Unordered),
            uuid: None,
        };
        
        // Parse the full message and extract the Logon body
        let message = parse_message(&msg);
        assert_eq!(message.sender_comp_id, "5JQmUOsm");
        assert_eq!(message.target_comp_id, "SPOT");
        assert_eq!(message.msg_seq_num, 1);
        match message.body {
            MessageContent::Logon(logon) => assert_eq!(logon, expected),
            _ => panic!("Expected Logon message"),
        }
    }

    #[test]
    fn test_logon_response_parsing() {
        // Sample Logon response from fix-api.md
        let msg = pipe_to_soh("8=FIX.4.4|9=113|35=A|34=1|49=SPOT|52=20240612-08:52:21.636837|56=5JQmUOsm|98=0|108=30|25037=4392a152-3481-4499-921a-6d42c50702e2|10=051|");
        
        let expected = Logon {
            encrypt_method: Some(EncryptMethod::None),
            heart_bt_int: 30,
            raw_data_length: None,
            raw_data: None,
            reset_seq_num_flag: None,
            username: None,
            message_handling: None,
            uuid: Some("4392a152-3481-4499-921a-6d42c50702e2".to_string()),
        };
        
        let message = parse_message(&msg);
        match message.body {
            MessageContent::Logon(logon) => assert_eq!(logon, expected),
            _ => panic!("Expected Logon message"),
        }
    }

    #[test]
    fn test_logout_parsing() {
        // Sample Logout from fix-api.md
        let msg = pipe_to_soh("8=FIX.4.4|9=55|35=5|34=3|49=GhQHzrLR|52=20240611-09:44:25.543|56=SPOT|10=249|");
        
        let expected = Logout {
            text: None,
        };
        
        let message = parse_message(&msg);
        match message.body {
            MessageContent::Logout(logout) => assert_eq!(logout, expected),
            _ => panic!("Expected Logout message"),
        }
    }

    #[test]
    fn test_heartbeat_parsing() {
        // Simple Heartbeat message (not in samples, create a minimal one)
        let msg = pipe_to_soh("8=FIX.4.4|9=51|35=0|34=1|49=SPOT|52=20240612-08:52:21.636|56=TEST|10=000|");
        
        let expected = Heartbeat {
            test_req_id: None,
        };
        
        let message = parse_message(&msg);
        match message.body {
            MessageContent::Heartbeat(heartbeat) => assert_eq!(heartbeat, expected),
            _ => panic!("Expected Heartbeat message"),
        }
    }

    #[test]
    fn test_reject_parsing() {
        // Reject message with RefSeqNum and Text (not in samples, create one)
        let msg = pipe_to_soh("8=FIX.4.4|9=94|35=3|34=1|49=SPOT|52=20240612-08:52:21.636|56=TEST|45=1|58=Invalid message|371=35|372=D|373=1|10=000|");
        
        let expected = Reject {
            ref_seq_num: Some(1),
            ref_tag_id: Some(35),
            ref_msg_type: Some("D".to_string()),
            session_reject_reason: Some(SessionRejectReason::RequiredTagMissing),
            error_code: None,
            text: Some("Invalid message".to_string()),
        };
        
        let message = parse_message(&msg);
        match message.body {
            MessageContent::Reject(reject) => assert_eq!(reject, expected),
            _ => panic!("Expected Reject message"),
        }
    }

    #[test]
    fn test_news_parsing() {
        // Sample News message from fix-api.md
        let msg = pipe_to_soh("8=FIX.4.4|9=0000113|35=B|49=SPOT|56=OE|34=4|52=20240924-21:07:35.773537|148=Your connection is about to be closed. Please reconnect.|10=165|");
        
        let expected = News {
            headline: "Your connection is about to be closed. Please reconnect.".to_string(),
        };
        
        let message = parse_message(&msg);
        match message.body {
            MessageContent::News(news) => assert_eq!(news, expected),
            _ => panic!("Expected News message"),
        }
    }

    #[test]
    fn test_limit_query_parsing() {
        // Sample LimitQuery from fix-api.md
        let msg = pipe_to_soh("8=FIX.4.4|9=82|35=XLQ|34=2|49=7buKHZxZ|52=20240614-05:35:35.357|56=SPOT|6136=1718343335357229749|10=170|");
        
        let expected = LimitQuery {
            req_id: "1718343335357229749".to_string(),
        };
        
        let message = parse_message(&msg);
        match message.body {
            MessageContent::LimitQuery(query) => assert_eq!(query, expected),
            _ => panic!("Expected LimitQuery message"),
        }
    }


    #[test]
    fn test_instrument_list_request_parsing() {
        // Sample InstrumentListRequest from fix-api.md
        let msg = pipe_to_soh("8=FIX.4.4|9=92|35=x|49=BMDWATCH|56=SPOT|34=2|52=20250114-08:46:56.096691|320=BTCUSDT_INFO|559=0|55=BTCUSDT|10=164|");
        
        let expected = InstrumentListRequest {
            instrument_req_id: "BTCUSDT_INFO".to_string(),
            instrument_list_request_type: InstrumentListRequestType::SingleInstrument,
            symbol: Some("BTCUSDT".to_string()),
        };
        
        let message = parse_message(&msg);
        match message.body {
            MessageContent::InstrumentListRequest(request) => assert_eq!(request, expected),
            _ => panic!("Expected InstrumentListRequest message"),
        }
    }

    #[test]
    fn test_instrument_list_parsing() {
        // Sample InstrumentList from fix-api.md
        let msg = pipe_to_soh("8=FIX.4.4|9=218|35=y|49=SPOT|56=BMDWATCH|34=2|52=20250114-08:46:56.100147|320=BTCUSDT_INFO|146=1|55=BTCUSDT|15=USDT|562=0.00001000|1140=9000.00000000|25039=0.00001000|25040=0.00000001|25041=76.79001236|25042=0.00000001|969=0.01000000|10=093|");
        
        use crate::groups::InstrumentListRelatedSym;
        
        let expected = InstrumentList {
            instrument_req_id: "BTCUSDT_INFO".to_string(),
            related_sym: vec![InstrumentListRelatedSym {
                symbol: "BTCUSDT".to_string(),
                currency: "USDT".to_string(),
                min_trade_vol: 0.00001000,
                max_trade_vol: 9000.00000000,
                min_qty_increment: 0.00001000,
                market_min_trade_vol: 0.00000001,
                market_max_trade_vol: 76.79001236,
                market_min_qty_increment: 0.00000001,
                min_price_increment: 0.01000000,
            }],
        };
        
        let message = parse_message(&msg);
        match message.body {
            MessageContent::InstrumentList(list) => assert_eq!(list, expected),
            _ => panic!("Expected InstrumentList message"),
        }
    }

    #[test]
    fn test_market_data_request_parsing() {
        // Sample MarketDataRequest from fix-api.md (BOOK TICKER Stream)
        let msg = pipe_to_soh("8=FIX.4.4|9=132|35=V|49=TRADER1|56=SPOT|34=4|52=20241122-06:17:14.183428|262=BOOK_TICKER_STREAM|263=1|264=1|266=Y|146=1|55=BTCUSDT|267=2|269=0|269=1|10=010|");
        
        use crate::groups::{MarketDataRequestRelatedSym, MarketDataRequestMDEntryTypes};
        
        let expected = MarketDataRequest {
            md_req_id: "BOOK_TICKER_STREAM".to_string(),
            subscription_request_type: SubscriptionRequestType::Subscribe,
            market_depth: Some(1),
            aggregated_book: Some(AggregatedBook::BookEntriesToBeAggregated),
            related_sym: vec![MarketDataRequestRelatedSym {
                symbol: "BTCUSDT".to_string(),
            }],
            md_entry_types: vec![
                MarketDataRequestMDEntryTypes {
                    md_entry_type: MDEntryType::Bid,
                },
                MarketDataRequestMDEntryTypes {
                    md_entry_type: MDEntryType::Offer,
                },
            ],
        };
        
        let message = parse_message(&msg);
        match message.body {
            MessageContent::MarketDataRequest(request) => assert_eq!(request, expected),
            _ => panic!("Expected MarketDataRequest message"),
        }
    }

    #[test]
    fn test_market_data_request_reject_parsing() {
        // Sample MarketDataRequestReject from fix-api.md
        let msg = pipe_to_soh("8=FIX.4.4|9=0000218|35=Y|49=SPOT|56=EXAMPLE|34=5|52=20241019-05:39:36.688964|262=BOOK_TICKER_2|281=2|25016=-1191|58=Similar subscription is already active on this connection. Symbol='BNBBUSD', active subscription id: 'BOOK_TICKER_1'.|10=137|");
        
        let expected = MarketDataRequestReject {
            md_req_id: "BOOK_TICKER_2".to_string(),
            md_req_rej_reason: Some(MDReqRejReason::TooManySubscriptions),
            error_code: Some(-1191),
            text: Some("Similar subscription is already active on this connection. Symbol='BNBBUSD', active subscription id: 'BOOK_TICKER_1'.".to_string()),
        };
        
        let message = parse_message(&msg);
        match message.body {
            MessageContent::MarketDataRequestReject(reject) => assert_eq!(reject, expected),
            _ => panic!("Expected MarketDataRequestReject message"),
        }
    }

    #[test]
    fn test_market_data_snapshot_parsing() {
        // Sample MarketDataSnapshot from fix-api.md
        let msg = pipe_to_soh("8=FIX.4.4|9=0000107|35=W|49=SPOT|56=EXAMPLE|34=34|52=20241019-05:41:52.867164|262=BOOK_TICKER_1_2|55=BNBBUSD|25044=0|268=0|10=151|");
        
        let expected = MarketDataSnapshot {
            md_req_id: "BOOK_TICKER_1_2".to_string(),
            symbol: "BNBBUSD".to_string(),
            last_book_update_id: Some(0),
            md_entries: vec![],
        };
        
        let message = parse_message(&msg);
        match message.body {
            MessageContent::MarketDataSnapshot(snapshot) => assert_eq!(snapshot, expected),
            _ => panic!("Expected MarketDataSnapshot message"),
        }
    }

    #[test]
    fn test_market_data_incremental_refresh_parsing() {
        // Sample MarketDataIncrementalRefresh from fix-api.md
        let msg = pipe_to_soh("8=FIX.4.4|9=0000313|35=X|49=SPOT|56=EXAMPLE|34=16|52=20241019-05:40:11.466313|262=TRADE_3|893=N|268=3|279=0|269=2|270=10.00000|271=0.01000|55=BNBBUSD|1003=0|60=20241019-05:40:11.464000|279=0|269=2|270=10.00000|271=0.01000|1003=1|60=20241019-05:40:11.464000|279=0|269=2|270=10.00000|271=0.01000|1003=2|60=20241019-05:40:11.464000|10=125|");
        
        use crate::groups::MarketDataIncrementalRefreshMDEntries;
        use crate::utils::parse_timestamp;
        
        let ts = parse_timestamp("20241019-05:40:11.464000").unwrap();
        
        let expected = MarketDataIncrementalRefresh {
            md_req_id: "TRADE_3".to_string(),
            last_fragment: Some(LastFragment::NotLastMessage),
            md_entries: vec![
                MarketDataIncrementalRefreshMDEntries {
                    md_update_action: MDUpdateAction::New,
                    md_entry_px: 10.0,
                    md_entry_size: Some(0.01),
                    md_entry_type: MDEntryType::Trade,
                    symbol: Some("BNBBUSD".to_string()),
                    transact_time: Some(ts.clone()),
                    trade_id: Some(0),
                    aggressor_side: None,
                    first_book_update_id: None,
                    last_book_update_id: None,
                },
                MarketDataIncrementalRefreshMDEntries {
                    md_update_action: MDUpdateAction::New,
                    md_entry_px: 10.0,
                    md_entry_size: Some(0.01),
                    md_entry_type: MDEntryType::Trade,
                    symbol: None,
                    transact_time: Some(ts.clone()),
                    trade_id: Some(1),
                    aggressor_side: None,
                    first_book_update_id: None,
                    last_book_update_id: None,
                },
                MarketDataIncrementalRefreshMDEntries {
                    md_update_action: MDUpdateAction::New,
                    md_entry_px: 10.0,
                    md_entry_size: Some(0.01),
                    md_entry_type: MDEntryType::Trade,
                    symbol: None,
                    transact_time: Some(ts),
                    trade_id: Some(2),
                    aggressor_side: None,
                    first_book_update_id: None,
                    last_book_update_id: None,
                },
            ],
        };
        
        let message = parse_message(&msg);
        match message.body {
            MessageContent::MarketDataIncrementalRefresh(refresh) => assert_eq!(refresh, expected),
            _ => panic!("Expected MarketDataIncrementalRefresh message"),
        }
    }

    #[test]
    fn test_market_data_incremental_refresh_fragmented() {
        // Sample fragmented MarketDataIncrementalRefresh from fix-api.md
        let msg1 = pipe_to_soh("8=FIX.4.4|9=237|35=X|34=114|49=SPOT|52=20250116-19:36:44.544549|56=EXAMPLE|262=id|268=2|279=0|270=240.00|271=3.00000000|269=2|55=BNBBUSD|60=20250116-19:36:44.196569|1003=67|279=0|270=238.00|271=2.00000000|269=2|60=20250116-19:36:44.196569|1003=68|893=N|10=180|");
        
        use crate::groups::MarketDataIncrementalRefreshMDEntries;
        use crate::utils::parse_timestamp;
        
        let ts = parse_timestamp("20250116-19:36:44.196569").unwrap();
        
        let expected1 = MarketDataIncrementalRefresh {
            md_req_id: "id".to_string(),
            last_fragment: Some(LastFragment::NotLastMessage),
            md_entries: vec![
                MarketDataIncrementalRefreshMDEntries {
                    md_update_action: MDUpdateAction::New,
                    md_entry_px: 240.0,
                    md_entry_size: Some(3.0),
                    md_entry_type: MDEntryType::Trade,
                    symbol: Some("BNBBUSD".to_string()),
                    transact_time: Some(ts.clone()),
                    trade_id: Some(67),
                    aggressor_side: None,
                    first_book_update_id: None,
                    last_book_update_id: None,
                },
                MarketDataIncrementalRefreshMDEntries {
                    md_update_action: MDUpdateAction::New,
                    md_entry_px: 238.0,
                    md_entry_size: Some(2.0),
                    md_entry_type: MDEntryType::Trade,
                    symbol: None,
                    transact_time: Some(ts.clone()),
                    trade_id: Some(68),
                    aggressor_side: None,
                    first_book_update_id: None,
                    last_book_update_id: None,
                },
            ],
        };
        
        let message1 = parse_message(&msg1);
        match message1.body {
            MessageContent::MarketDataIncrementalRefresh(refresh1) => assert_eq!(refresh1, expected1),
            _ => panic!("Expected MarketDataIncrementalRefresh message"),
        }
        
        let msg2 = pipe_to_soh("8=FIX.4.4|9=163|35=X|34=115|49=SPOT|52=20250116-19:36:44.544659|56=EXAMPLE|262=id|268=1|279=0|270=233.00|271=1.00000000|269=2|55=BNBBUSD|60=20250116-19:36:44.196569|1003=69|893=Y|10=243|");
        
        let expected2 = MarketDataIncrementalRefresh {
            md_req_id: "id".to_string(),
            last_fragment: Some(LastFragment::LastMessage),
            md_entries: vec![
                MarketDataIncrementalRefreshMDEntries {
                    md_update_action: MDUpdateAction::New,
                    md_entry_px: 233.0,
                    md_entry_size: Some(1.0),
                    md_entry_type: MDEntryType::Trade,
                    symbol: Some("BNBBUSD".to_string()),
                    transact_time: Some(ts),
                    trade_id: Some(69),
                    aggressor_side: None,
                    first_book_update_id: None,
                    last_book_update_id: None,
                },
            ],
        };
        
        let message2 = parse_message(&msg2);
        match message2.body {
            MessageContent::MarketDataIncrementalRefresh(refresh2) => assert_eq!(refresh2, expected2),
            _ => panic!("Expected MarketDataIncrementalRefresh message"),
        }
    }

    #[test]
    fn test_parser_iterator() {
        // Test the parser iterator directly
        let data = "35=A\x01108=30\x01141=Y\x01";
        let parser = Parser::new(data);
        
        let fields: Vec<_> = parser.collect::<Result<Vec<_>, _>>().unwrap();
        assert_eq!(fields.len(), 3);
        
        match &fields[0] {
            Field::MsgType(msg_type) => assert_eq!(*msg_type, MsgType::Logon),
            _ => panic!("Expected MsgType field"),
        }
        
        match &fields[1] {
            Field::HeartBtInt(interval) => assert_eq!(*interval, 30),
            _ => panic!("Expected HeartBtInt field"),
        }
        
        match &fields[2] {
            Field::ResetSeqNumFlag(flag) => assert_eq!(*flag, ResetSeqNumFlag::Yes),
            _ => panic!("Expected ResetSeqNumFlag field"),
        }
    }

    #[test]
    fn test_enum_conversions() {
        // Test MsgType conversions
        assert_eq!(MsgType::try_from("A").unwrap(), MsgType::Logon);
        assert_eq!(MsgType::try_from("0").unwrap(), MsgType::Heartbeat);
        assert_eq!(MsgType::try_from("V").unwrap(), MsgType::MarketDataRequest);
        
        let msg_type: &'static str = MsgType::Logon.into();
        assert_eq!(msg_type, "A");
        
        // Test MDEntryType conversions
        assert_eq!(MDEntryType::try_from("0").unwrap(), MDEntryType::Bid);
        assert_eq!(MDEntryType::try_from("1").unwrap(), MDEntryType::Offer);
        assert_eq!(MDEntryType::try_from("2").unwrap(), MDEntryType::Trade);
        
        // Test MDUpdateAction conversions
        assert_eq!(MDUpdateAction::try_from("0").unwrap(), MDUpdateAction::New);
        assert_eq!(MDUpdateAction::try_from("1").unwrap(), MDUpdateAction::Change);
        assert_eq!(MDUpdateAction::try_from("2").unwrap(), MDUpdateAction::Delete);
    }

    #[test]
    fn test_invalid_message_parsing() {
        // Test parsing with missing required fields
        let msg = pipe_to_soh("8=FIX.4.4|9=50|35=A|34=1|49=TEST|52=20240612-08:52:21.636|56=SPOT|10=000|");
        
        let result = Message::parse_from_buffer(msg.as_bytes());
        assert!(result.is_err()); // Should fail because HeartBtInt is required
    }

    #[test]
    fn test_message_parsing_with_header() {
        // Test the full Message parsing with header fields using a sample from fix-api.md
        let msg = pipe_to_soh("8=FIX.4.4|9=248|35=A|34=1|49=5JQmUOsm|52=20240612-08:52:21.613|56=SPOT|95=88|96=KhJLbZqADWknfTAcp0ZjyNz36Kxa4ffvpNf9nTIc+K5l35h+vA1vzDRvLAEQckyl6VDOwJ53NOBnmmRYxQvQBQ==|98=0|108=30|141=Y|553=W5rcOD30c0gT4jHK8oX5d5NbzWoa0k4SFVoTHIFNJVZ3NuRpYb6ZyJznj8THyx5d|25035=1|10=000|");
        
        let message = parse_message(&msg);
        
        // Check header fields
        assert_eq!(message.sender_comp_id, "5JQmUOsm");
        assert_eq!(message.target_comp_id, "SPOT");
        assert_eq!(message.msg_seq_num, 1);
        assert_eq!(message.sending_time.year(), 2024);
        assert_eq!(message.sending_time.month(), 6);
        assert_eq!(message.sending_time.day(), 12);
        
        // Check body
        match message.body {
            MessageContent::Logon(logon) => {
                assert_eq!(logon.heart_bt_int, 30);
                assert_eq!(logon.encrypt_method, Some(EncryptMethod::None));
                assert_eq!(logon.reset_seq_num_flag, Some(ResetSeqNumFlag::Yes));
                assert_eq!(logon.message_handling, Some(MessageHandling::Unordered));
            }
            _ => panic!("Expected Logon message"),
        }
    }

    #[test]
    fn test_buffer_parsing() {
        // Test parsing from a buffer with partial messages
        let msg = pipe_to_soh("8=FIX.4.4|9=248|35=A|34=1|49=5JQmUOsm|52=20240612-08:52:21.613|56=SPOT|95=88|96=KhJLbZqADWknfTAcp0ZjyNz36Kxa4ffvpNf9nTIc+K5l35h+vA1vzDRvLAEQckyl6VDOwJ53NOBnmmRYxQvQBQ==|98=0|108=30|141=Y|553=W5rcOD30c0gT4jHK8oX5d5NbzWoa0k4SFVoTHIFNJVZ3NuRpYb6ZyJznj8THyx5d|25035=1|10=000|");
        
        // Test complete message
        let result = Message::parse_from_buffer(msg.as_bytes());
        assert!(result.is_ok());
        let opt = result.unwrap();
        assert!(opt.is_some());
        let (message, consumed) = opt.unwrap();
        assert_eq!(consumed, msg.len());
        assert_eq!(message.sender_comp_id, "5JQmUOsm");
        
        // Test partial message (missing checksum)
        let partial = &msg[..msg.len() - 7];
        let result = Message::parse_from_buffer(partial.as_bytes());
        assert!(result.is_ok());
        assert!(result.unwrap().is_none()); // Should return Ok(None) for incomplete message
        
        // Test buffer with extra data after message
        let with_extra = format!("{}EXTRA", msg);
        let result = Message::parse_from_buffer(with_extra.as_bytes());
        assert!(result.is_ok());
        let opt = result.unwrap();
        assert!(opt.is_some());
        let (message, consumed) = opt.unwrap();
        assert_eq!(consumed, msg.len()); // Should only consume the complete message
        assert_eq!(message.sender_comp_id, "5JQmUOsm");
    }

    #[test]
    fn test_timestamp_parsing() {
        use crate::utils::parse_timestamp;
        
        // Test timestamp with milliseconds
        let ts1 = parse_timestamp("20240612-08:52:21.613");
        assert!(ts1.is_ok());
        let ts1 = ts1.unwrap();
        assert_eq!(ts1.year(), 2024);
        assert_eq!(ts1.month(), 6);
        assert_eq!(ts1.day(), 12);
        assert_eq!(ts1.hour(), 8);
        assert_eq!(ts1.minute(), 52);
        assert_eq!(ts1.second(), 21);
        
        // Test timestamp with microseconds
        let ts2 = parse_timestamp("20240612-08:52:21.613000");
        assert!(ts2.is_ok());
        let ts2 = ts2.unwrap();
        assert_eq!(ts2.year(), 2024);
        assert_eq!(ts2.month(), 6);
        assert_eq!(ts2.day(), 12);
        assert_eq!(ts2.hour(), 8);
        assert_eq!(ts2.minute(), 52);
        assert_eq!(ts2.second(), 21);
        
        // Test that it's in UTC
        assert_eq!(ts2.time_zone().iana_name(), Some("UTC"));
    }
}