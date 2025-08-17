// Generated from FIX XML specification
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
        
        let soh_pos = self.remaining[eq_pos+1..].find('\x01')?;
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
