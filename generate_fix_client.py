#!/usr/bin/env python3
"""
Generate Rust FIX client code from Binance spot-fix-md.xml specification.
"""

import xml.etree.ElementTree as ET
from pathlib import Path
from typing import Dict, List, Optional, Tuple, Set
import re
from collections import defaultdict


class FixSpec:
    """Parse and hold the FIX specification from XML."""
    
    def __init__(self):
        self.fields: Dict[str, dict] = {}
        self.messages: List[dict] = []
        self.groups: Dict[str, List[dict]] = {}  # group_name -> list of variants
        self.header_fields: List[dict] = []
        self.trailer_fields: List[dict] = []
        
    def parse(self, xml_path: str):
        """Parse the FIX XML specification."""
        tree = ET.parse(xml_path)
        root = tree.getroot()
        
        # Parse fields section
        fields_elem = root.find('fields')
        if fields_elem is not None:
            for field in fields_elem.findall('field'):
                field_data = {
                    'number': field.get('number'),
                    'name': field.get('name'),
                    'type': field.get('type').upper(),  # Normalize to uppercase
                    'values': []
                }
                
                # Parse enum values if present
                for value in field.findall('value'):
                    field_data['values'].append({
                        'enum': value.get('enum'),
                        'description': value.get('description')
                    })
                
                self.fields[field_data['name']] = field_data
        
        # Parse header
        header_elem = root.find('header')
        if header_elem is not None:
            self.header_fields = self._parse_fields_list(header_elem)
        
        # Parse trailer
        trailer_elem = root.find('trailer')
        if trailer_elem is not None:
            self.trailer_fields = self._parse_fields_list(trailer_elem)
        
        # Parse messages
        messages_elem = root.find('messages')
        if messages_elem is not None:
            for msg in messages_elem.findall('message'):
                message_data = {
                    'name': msg.get('name'),
                    'msgtype': msg.get('msgtype'),
                    'msgcat': msg.get('msgcat'),
                    'fields': self._parse_message_fields(msg)
                }
                self.messages.append(message_data)
    
    def _parse_fields_list(self, elem) -> List[dict]:
        """Parse a list of fields from an element."""
        fields = []
        for field in elem.findall('field'):
            fields.append({
                'name': field.get('name'),
                'required': field.get('required') == 'Y'
            })
        return fields
    
    def _parse_message_fields(self, msg_elem) -> List[dict]:
        """Parse fields and groups from a message element."""
        fields = []
        
        for field in msg_elem.findall('field'):
            fields.append({
                'name': field.get('name'),
                'required': field.get('required') == 'Y',
                'is_field': True
            })
        
        for group in msg_elem.findall('group'):
            group_name = group.get('name')
            group_fields = self._parse_group_fields(group)
            
            # Store this group variant
            group_key = f"{msg_elem.get('name')}_{group_name}"
            if group_key not in self.groups:
                self.groups[group_key] = []
            self.groups[group_key].append({
                'message': msg_elem.get('name'),
                'name': group_name,
                'fields': group_fields
            })
            
            fields.append({
                'name': group_name,
                'required': group.get('required') == 'Y',
                'is_group': True,
                'group_key': group_key
            })
        
        return fields
    
    def _parse_group_fields(self, group_elem) -> List[dict]:
        """Parse fields within a group."""
        fields = []
        for field in group_elem.findall('field'):
            fields.append({
                'name': field.get('name'),
                'required': field.get('required') == 'Y'
            })
        return fields


