use std::error::Error;
use regex::Regex;

// Parse the string value from the input.
// On success, return the parsed string, and the amount we need to move
// the index forward.
fn parse_string(input: &str) -> Result<(String, usize), Box<dyn Error>> {
    let count_re = Regex::new(r"^\$(\d+)").unwrap();
    let Some(caps) = count_re.captures(input) else {
        return Err(format!("Malformed string size: {}", input).into());
    };

    let str_count = caps.get(1).unwrap().as_str().parse::<i32>()?;
    println!("String count: {}", str_count);
    if str_count == 0 {
        return Ok((String::new(), 6));
    }

    // Add two for the line delimiters.
    let start_index = caps.get(1).unwrap().end() + 2;
    let end_index = start_index + str_count as usize;
    let str_bytes = &input.as_bytes()[start_index..end_index];
    let str_val = String::from_utf8(str_bytes.to_vec())?;
    // Add two for the line delimiters.
    return Ok((str_val, end_index + 2));
}

fn parse_array(input: &str) -> Result<Vec<String>, Box<dyn Error>> {
    let count_re = Regex::new(r"^\*(\d+)").unwrap();
    let Some(caps) = count_re.captures(input) else {
        return Err(format!("Malformed array size: {}", input).into());
    };

    let count = caps.get(1).unwrap().as_str().parse()?;
    println!("Count: {}", count);

    let mut index = caps.get(1).unwrap().end();
    // Add 4 characters for the CRLF terminator.
    index += 4;
    println!("Next index: {}", index);  

    let mut result_vec = Vec::new();
    for _ in 0..count {
        let cur_input = &input[index..];
        match cur_input.as_bytes()[0] {
            b'$' => {
                let (val, ind_increment) = parse_string(cur_input)?;
                result_vec.push(val);
                index += ind_increment;
            },
            byte => return Err(format!("Unsupported type: {}", byte).into()),
        }
    }

    Ok(result_vec)
}

pub fn parse(input: &str) -> Result<Vec<String>, Box<dyn Error>> {
    let ret = match  input.as_bytes()[0] {
        b'*' => parse_array(input),
        _ => Err(format!("Unsupported input: {}", input).into()),
    };

    ret
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_array() {
        let ret = parse("*2\r\n$4\r\nECHO\r\n$3\r\nhey\r\n");
        assert!(ret.is_ok());
    }

    #[test]
    fn test_parse_string() {
        let mut ret = parse_string("$5\r\nhello\r\n");
        assert!(ret.is_ok());
        assert_eq!(ret.unwrap(), ("hello".to_string(), 11 as usize));

        ret = parse_string("$0\r\n\r\n ");
        assert!(ret.is_ok());
        assert_eq!(ret.unwrap(), ("".to_string(), 6 as usize));
    }
}