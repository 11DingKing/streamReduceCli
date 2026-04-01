use regex::Regex;
use std::error::Error;
use std::fmt;

#[derive(Debug, PartialEq, Eq)]
pub enum ParseError {
    InvalidPattern(String),
    MissingCaptureGroup,
    ValueCaptureMissing,
    ValueParseFailed(String),
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::InvalidPattern(msg) => write!(f, "Invalid regex pattern: {}", msg),
            ParseError::MissingCaptureGroup => {
                write!(f, "Pattern must contain named capture group (?P<val>...)")
            }
            ParseError::ValueCaptureMissing => {
                write!(f, "Regex matched line but 'val' capture is missing")
            }
            ParseError::ValueParseFailed(value) => {
                write!(f, "Failed to parse captured value '{}' as u64", value)
            }
        }
    }
}

impl Error for ParseError {}

#[derive(Debug)]
pub struct ValueParser {
    regex: Regex,
}

impl ValueParser {
    pub fn new(pattern: &str) -> Result<Self, ParseError> {
        let regex = Regex::new(pattern).map_err(|e| ParseError::InvalidPattern(e.to_string()))?;

        let has_val_group = regex.capture_names().any(|name| name == Some("val"));

        if !has_val_group {
            return Err(ParseError::MissingCaptureGroup);
        }

        Ok(Self { regex })
    }

    pub fn parse_line(&self, line: &str) -> Result<Option<u64>, ParseError> {
        let Some(caps) = self.regex.captures(line) else {
            return Ok(None);
        };

        let val_str = caps
            .name("val")
            .ok_or(ParseError::ValueCaptureMissing)?
            .as_str();

        let value = val_str
            .parse::<u64>()
            .map_err(|_| ParseError::ValueParseFailed(val_str.to_string()))?;

        Ok(Some(value))
    }

    #[allow(dead_code)]
    pub fn pattern(&self) -> &str {
        self.regex.as_str()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple_pattern() {
        let parser = ValueParser::new(r"time=(?P<val>\d+)").unwrap();
        assert_eq!(parser.parse_line("time=123"), Ok(Some(123)));
        assert_eq!(parser.parse_line("time=0"), Ok(Some(0)));
    }

    #[test]
    fn test_parse_with_context() {
        let parser = ValueParser::new(r"latency=(?P<val>\d+)ms").unwrap();
        assert_eq!(
            parser.parse_line("[INFO] request completed latency=42ms status=200"),
            Ok(Some(42))
        );
    }

    #[test]
    fn test_no_match() {
        let parser = ValueParser::new(r"time=(?P<val>\d+)").unwrap();
        assert_eq!(parser.parse_line("no match here"), Ok(None));
        assert_eq!(parser.parse_line("time=abc"), Ok(None));
    }

    #[test]
    fn test_parse_failure_returns_error() {
        let parser = ValueParser::new(r"time=(?P<val>\S+)").unwrap();
        let result = parser.parse_line("time=abc");

        assert!(matches!(
            result,
            Err(ParseError::ValueParseFailed(ref val)) if val == "abc"
        ));
    }

    #[test]
    fn test_capture_missing_after_match_returns_error() {
        let parser = ValueParser::new(r"(?:time=(?P<val>\d+)|skip=\d+)").unwrap();
        let result = parser.parse_line("skip=99");

        assert!(matches!(result, Err(ParseError::ValueCaptureMissing)));
    }

    #[test]
    fn test_invalid_pattern() {
        let result = ValueParser::new(r"[invalid(regex");
        assert!(result.is_err());
    }

    #[test]
    fn test_missing_capture_group() {
        let result = ValueParser::new(r"time=\d+");
        assert!(matches!(result.unwrap_err(), ParseError::MissingCaptureGroup));
    }

    #[test]
    fn test_wrong_capture_group_name() {
        let result = ValueParser::new(r"time=(?P<value>\d+)");
        assert!(matches!(result.unwrap_err(), ParseError::MissingCaptureGroup));
    }

    #[test]
    fn test_large_number() {
        let parser = ValueParser::new(r"num=(?P<val>\d+)").unwrap();
        assert_eq!(
            parser.parse_line("num=18446744073709551615"),
            Ok(Some(u64::MAX))
        );
    }

    #[test]
    fn test_overflow_returns_error() {
        let parser = ValueParser::new(r"num=(?P<val>\d+)").unwrap();
        let result = parser.parse_line("num=99999999999999999999999");

        assert!(matches!(
            result,
            Err(ParseError::ValueParseFailed(ref val)) if val == "99999999999999999999999"
        ));
    }

    #[test]
    fn test_multiple_matches_takes_first() {
        let parser = ValueParser::new(r"v=(?P<val>\d+)").unwrap();
        assert_eq!(parser.parse_line("v=100 v=200 v=300"), Ok(Some(100)));
    }
}