class RustGenerator:
    """Generate Rust code from FIX specification."""
    
    def __init__(self, spec: FixSpec):
        self.spec = spec
        
    def to_rust_type(self, fix_type: str) -> str:
        """Map FIX types to Rust types - only types that appear in the XML."""
        # These are the only types that actually appear in the XML:
        # BOOLEAN, CHAR, char, DATA, INT, LENGTH, NUMINGROUP, PRICE, QTY, SEQNUM, STRING, UTCTIMESTAMP
        type_map = {
            'STRING': 'String',
            'DATA': 'String',
            'CHAR': 'char',
            'char': 'char',  # Both CHAR and char appear in XML
            'INT': 'i64',
            'LENGTH': 'u64',
            'NUMINGROUP': 'u64',
            'SEQNUM': 'u32',
            'BOOLEAN': 'bool',
            'PRICE': 'f64',
            'QTY': 'f64',
            'UTCTIMESTAMP': 'jiff::Zoned',
        }
        if fix_type not in type_map:
            raise ValueError(f"Unknown FIX type in XML: {fix_type}")
        return type_map[fix_type]
    
    def to_snake_case(self, name: str) -> str:
        """Convert PascalCase to snake_case."""
        s1 = re.sub('(.)([A-Z][a-z]+)', r'\1_\2', name)
        s2 = re.sub('([a-z0-9])([A-Z])', r'\1_\2', s1)
        return s2.lower()
    
    def strip_no_prefix(self, name: str) -> str:
        """Strip 'No' prefix from group names."""
        if name.startswith('No') and len(name) > 2 and name[2].isupper():
            return name[2:]
        return name
    
    def to_pascal_case(self, name: str) -> str:
        """Convert to PascalCase."""
        return ''.join(word.capitalize() for word in re.split('[_\\s]+', name))
    
    def sanitize_enum_variant(self, name: str) -> str:
        """Sanitize enum variant names to PascalCase."""
        # Remove special characters but keep underscores
        name = re.sub(r'[^\w\s_]', '', name)
        # Split by spaces or underscores
        words = re.split(r'[\s_]+', name)
        # Convert each word to have first letter capitalized
        name = ''.join(word[0].upper() + word[1:].lower() if word else '' for word in words)
        # Ensure it starts with a letter
        if name and name[0].isdigit():
            name = 'V' + name
        return name or 'Unknown'
    
    def generate_tags(self) -> str:
        """Generate tags.rs file."""
        lines = [
            "// Generated from FIX XML specification",
            "use crate::errors::ParseError;",
            "",
            "#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]",
            "#[repr(u32)]",
            "pub enum Tag {"
        ]
        
        # Collect all unique tags from fields
        tag_map = {}
        for field_name, field_data in self.spec.fields.items():
            tag_map[int(field_data['number'])] = field_name
        
        # Sort by tag number
        for tag_num in sorted(tag_map.keys()):
            field_name = tag_map[tag_num]
            lines.append(f"    {field_name} = {tag_num},")
        
        lines.extend([
            "}",
            "",
            "impl TryFrom<u32> for Tag {",
            "    type Error = ParseError;",
            "",
            "    fn try_from(value: u32) -> Result<Self, Self::Error> {",
            "        match value {"
        ])
        
        for tag_num in sorted(tag_map.keys()):
            field_name = tag_map[tag_num]
            lines.append(f"            {tag_num} => Ok(Tag::{field_name}),")
        
        lines.extend([
            "            _ => Err(ParseError::UnknownTag(value)),",
            "        }",
            "    }",
            "}",
            ""
        ])
        
        return '\n'.join(lines)
    
    def generate_enums(self) -> str:
        """Generate enums.rs file."""
        lines = [
            "// Generated from FIX XML specification",
            "use crate::errors::ParseError;",
            ""
        ]
        
        # Generate enums for fields with values
        for field_name, field_data in self.spec.fields.items():
            if not field_data['values']:
                continue
            
            # Generate enum
            lines.extend([
                f"#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]",
                f"pub enum {field_name} {{"
            ])
            
            for idx, value_data in enumerate(field_data['values']):
                variant = self.sanitize_enum_variant(value_data['description'])
                if idx == 0:
                    lines.append(f"    #[default]")
                lines.append(f"    {variant},")
            
            lines.extend([
                "}",
                "",
                f"impl TryFrom<&str> for {field_name} {{",
                "    type Error = ParseError;",
                "",
                "    fn try_from(value: &str) -> Result<Self, Self::Error> {",
                "        match value {"
            ])
            
            for value_data in field_data['values']:
                variant = self.sanitize_enum_variant(value_data['description'])
                enum_val = value_data['enum']
                lines.append(f'            "{enum_val}" => Ok({field_name}::{variant}),')
            
            lines.extend([
                f'            _ => Err(ParseError::Invalid{field_name}(value.to_string())),',
                "        }",
                "    }",
                "}",
                "",
                f"impl From<{field_name}> for &'static str {{",
                f"    fn from(val: {field_name}) -> Self {{",
                "        match val {"
            ])
            
            for value_data in field_data['values']:
                variant = self.sanitize_enum_variant(value_data['description'])
                enum_val = value_data['enum']
                lines.append(f'            {field_name}::{variant} => "{enum_val}",')
            
            lines.extend([
                "        }",
                "    }",
                "}",
                ""
            ])
        
        return '\n'.join(lines)
    
    def generate_fields(self) -> str:
        """Generate fields.rs file."""
        lines = [
            "// Generated from FIX XML specification",
            "use crate::errors::ParseError;",
            "use crate::enums::*;",
            "use crate::tags::Tag;",
            "",
            "#[derive(Debug, Clone)]",
            "pub enum Field {"
        ]
        
        # Generate Field enum variants
        for field_name, field_data in self.spec.fields.items():
            rust_type = self.to_rust_type(field_data['type'])
            
            # Check if this field has an enum
            if field_data['values']:
                lines.append(f"    {field_name}({field_name}),")
            else:
                lines.append(f"    {field_name}({rust_type}),")
        
        lines.extend([
            "}",
            "",
            "impl<'a> TryFrom<(&'a str, &'a str)> for Field {",
            "    type Error = ParseError;",
            "",
            "    fn try_from((tag_str, value_str): (&'a str, &'a str)) -> Result<Self, Self::Error> {",
            "        let tag_num: u32 = tag_str.parse()",
            "            .map_err(|_| ParseError::InvalidTagFormat)?;",
            "        let tag = Tag::try_from(tag_num)?;",
            "",
            "        match tag {"
        ])
        
        # Generate parsing for each field
        for field_name, field_data in self.spec.fields.items():
            fix_type = field_data['type']
            
            if field_data['values']:
                # Field has enum
                lines.append(f"            Tag::{field_name} => Ok(Field::{field_name}({field_name}::try_from(value_str)?)),")
            elif fix_type == 'STRING' or fix_type == 'DATA':
                lines.append(f"            Tag::{field_name} => Ok(Field::{field_name}(value_str.to_string())),")
            elif fix_type == 'CHAR':
                lines.append(f"            Tag::{field_name} => Ok(Field::{field_name}(")
                lines.append(f"                value_str.chars().next()")
                lines.append(f'                    .ok_or_else(|| ParseError::InvalidFieldValue("{field_name}"))?')
                lines.append(f"            )),")
            elif fix_type in ['INT', 'LENGTH', 'NUMINGROUP', 'SEQNUM']:
                rust_type = self.to_rust_type(fix_type)
                lines.append(f"            Tag::{field_name} => Ok(Field::{field_name}(")
                lines.append(f"                value_str.parse()")
                lines.append(f'                    .map_err(|_| ParseError::InvalidFieldValue("{field_name}"))?')
                lines.append(f"            )),")
            elif fix_type == 'BOOLEAN':
                lines.append(f'            Tag::{field_name} => Ok(Field::{field_name}(value_str == "Y")),')
            elif fix_type in ['QTY', 'PRICE']:
                lines.append(f"            Tag::{field_name} => Ok(Field::{field_name}(")
                lines.append(f"                value_str.parse()")
                lines.append(f'                    .map_err(|_| ParseError::InvalidFieldValue("{field_name}"))?')
                lines.append(f"            )),")
            elif fix_type == 'UTCTIMESTAMP':
                lines.append(f"            Tag::{field_name} => Ok(Field::{field_name}(")
                lines.append(f"                crate::utils::parse_timestamp(value_str)?")
                lines.append(f"            )),")
        
        lines.extend([
            "        }",
            "    }",
            "}",
            ""
        ])
        
        return '\n'.join(lines)
    
    def generate_groups(self) -> str:
        """Generate groups.rs file."""
        lines = [
            "// Generated from FIX XML specification",
            "use crate::errors::ParseError;",
            "use crate::parser::Parser;",
            "use crate::fields::Field;",
            "use crate::tags::Tag;",
            "use crate::enums::*;",
            ""
        ]
        
        # Track generated group names to avoid duplicates
        generated_groups = set()
        
        for group_key, variants in self.spec.groups.items():
            for variant in variants:
                group_name = variant['name']
                message_name = variant['message']
                
                # Create unique struct name with stripped prefix
                stripped_name = self.strip_no_prefix(group_name)
                struct_name = f"{message_name}{stripped_name}"
                if struct_name in generated_groups:
                    continue
                generated_groups.add(struct_name)
                
                # Generate struct
                lines.extend([
                    f"#[derive(Debug, Clone, Default, PartialEq)]",
                    f"pub struct {struct_name} {{"
                ])
                
                for field in variant['fields']:
                    field_name = field['name']
                    if field_name not in self.spec.fields:
                        continue
                    
                    field_data = self.spec.fields[field_name]
                    rust_type = self.to_rust_type(field_data['type'])
                    
                    # Check if field has enum
                    if field_data['values']:
                        rust_type = field_name
                    
                    snake_name = self.to_snake_case(field_name)
                    if field['required']:
                        lines.append(f"    pub {snake_name}: {rust_type},")
                    else:
                        lines.append(f"    pub {snake_name}: Option<{rust_type}>,")
                
                lines.extend([
                    "}",
                    ""
                ])
                
                # Generate parser function
                # Replace double underscores with single ones in function name
                fn_name = f"parse_group_{self.to_snake_case(group_key)}"
                fn_name = re.sub(r'__+', '_', fn_name)
                lines.extend([
                    f"pub fn {fn_name}(parser: &mut Parser, count: u64) -> Result<Vec<{struct_name}>, ParseError> {{",
                    "    if count == 0 {",
                    "        return Ok(Vec::new());",
                    "    }",
                    "",
                    f"    let mut entries = Vec::with_capacity(count as usize);",
                    f"    let mut current_entry = {struct_name}::default();",
                    "    let mut entries_parsed = 0;",
                    "",
                    "    // Parse first field to identify delimiter",
                    "    let first_field = parser.next_field()",
                    "        .ok_or(ParseError::UnexpectedEnd)??;",
                    "    let delimiter_tag = match &first_field {"
                ])
                
                # Add delimiter detection for each possible field
                for field in variant['fields']:
                    field_name = field['name']
                    lines.append(f"        Field::{field_name}(_) => Tag::{field_name},")
                
                lines.extend([
                    "        _ => return Err(ParseError::UnexpectedFieldInGroup),",
                    "    };",
                    "",
                    "    // Process first field",
                    "    match first_field {"
                ])
                
                # Add field processing
                for field in variant['fields']:
                    field_name = field['name']
                    snake_name = self.to_snake_case(field_name)
                    if field['required']:
                        lines.append(f"        Field::{field_name}(v) => current_entry.{snake_name} = v,")
                    else:
                        lines.append(f"        Field::{field_name}(v) => current_entry.{snake_name} = Some(v),")
                
                lines.extend([
                    "        _ => {}",
                    "    }",
                    "",
                    "    // Continue parsing",
                    "    loop {",
                    "        // First peek to see if the next field belongs to this group",
                    "        let belongs_to_group = if let Some(field_result) = parser.peek_field() {",
                    "            match field_result {",
                    "                Ok(field) => match &field {"
                ])
                
                # Check if field belongs to group
                for field in variant['fields']:
                    field_name = field['name']
                    lines.append(f"                    Field::{field_name}(_) => true,")
                
                lines.extend([
                    "                    _ => false,",
                    "                },",
                    "                Err(_) => false,",
                    "            }",
                    "        } else {",
                    "            false",
                    "        };",
                    "",
                    "        if !belongs_to_group {",
                    "            // Next field doesn't belong to this group, we're done",
                    "            break;",
                    "        }",
                    "",
                    "        // Now actually consume the field",
                    "        if let Some(field_result) = parser.next_field() {",
                    "            let field = field_result?;",
                    "            ",
                    "            // Check if this starts a new entry",
                    "            let is_delimiter = match &field {"
                ])
                
                for field in variant['fields']:
                    field_name = field['name']
                    lines.append(f"                Field::{field_name}(_) if Tag::{field_name} == delimiter_tag => true,")
                
                lines.extend([
                    "                _ => false,",
                    "            };",
                    "",
                    "            if is_delimiter && entries_parsed < count - 1 {",
                    "                // Save current entry and start new one",
                    "                entries.push(current_entry);",
                    f"                current_entry = {struct_name}::default();",
                    "                entries_parsed += 1;",
                    "            }",
                    "",
                    "            // Process field",
                    "            match field {"
                ])
                
                # Add field processing again
                for field in variant['fields']:
                    field_name = field['name']
                    snake_name = self.to_snake_case(field_name)
                    if field['required']:
                        lines.append(f"                Field::{field_name}(v) => current_entry.{snake_name} = v,")
                    else:
                        lines.append(f"                Field::{field_name}(v) => current_entry.{snake_name} = Some(v),")
                
                lines.extend([
                    "                _ => {} // Already checked with peek, shouldn't happen",
                    "            }",
                    "        } else {",
                    "            break;",
                    "        }",
                    "    }",
                    "",
                    "    // Add the last entry",
                    "    entries.push(current_entry);",
                    "",
                    "    Ok(entries)",
                    "}",
                    ""
                ])
        
        return '\n'.join(lines)
    
    def generate_messages(self) -> str:
        """Generate messages.rs file."""
        lines = [
            "// Generated from FIX XML specification",
            "use crate::errors::ParseError;",
            "use crate::parser::Parser;",
            "use crate::fields::Field;",
            "use crate::enums::*;",
            "use crate::groups::*;",
            "use jiff::Zoned;",
            "",
            "/// Trait for parsing message bodies",
            "pub trait ParseMessageBody: Sized {",
            "    fn parse_body(parser: &mut Parser) -> Result<Self, ParseError>;",
            "}",
            "",
            "/// Main message structure with header fields and body",
            "#[derive(Debug, Clone, PartialEq)]",
            "pub struct Message {",
            "    pub sender_comp_id: String,",
            "    pub target_comp_id: String,",
            "    pub msg_seq_num: u32,",
            "    pub sending_time: Zoned,",
            "    pub body: MessageContent,",
            "}",
            "",
            "/// Enum containing all possible message bodies",
            "#[derive(Debug, Clone, PartialEq)]",
            "pub enum MessageContent {"
        ]
        
        # Add enum variants for each message type
        for msg in self.spec.messages:
            lines.append(f"    {msg['name']}({msg['name']}),")
        
        lines.extend([
            "}",
            "",
            "impl Message {",
            "    /// Parse a message from a buffer, returning Ok(None) if incomplete",
            "    /// Returns Ok(Some((message, bytes_consumed))) if a complete message was parsed",
            "    pub fn parse_from_buffer(buffer: &[u8]) -> Result<Option<(Self, usize)>, ParseError> {",
            "        let buffer_str = std::str::from_utf8(buffer)",
            "            .map_err(|_| ParseError::InvalidFieldValue(\"UTF-8\"))?;",
            "        let mut parser = Parser::new(buffer_str);",
            "        ",
            "        // Parse BeginString (8)",
            "        let _begin_string = match parser.next_field() {",
            "            Some(Ok(Field::BeginString(v))) => v,",
            "            Some(Ok(_)) => return Err(ParseError::UnexpectedFieldInMessage),",
            "            Some(Err(e)) => return Err(e),",
            "            None => return Ok(None), // Incomplete message",
            "        };",
            "        ",
            "        // Parse BodyLength (9)",
            "        let body_length = match parser.next_field() {",
            "            Some(Ok(Field::BodyLength(v))) => v as usize,",
            "            Some(Ok(_)) => return Err(ParseError::UnexpectedFieldInMessage),",
            "            Some(Err(e)) => return Err(e),",
            "            None => return Ok(None), // Incomplete message",
            "        };",
            "        ",
            "        // Calculate how many bytes we've consumed so far",
            "        let header_consumed = buffer_str.len() - parser.remaining.len();",
            "        ",
            "        // Check if we have the complete message body + checksum",
            "        // Body length doesn't include BeginString, BodyLength, or CheckSum",
            "        // CheckSum is always \"10=NNN\\x01\" (7 bytes)",
            "        let total_msg_len = header_consumed + body_length + 7;",
            "        if buffer.len() < total_msg_len {",
            "            return Ok(None); // Incomplete message",
            "        }",
            "        ",
            "        // Create a new parser for just the body portion",
            "        let body_data = &buffer_str[header_consumed..header_consumed + body_length];",
            "        let mut parser = Parser::new(body_data);",
            "        ",
            "        // Parse header fields from the body",
            "        // MsgType (35) is guaranteed to be third",
            "        let msg_type = match parser.next_field() {",
            "            Some(Ok(Field::MsgType(v))) => v,",
            "            Some(Ok(_)) => return Err(ParseError::UnexpectedFieldInMessage),",
            "            Some(Err(e)) => return Err(e),",
            "            None => return Err(ParseError::UnexpectedEnd),",
            "        };",
            "        ",
            "        // Parse remaining header fields (34, 49, 52, 56) which can be in any order",
            "        let mut msg_seq_num = None;",
            "        let mut sender_comp_id = None;",
            "        let mut sending_time = None;",
            "        let mut target_comp_id = None;",
            "        ",
            "        // We need to parse exactly 4 more header fields",
            "        for _ in 0..4 {",
            "            match parser.next_field() {",
            "                Some(Ok(Field::MsgSeqNum(v))) => msg_seq_num = Some(v),",
            "                Some(Ok(Field::SenderCompID(v))) => sender_comp_id = Some(v),",
            "                Some(Ok(Field::SendingTime(v))) => sending_time = Some(v),",
            "                Some(Ok(Field::TargetCompID(v))) => target_comp_id = Some(v),",
            "                Some(Ok(_)) => return Err(ParseError::UnexpectedFieldInMessage),",
            "                Some(Err(e)) => return Err(e),",
            "                None => return Err(ParseError::UnexpectedEnd),",
            "            }",
            "        }",
            "        ",
            "        // Ensure all required header fields were present",
            "        let msg_seq_num = msg_seq_num.ok_or(ParseError::MissingRequired(\"MsgSeqNum\"))?;",
            "        let sender_comp_id = sender_comp_id.ok_or(ParseError::MissingRequired(\"SenderCompID\"))?;",
            "        let sending_time = sending_time.ok_or(ParseError::MissingRequired(\"SendingTime\"))?;",
            "        let target_comp_id = target_comp_id.ok_or(ParseError::MissingRequired(\"TargetCompID\"))?;",
            "        ",
            "        // Parse body based on message type",
            "        let body = match msg_type {"
        ])
        
        # Add match arms for each message type
        for msg in self.spec.messages:
            msg_name = msg['name']
            lines.append(f'            MsgType::{msg_name} => {{')
            lines.append(f'                match {msg_name}::parse_body(&mut parser) {{')
            lines.append(f'                    Ok(msg) => MessageContent::{msg_name}(msg),')
            lines.append(f'                    Err(e) => return Err(e),')
            lines.append(f'                }}')
            lines.append(f'            }}')
        
        # No need for catch-all since all MsgType variants are covered
        lines.extend([
            "        };",
            "        ",
            "        // Verify checksum is present (we don't validate the value, just that it's there)",
            "        let checksum_data = &buffer_str[header_consumed + body_length..total_msg_len];",
            "        if !checksum_data.starts_with(\"10=\") || !checksum_data.ends_with('\\x01') {",
            "            return Err(ParseError::UnexpectedFieldInMessage);",
            "        }",
            "        ",
            "        Ok(Some((Message {",
            "            sender_comp_id,",
            "            target_comp_id,",
            "            msg_seq_num,",
            "            sending_time,",
            "            body,",
            "        }, total_msg_len)))",
            "    }",
            "}",
            ""
        ])
        
        for msg in self.spec.messages:
            msg_name = msg['name']
            
            # Generate struct
            lines.extend([
                f"#[derive(Debug, Clone, PartialEq)]",
                f"pub struct {msg_name} {{"
            ])
            
            for field in msg['fields']:
                field_name = field['name']
                
                if field.get('is_group'):
                    # This is a group
                    group_key = field['group_key']
                    stripped_name = self.strip_no_prefix(field_name)
                    struct_name = f"{msg_name}{stripped_name}"
                    snake_name = self.to_snake_case(stripped_name)
                    lines.append(f"    pub {snake_name}: Vec<{struct_name}>,")
                elif field_name in self.spec.fields:
                    field_data = self.spec.fields[field_name]
                    rust_type = self.to_rust_type(field_data['type'])
                    
                    # Check if field has enum
                    if field_data['values']:
                        rust_type = field_name
                    
                    snake_name = self.to_snake_case(field_name)
                    if field['required']:
                        lines.append(f"    pub {snake_name}: {rust_type},")
                    else:
                        lines.append(f"    pub {snake_name}: Option<{rust_type}>,")
            
            lines.extend([
                "}",
                "",
                f"impl ParseMessageBody for {msg_name} {{",
                "    fn parse_body(parser: &mut Parser) -> Result<Self, ParseError> {"
            ])
            
            # Generate local variables
            for field in msg['fields']:
                field_name = field['name']
                snake_name = self.to_snake_case(field_name)
                
                if field.get('is_group'):
                    stripped_name = self.strip_no_prefix(field_name)
                    snake_name = self.to_snake_case(stripped_name)
                    lines.append(f"        let mut {snake_name} = Vec::new();")
                else:
                    lines.append(f"        let mut {snake_name} = None;")
            
            lines.extend([
                "",
                "        while let Some(field) = parser.next_field() {",
                "            match field? {"
            ])
            
            # Generate field matching
            for field in msg['fields']:
                field_name = field['name']
                snake_name = self.to_snake_case(field_name)
                
                if field.get('is_group'):
                    # Handle group parsing
                    group_key = field['group_key']
                    stripped_name = self.strip_no_prefix(field_name)
                    snake_name = self.to_snake_case(stripped_name)
                    fn_name = f"parse_group_{self.to_snake_case(group_key)}"
                    fn_name = re.sub(r'__+', '_', fn_name)  # Fix double underscores
                    lines.extend([
                        f"                Field::{field_name}(count) => {{",
                        f"                    {snake_name} = {fn_name}(parser, count)?;",
                        "                }"
                    ])
                else:
                    lines.append(f"                Field::{field_name}(v) => {snake_name} = Some(v),")
            
            lines.extend([
                "                // Allow standard FIX header/trailer fields",
                "                Field::BeginString(_) | Field::BodyLength(_) | Field::MsgType(_) |",
                "                Field::SenderCompID(_) | Field::TargetCompID(_) | Field::MsgSeqNum(_) |", 
                "                Field::SendingTime(_) | Field::CheckSum(_) => {}",
                "                _ => return Err(ParseError::UnexpectedFieldInMessage),",
                "            }",
                "        }",
                "",
                f"        Ok({msg_name} {{"
            ])
            
            # Generate struct construction
            for field in msg['fields']:
                field_name = field['name']
                snake_name = self.to_snake_case(field_name)
                
                if field.get('is_group'):
                    stripped_name = self.strip_no_prefix(field_name)
                    snake_name = self.to_snake_case(stripped_name)
                    lines.append(f"            {snake_name},")
                elif field['required']:
                    lines.append(f"            {snake_name}: {snake_name}")
                    lines.append(f'                .ok_or(ParseError::MissingRequired("{field_name}"))?,')
                else:
                    lines.append(f"            {snake_name},")
            
            lines.extend([
                "        })",
                "    }",
                "}",
                ""
            ])
        
        return '\n'.join(lines)
    
    def generate_parser(self) -> str:
        """Generate parser.rs file."""
        return """// Generated from FIX XML specification
use crate::errors::ParseError;
use crate::fields::Field;

pub struct Parser<'a> {
    pub remaining: &'a str,
}

impl<'a> Parser<'a> {
    pub fn new(data: &'a str) -> Self {
        Self { remaining: data }
    }
    
    fn next_raw_field(&mut self) -> Option<(&'a str, &'a str)> {
        if self.remaining.is_empty() {
            return None;
        }
        
        let eq_pos = self.remaining.find('=')?;
        let tag_str = &self.remaining[..eq_pos];
        
        let soh_pos = self.remaining[eq_pos+1..].find('\\x01')?;
        let value_str = &self.remaining[eq_pos+1..eq_pos+1+soh_pos];
        
        self.remaining = &self.remaining[eq_pos+1+soh_pos+1..];
        
        Some((tag_str, value_str))
    }
    
    pub fn next_field(&mut self) -> Option<Result<Field, ParseError>> {
        self.next_raw_field()
            .map(|raw| Field::try_from(raw))
    }
    
    pub fn peek_field(&mut self) -> Option<Result<Field, ParseError>> {
        let saved = self.remaining;
        let result = self.next_field();
        self.remaining = saved;
        result
    }
}

impl<'a> Iterator for Parser<'a> {
    type Item = Result<Field, ParseError>;
    
    fn next(&mut self) -> Option<Self::Item> {
        self.next_field()
    }
}
"""
    
    def generate_errors(self) -> str:
        """Generate errors.rs file."""
        lines = [
            "// Generated from FIX XML specification",
            "use thiserror::Error;",
            "",
            "#[derive(Error, Debug)]",
            "pub enum ParseError {",
            "    #[error(\"Unknown tag: {0}\")]",
            "    UnknownTag(u32),",
            "    ",
            "    #[error(\"Invalid tag format\")]",
            "    InvalidTagFormat,",
            "    ",
            "    #[error(\"Invalid field value for {0}\")]",
            "    InvalidFieldValue(&'static str),",
            "    ",
            "    #[error(\"Missing required field: {0}\")]",
            "    MissingRequired(&'static str),",
            "    ",
            "    #[error(\"Unexpected end of message\")]",
            "    UnexpectedEnd,",
            "    ",
            "    #[error(\"Unexpected field in group\")]",
            "    UnexpectedFieldInGroup,",
            "",
            "    #[error(\"Unexpected field in message\")]",
            "    UnexpectedFieldInMessage,",
            ""
        ]
        
        # Add error variants for each enum
        for field_name, field_data in self.spec.fields.items():
            if field_data['values']:
                lines.extend([
                    f"    #[error(\"Invalid {field_name}: {{0}}\")]",
                    f"    Invalid{field_name}(String),",
                    ""
                ])
        
        lines.append("}")
        lines.append("")
        
        return '\n'.join(lines)
    
    def generate_utils(self) -> str:
        """Generate utils.rs file."""
        return """// Generated from FIX XML specification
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
"""
    
    def generate_lib(self) -> str:
        """Generate lib.rs file."""
        return """// Generated from FIX XML specification
pub mod errors;
pub mod tags;
pub mod enums;
pub mod fields;
pub mod parser;
pub mod groups;
pub mod messages;
pub mod utils;

#[cfg(test)]
mod tests;

pub use errors::*;
pub use tags::*;
pub use enums::*;
pub use fields::*;
pub use parser::*;
pub use groups::*;
pub use messages::*;
"""
    
    def generate_all(self, output_dir: Path):
        """Generate all Rust files."""
        src_dir = output_dir / "src"
        src_dir.mkdir(exist_ok=True)
        
        # Generate each module
        (src_dir / "tags.rs").write_text(self.generate_tags())
        (src_dir / "enums.rs").write_text(self.generate_enums())
        (src_dir / "fields.rs").write_text(self.generate_fields())
        (src_dir / "parser.rs").write_text(self.generate_parser())
        (src_dir / "groups.rs").write_text(self.generate_groups())
        (src_dir / "messages.rs").write_text(self.generate_messages())
        (src_dir / "errors.rs").write_text(self.generate_errors())
        (src_dir / "utils.rs").write_text(self.generate_utils())
        (src_dir / "lib.rs").write_text(self.generate_lib())


def main():
    xml_file = Path("spot-fix-md.xml")
    
    if not xml_file.exists():
        print(f"Error: {xml_file} not found in current directory")
        return 1
    
    print(f"Parsing {xml_file}...")
    spec = FixSpec()
    spec.parse(str(xml_file))
    
    print(f"Found {len(spec.messages)} messages and {len(spec.fields)} fields")
    
    print("Generating Rust code...")
    generator = RustGenerator(spec)
    generator.generate_all(Path("rust"))
    
    print("Generated Rust FIX client in rust/src/")
    return 0


if __name__ == "__main__":
    exit(main())