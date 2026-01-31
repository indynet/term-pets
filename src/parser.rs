use std::io::Cursor;

use crossterm::style::{
    ContentStyle,
    StyledContent,
    Stylize,
    Color,
};

struct Tokenizer {
    input: Cursor<Vec<char>>,
}

impl Tokenizer {
    pub fn new(s: impl IntoIterator<Item = char>) -> Self {
        let v = s.into_iter()
            .collect::<Vec<char>>();

        let input = Cursor::new(v);

        Self {
            input,
        }
    }
}

#[derive(
    PartialEq,
    Debug,
    Clone,
)]

enum Token {
    Items(Vec<String>),
    Whitespace,
    Char(char),
    Semicolon,
    Carriage,
    Newline,
    Tab,
}

impl Iterator for Tokenizer {
    type Item = Token;

    fn next(&mut self) -> Option<Self::Item> {
        let pos = self.input.position() as usize;
        let str = &self.input.get_ref()[pos..];

        let mut inc = 1u64;

        let token = match str {
            ['[', xs@..] if xs.contains(&']') => {
                let xs = xs.iter().copied()
                    .take_while(|&x| x != ']')
                    .collect::<Vec<char>>();

                inc += (xs.len() + 1) as u64;

                let str = xs.split(|&x| x == ',')
                    .map(|x| x.iter().collect::<String>())
                    .collect::<Vec<String>>();

                Token::Items(str)
            },
            [';', ';', ..] => Token::Char(';'),
            ['\n', ..] => Token::Newline,
            ['\r', ..] => Token::Carriage,
            ['\t', ..] => Token::Tab,
            [' ', ..] => Token::Whitespace,
            [';', ..] => Token::Semicolon,
            [c, ..] => Token::Char(*c),
            [] => return None,
        };

        self.input.set_position(
            pos as u64 + inc
        );

        Some(token)
    }
}

struct Parser<'a> {
    input: Cursor<&'a [Token]>,
}

impl<'a> Parser<'a> {
    fn new(input: &'a [Token]) -> Self {
        let input = Cursor::new(input);

        Self {
            input,
        }
    }
}

impl Iterator for Parser<'_> {
    type Item = String;

    fn next(&mut self) -> Option<Self::Item> {
        let pos = self.input.position() as usize;
        let str = &self.input.get_ref()[pos..];

        let mut inc = 1u64;

        let c = match str {
            [Token::Whitespace, ..] => ' '.to_string(),
            [Token::Carriage, ..] => '\r'.to_string(),
            [Token::Semicolon, ..] => String::new(),
            [Token::Tab, ..] => '\t'.to_string(),
            chs if let Some(Token::Items(items)) =
                chs.iter()
                .find(|x| {
                    matches!(**x, Token::Items(_))
                }) =>
            {
                let chs = chs.iter()
                    .take_while(|x| {
                        !matches!(**x, Token::Items(_))
                    })
                    .collect::<Vec<&Token>>();

                inc += chs.len() as u64;

                stylize(chs, items)
            },
            [Token::Char(c), ..] => c.to_string(),
            _ => return None,
        };

        self.input.set_position(
            pos as u64 + inc
        );

        Some(c)
    }
}

fn stylize(chs: Vec<&Token>, items: &[String]) -> String {
    chs.iter().scan(0usize, |attr, a| {
        let item = items.get(*attr)
            .map(|x| x.as_str())
            .unwrap_or_default();

        let col = color(item);

        match a {
            Token::Whitespace => Some(' '.stylize()),
            Token::Char(c) => {
                let mut s = ContentStyle::new();

                s.foreground_color = Some(col);

                *attr += 1;

                Some(StyledContent::new(s, *c))
            },
            _ => None,
        }
    })
    .map(|x| x.to_string())
    .collect::<String>()
}

fn color(item: &str) -> Color {
    let mut s = item.split('#');

    match s.nth(1) {
        None => match item {
            "g" => Color::Green,
            "w" => Color::White,
            "b" => Color::Blue,
            "r" => Color::Red,
            // Safe unwrap (crossterm docs)
            x => x.parse()
                .unwrap(),
        } ,
        Some(hx) => {
            let mut sl: [u8; 3] = [
                0,
                0,
                0,
            ];

            match hex::decode_to_slice(
                hx,
                &mut sl
            ) {
                Err(_) => Color::White,
                Ok(_) => Color::Rgb {
                    r: sl[0],
                    g: sl[1],
                    b: sl[2],
                },
            }
        },
    }
}

pub fn parse(input: impl AsRef<str>) -> String {
    let input = input.as_ref().chars();

    Tokenizer::new(input)
        .collect::<Vec<Token>>()
        .split(|x| *x == Token::Newline)
        .filter(|x| !x.is_empty())
        .map(Parser::new)
        .map(|x| x.collect::<String>())
        .intersperse("\n".to_string())
        .collect::<String>()
}
