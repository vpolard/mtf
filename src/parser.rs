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

struct Node {
    slice: (usize, usize),
    type: Type, 
}

impl Node {

    fn new() -> Self {
        Self {
            slice: (0, 0),
            type: Type::None,
        }
    }

}

enum Type {
    None,
    Section,
    SignedInteger,
    UnsignedInteger,
    FloatingPoint,
    String,
    Boolean,
}

pub struct Parser {
    bytes: Vec<u8>,
    byte_count: usize,
    pos: usize,
    state: State,
    node: Node,
    arena: Vec<Node>,
    track: (usize, usize),
}


impl Parser {

    pub fn new(_bytes: Vec<u8>) -> Self {
        Self {
            bytes,
            byte_count,
            pos: usize,
            state: State::Neutral,
            node: Node::new(),
            arena: Vec::new(),
            track: (1, 1),
        }
    } 

    pub fn parse(&mut self) -> Result<(), Error> {
        let byte_count = self.bytes.len();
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
        }
    }

    // ----------------------------------------------------------

    fn handle_open_square_bracket(&mut self) -> Result<(), Error> {
        match self.state {
            State::Neutral => {
                self.state = State::Section;
                self.node.type = Type::Section;
            }
            State::Section => self.syntax_error(),
            State::Key => self.syntax_error(),
            State::PostKey => self.syntax_error(), 
            State::PreValue => self.syntax_error(),
            State::Value => self.syntax_error(),
            State::String => (),
            State::PostValue => self.syntax_error(),
            State::Comment => (),
        }
        Ok(())
    }

    fn handle_close_square_bracket(&mut self) -> Result<(), Error> {
        match self.state {
            State::Neutral => self.syntax_error(),
            State::Section => {
                self.state = State::Neutral;
            }
            State::Key => self.syntax_error(),
            State::PostKey => self.syntax_error(),
            State::PreValue => self.syntax_error(),
            State::Value => self.syntax_error(),
            State::String => (),
            State::PostValue => self.syntax_error(),
            State::Comment => (),
        }
    }

    fn handle_whitespace(&mut self) -> Result<(), Error> {
        match self.state {
            State::Neutral => (),
            State::Section => self.syntax_error(),
            State::Key => {
            }
            State::PostKey => (),
            State::PreValue => (),
            State::Value => {
                self.build_node()?;
                self.state = State::PostValue;
            }
            State::String => (),
            State::PostValue => (),
            State::Comment => (),
        }
    }

    fn handle_hashtag(&mut self) -> Result<(), Error> {
        match self.state {
            State::Neutral => self.state = State::Comment,
            State::Section => self.syntax_error(),
            State::Key => self.syntax_error(),
            State::PostKey => self.syntax_error(),
            State::PreValue => self.syntax_error(),
            State::Value => self.syntax_error(),
            State::String => (),
            State::PostValue => self.state = State::Comment,
            State::Comment => (),
        }
    }

    fn handle_equal(&mut self) -> Result<(), Error> {
        match self.state {
            State::Neutral => self.syntax_error(),
            State::Section => self.syntax_error(),
            State::Key => self.state = State::PreValue,
            State::PostKey => self.state = State::PreValue,
            State::PreValue => self.syntax_error(),
            State::Value => self.syntax_error(),
            State::String => (),
            State::PostValue => self.syntax_error(),
            State::Comment => (),
        }
    }


    fn handle_dot(&mut self) -> Result<(), Error> {
        match self.state {
            State::Neutral => self.syntax_error(),
            State::Section => (),
            State::Key => self.syntax_error(),
            State::PostKey => self.syntax_error(),
            State::PreValue => self.syntax_error(),
            State::Value => self.update_type()?,
            State::String => (),
            State::PostValue => self.syntax_error()?,
            State::Comment => (),
        }
    }


    fn handle_newline(&mut self) -> Result<(), Error> {
        match self.state {
            State::Neutral => (),
            State::Section => self.syntax_error(),
            State::Key => self.syntax_error(),
            State::PostKey => self.syntax_error(),
            State::PreValue => self.syntax_error(),
            State::Value  {
                self.build_node()?;
                self.end_line();
            } 
            State::String => self.syntax_error(),
            State::PostValue => self.end_line(),
            State::Comment => self.end_line(),
        }
    }

    fn handle_default(&mut self) -> Result<(), Error> {
        match self.state {
            State::Neutral => {
                self.check_key_charset()?;
                self.node.slice.0 = self.pos;
                self.state = State::Key;
            }
            State::Section => self.check_section_charset()?,
            State::Key => self.check_key_charset()?,
            State::PostKey => self.syntax_error()?,
            State::PreValue => {
                self.node.slice.0 = self.pos;
                self.update_type()?;
                self.state = State::Value;
            }
            State::Value => self.update_type()?,
            State::String => (),
            State::Comment => (),
        }
        Ok(())
    }

    // ----------------------------------------------------------
    // Details of the current challenge
    // Look for a way of placing nodes inside arena wisely

    fn syntax_error(&self) -> Result<(), Error> {
        Err(Error::InvalidSyntax(self.track.0, self.track.1))
    }

    fn build_node(&mut self) -> Result<(), Error> {
        self.node.slice.1 = self.pos;
        self.node = Node::new();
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
    
    fn update_type(&self) -> Result<(), Error> {
        match self.node.type {
            Type::None => {
                match self.bytes[self.pos] {
                    b'[' => self.node.type = Type::Section,
                    b'"' => self.node.type = Type::String,
                    b'-' => self.node.type = Type::SignedInteger,
                    b'0'..(b'9' + 1) => self.node.type = Type::UnsignedInteger,
                    b't' | b'f' => self.node.type = Type::Boolean,
                    _ => self.syntax_error(),
                }
            }
            Type::Section => (),
            Type::SignedInteger => {
                match self.bytes[self.pos] {
                    b'0'..(b'9' + 1) => (),
                    b'.' | b'e' | b'E' => self.node.type = Type::FloatingPoint,
                    _ => self.syntax_error(),
                }
            }
            Type::UnsignedInteger => {
                match self.bytes[self.pos] {
                    b'0'..(b'9' + 1) => (),
                    b'.' | b'e' | b'E' => self.node.type = Type::FloatingPoint,
                    _ => self.syntax_error(),
                }
            }
            Type::FloatingPoint => {
                match self.bytes[self.pos] {
                    b'0'..(b'9' + 1) => (),
                    _ => self.syntax_error(),
                }
            }
            Type::String => (),
        }
    }
}
