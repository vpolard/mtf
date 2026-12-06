use crate::{ Error };

enum State {
    Neutral,
    Section,
    Key,
    PostKey,
    PreValue,
    Value,
    String,
    PostValue,
    Comment,
}

struct Token {
    label: Label, 
    slice: (usize, usize),
}

impl Token {
    fn new() -> Self {
        Self {
            label: Label::None,
            slice: (0, 0),
        }
    }
    fn section(self) -> Section {
        Section { 
            slice: self.slice,
            values: Vec::new(),
        }
    }
    fn value(self) -> Value {
        Value {
            label: self.label,
            slice: self.slice,
        }
    }
}

enum Label {
    None,
    Section,
    SignedInteger,
    UnsignedInteger,
    FloatingPoint,
    String,
    Boolean,
}

struct Section {
    slice: (usize, usize),
    values: Vec<usize>,
}

struct Value {
    label: Label,
    slice: (usize, usize),
}

pub struct Parser {
    bytes: Vec<u8>,
    pos: usize,
    state: State,
    token: Token,
    sections: Vec<Section>,
    values: Vec<Value>,
    track: (usize, usize),
}


impl Parser {

    pub fn new(_bytes: Vec<u8>) -> Self {
        Self {
            bytes,
            pos: usize,
            state: State::Neutral,
            token: Token::new(),
            arena: Vec::new(),
            sections: Vec::new(),
            track: (1, 1),
        }
    } 

    pub fn parse(&mut self) -> Result<(), Error> {
        for byte in &self.bytes {
            match byte {
                b'[' => self.handle_open_square_bracket()?,
                b']' => self.handle_close_square_bracket()?,
                b'\n' => self.handle_newline()?,
                b'\t' | b' ' => self.handle_whitespace()?,
                b'=' => handle_equal()?,
                b'#' => self.handle_hashtag()?,
                b'.' => self.handle_dot()?,
                _ => handle_default()?,
            }
            self.pos += 1;
        }
    }

    // ----------------------------------------------------------

    fn handle_open_square_bracket(&mut self) -> Result<(), Error> {
        match self.state {
            State::Neutral => {
                self.state = State::Section;
                self.token.label = Label::Section;
            }
            State::String | State::Comment => (),
            _ => self.syntax_error(),
        }
        Ok(())
    }

    fn handle_close_square_bracket(&mut self) -> Result<(), Error> {
        match self.state {
            State::Section => {
                self.state = State::Neutral;
                // TODO UNFINISHED
            }
            State::String | State::Comment => (),
            _ => self.syntax_error(),
        }
        Ok(())
    }

    fn handle_whitespace(&mut self) -> Result<(), Error> {
        match self.state {
            State::Section => self.syntax_error(),
            State::Key => self.state = State::PostKey,
            State::Value => {
                self.build_token()?;
                self.state = State::PostValue;
            }
            _ => (),
        }
        Ok(())
    }

    fn handle_hashtag(&mut self) -> Result<(), Error> {
        match self.state {
            State::Neutral => self.state = State::Comment,
            State::String || State::Comment => (),
            State::PostValue => self.state = State::Comment,
            _ => self.syntax_error(),
        }
        Ok(())
    }

    fn handle_equal(&mut self) -> Result<(), Error> {
        match self.state {
            State::Key | State::PostKey => self.state = State::PreValue,
            State::String | State::Comment => (),
            _ => self.syntax_error(),
        }
        Ok(())
    }


    fn handle_dot(&mut self) -> Result<(), Error> {
        match self.state {
            State::Value => self.update_label()?,
            State::Section | State::String | State::Comment => (),
            State::PostValue => self.syntax_error()?,
            _ => self.syntax_error(),
        }
        Ok(())
    }


    fn handle_newline(&mut self) -> Result<(), Error> {
        match self.state {
            State::Neutral => (),
            State::Value  {
                self.build_token()?;
                self.end_line();
            } 
            State::PostValue | State::Comment => self.end_line(),
            _ => self.syntax_error(),
        }
        Ok(())
    }

    fn handle_default(&mut self) -> Result<(), Error> {
        match self.state {
            State::Neutral => {
                self.check_key_charset()?;
                self.token.slice.0 = self.pos;
                self.state = State::Key;
            }
            State::Section => self.check_section_charset()?,
            State::Key => self.check_key_charset()?,
            State::PostKey => self.syntax_error()?,
            State::PreValue => {
                self.token.slice.0 = self.pos;
                self.update_label()?;
                self.state = State::Value;
            }
            State::Value => self.update_label()?,
            State::String | State::Comment => (),
        }
        Ok(())
    }

    // ----------------------------------------------------------

    fn syntax_error(&self) -> Result<(), Error> {
        Err(Error::InvalidSyntax(self.track.0, self.track.1))
    }

    fn build_token(&mut self) -> Result<(), Error> {
        self.token.slice.1 = self.pos;
        if self.token.label == Label::Section {
            self.
            self.sections.push(self.arena.len() - 1);
        } 
        self.token = Token::new();
    }

    fn end_line(&mut self) {
        self.track.0 += 1;
        self.track.1 = 1;
        self.state = State::Neutral;
    }

    fn check_section_charset(&self) -> Result<(), Error> {
        if (self.bytes[self.pos] > b'0' && self.bytes[self.pos] < b'9') ||
            (self.bytes[self.pos] > b'a' && self.bytes[self.pos] < b'z') ||
            (self.bytes[self.pos] > b'A' && self.bytes[self.pos] < b'Z') ||
            (self.bytes[self.pos] == b'.' || self.bytes[self.pos] == b'-' self.bytes[self.pos] == b'_') {
            Ok(())
        }
        Err(Error::InvalidSyntax(self.track.0, self.track.1))
    }
    
    fn check_key_charset(&self) -> Result<(), Error> {
        if (self.bytes[self.pos] > b'0' && self.bytes[self.pos] < b'9') ||
            (self.bytes[self.pos] > b'a' && self.bytes[self.pos] < b'z') ||
            (self.bytes[self.pos] > b'A' && self.bytes[self.pos] < b'Z') ||
            (self.bytes[self.pos] == b'-' || self.bytes[self.pos] == b'_') {
            Ok(()) 
        }
        Err(Error::InvalidSyntax(self.track.0, self.track.1))
    }
    
    fn update_label(&self) -> Result<(), Error> {
        match self.token.label {
            Label::None => {
                match self.bytes[self.pos] {
                    b'[' => self.token.label = Label::Section,
                    b'"' => self.token.label = Label::String,
                    b'-' => self.token.label = Label::SignedInteger,
                    b'0'..(b'9' + 1) => self.token.label = Label::UnsignedInteger,
                    b't' | b'f' => self.token.label = Label::Boolean,
                    _ => self.syntax_error(),
                }
            }
            Label::Section => (),
            Label::SignedInteger => {
                match self.bytes[self.pos] {
                    b'0'..(b'9' + 1) => (),
                    b'.' | b'e' | b'E' => self.token.label = Label::FloatingPoint,
                    _ => self.syntax_error(),
                }
            }
            Label::UnsignedInteger => {
                match self.bytes[self.pos] {
                    b'0'..(b'9' + 1) => (),
                    b'.' | b'e' | b'E' => self.token.label = Label::FloatingPoint,
                    _ => self.syntax_error(),
                }
            }
            Label::FloatingPoint => {
                match self.bytes[self.pos] {
                    b'0'..(b'9' + 1) => (),
                    _ => self.syntax_error(),
                }
            }
            Label::String => (),
        }
    }
}
