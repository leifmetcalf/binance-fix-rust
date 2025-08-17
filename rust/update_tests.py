import re

with open('src/tests.rs', 'r') as f:
    content = f.read()

# Map of message types to their expected MessageBody variant
replacements = [
    ('Logon::parse(msg)', 'parse_message(msg).body', 'MessageBody::Logon(logon)'),
    ('Logout::parse(msg)', 'parse_message(msg).body', 'MessageBody::Logout(logout)'),
    ('Heartbeat::parse(msg)', 'parse_message(msg).body', 'MessageBody::Heartbeat(heartbeat)'),
    ('TestRequest::parse(msg)', 'parse_message(msg).body', 'MessageBody::TestRequest(test_request)'),
    ('Reject::parse(msg)', 'parse_message(msg).body', 'MessageBody::Reject(reject)'),
    ('News::parse(msg)', 'parse_message(msg).body', 'MessageBody::News(news)'),
    ('LimitQuery::parse(msg)', 'parse_message(msg).body', 'MessageBody::LimitQuery(query)'),
    ('InstrumentListRequest::parse(msg)', 'parse_message(msg).body', 'MessageBody::InstrumentListRequest(request)'),
    ('InstrumentList::parse(msg)', 'parse_message(msg).body', 'MessageBody::InstrumentList(list)'),
    ('MarketDataRequest::parse(msg)', 'parse_message(msg).body', 'MessageBody::MarketDataRequest(request)'),
    ('MarketDataRequestReject::parse(msg)', 'parse_message(msg).body', 'MessageBody::MarketDataRequestReject(reject)'),
    ('MarketDataSnapshot::parse(msg)', 'parse_message(msg).body', 'MessageBody::MarketDataSnapshot(snapshot)'),
    ('MarketDataIncrementalRefresh::parse(msg1)', 'parse_message(msg1).body', 'MessageBody::MarketDataIncrementalRefresh(refresh1)'),
    ('MarketDataIncrementalRefresh::parse(msg2)', 'parse_message(msg2).body', 'MessageBody::MarketDataIncrementalRefresh(refresh2)'),
]

for old_parse, new_parse, match_arm in replacements:
    # Find let statements with the old parse pattern
    pattern = rf'let (\w+) = {re.escape(old_parse)}\.unwrap\(\);'
    
    def replace_func(match):
        var_name = match.group(1)
        return f'let {var_name} = match {new_parse} {{\n            {match_arm} => {var_name.split("1")[0].split("2")[0]},\n            _ => panic!("Wrong message type"),\n        }};'
    
    content = re.sub(pattern, replace_func, content)

# Handle the error case specially
content = content.replace(
    'let logon = Logon::parse(msg);',
    'let result = Message::parse_from_buffer(msg.as_bytes());'
)
content = content.replace(
    'assert!(logon.is_err()); // Should fail because HeartBtInt is required',
    'assert!(result.is_err()); // Should fail because HeartBtInt is required'
)

with open('src/tests.rs', 'w') as f:
    f.write(content)

print("Updated tests")
