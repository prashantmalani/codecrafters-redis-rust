pub fn encode_string(input_str: &str) -> String {
    let len = input_str.len();
    return format!("${}\r\n{}\r\n", len, input_str);
}

pub fn encode_integer(input: i64) -> String {
    return format!(":{}\r\n", input.to_string());
}

pub fn encode_array(arr: &Option<Vec<String>>) -> String {

    let Some(list) = arr else {
        return String::from("*0\r\n");
    };

    let mut ret = format!("*{}\r\n", list.len());

    for val in list {
        ret.push_str(&format!("${}\r\n{}\r\n", val.len(), val));
    }
    ret
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encode_string() {
        let mut input_arr = "hey";
        let mut result = encode_string(input_arr);
        assert_eq!(result, String::from("$3\r\nhey\r\n"));

        input_arr = "";
        result = encode_string(input_arr);
        assert_eq!(result, String::from("$0\r\n\r\n"));
    }

    #[test]
    fn test_encode_integer() {
        let mut result = encode_integer(45);
        assert_eq!(result, String::from(":45\r\n"));

        result = encode_integer(-12345);
        assert_eq!(result, String::from(":-12345\r\n"));
    }

    #[test]
    fn test_encode_array() {
        assert_eq!(encode_array(&Some(vec!["foo".to_string(), "bary".to_string()])),
                   String::from("*2\r\n$3\r\nfoo\r\n$4\r\nbary\r\n"))
    }
}