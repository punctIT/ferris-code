use std::borrow::Cow;

use crate::web::reading::html::characters::from_old;

const LONGEST: usize = 10;
const FROM_160: [&str; 96] = [
    "nbsp", "iexcl", "cent", "pound", "curren", "yen", "brvbar", "sect", "uml", "copy", "ordf",
    "laquo", "not", "shy", "reg", "macr", "deg", "plusmn", "sup2", "sup3", "acute", "micro",
    "para", "middot", "cedil", "sup1", "ordm", "raquo", "frac14", "frac12", "frac34", "iquest",
    "Agrave", "Aacute", "Acirc", "Atilde", "Auml", "Aring", "AElig", "Ccedil", "Egrave", "Eacute",
    "Ecirc", "Euml", "Igrave", "Iacute", "Icirc", "Iuml", "ETH", "Ntilde", "Ograve", "Oacute",
    "Ocirc", "Otilde", "Ouml", "times", "Oslash", "Ugrave", "Uacute", "Ucirc", "Uuml", "Yacute",
    "THORN", "szlig", "agrave", "aacute", "acirc", "atilde", "auml", "aring", "aelig", "ccedil",
    "egrave", "eacute", "ecirc", "euml", "igrave", "iacute", "icirc", "iuml", "eth", "ntilde",
    "ograve", "oacute", "ocirc", "otilde", "ouml", "divide", "oslash", "ugrave", "uacute", "ucirc",
    "uuml", "yacute", "thorn", "yuml",
];
const OTHERS: [(&str, char); 56] = [
    ("amp", '&'),
    ("lt", '<'),
    ("gt", '>'),
    ("quot", '"'),
    ("apos", '\''),
    ("ndash", '–'),
    ("mdash", '—'),
    ("lsquo", '‘'),
    ("rsquo", '’'),
    ("sbquo", '‚'),
    ("ldquo", '“'),
    ("rdquo", '”'),
    ("bdquo", '„'),
    ("hellip", '…'),
    ("bull", '•'),
    ("trade", '™'),
    ("euro", '€'),
    ("dagger", '†'),
    ("permil", '‰'),
    ("prime", '′'),
    ("larr", '←'),
    ("uarr", '↑'),
    ("rarr", '→'),
    ("darr", '↓'),
    ("harr", '↔'),
    ("rArr", '⇒'),
    ("minus", '−'),
    ("ne", '≠'),
    ("le", '≤'),
    ("ge", '≥'),
    ("asymp", '≈'),
    ("infin", '∞'),
    ("radic", '√'),
    ("sum", '∑'),
    ("check", '✓'),
    ("ensp", ' '),
    ("emsp", ' '),
    ("thinsp", ' '),
    ("NewLine", '\n'),
    ("Tab", '\t'),
    ("num", '#'),
    ("lpar", '('),
    ("rpar", ')'),
    ("lbrack", '['),
    ("rbrack", ']'),
    ("lbrace", '{'),
    ("rbrace", '}'),
    ("colon", ':'),
    ("equals", '='),
    ("grave", '`'),
    ("vert", '|'),
    ("lowbar", '_'),
    ("Abreve", 'Ă'),
    ("abreve", 'ă'),
    ("scedil", 'ş'),
    ("tcedil", 'ţ'),
];

pub(super) fn decoded(text: &str) -> Cow<'_, str> {
    if !text.contains('&') {
        return Cow::Borrowed(text);
    }
    let mut decoded = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find('&') {
        decoded += &rest[..start];
        rest = &rest[start + 1..];
        match letter(rest) {
            Some((letter, len)) => {
                decoded.push(letter);
                rest = &rest[len..];
            }
            None => decoded.push('&'),
        }
    }
    decoded += rest;
    Cow::Owned(decoded)
}

fn letter(text: &str) -> Option<(char, usize)> {
    let (is_number, name) = match text.strip_prefix('#') {
        Some(number) => (true, number),
        None => (false, text),
    };
    let end = name
        .bytes()
        .take(LONGEST + 1)
        .take_while(u8::is_ascii_alphanumeric);
    let end = end.count();
    let after = name.as_bytes().get(end);
    let len = usize::from(is_number) + end + usize::from(after == Some(&b';'));
    let name = &name[..end];
    let letter = if is_number {
        numbered(name)?
    } else if after == Some(&b'=') {
        return None;
    } else {
        named(name)?
    };
    Some((letter, len))
}

fn numbered(number: &str) -> Option<char> {
    let number = match number.strip_prefix(['x', 'X']) {
        Some(number) => u32::from_str_radix(number, 16).ok()?,
        None => number.parse().ok()?,
    };
    match number {
        0 => None,
        128..160 => u8::try_from(number).ok().map(from_old),
        _ => char::from_u32(number),
    }
}

fn named(name: &str) -> Option<char> {
    let known = FROM_160.iter().position(|known| *known == name);
    match known.and_then(|place| u8::try_from(place + 160).ok()) {
        Some(byte) => Some(char::from(byte)),
        None => {
            let mut others = OTHERS.iter();
            others.find(|(known, _)| *known == name).map(|(_, c)| *c)
        }
    }
}
