pub fn encode_string(input_str: &str) -> String {
    let result_str = String::new();

    let len = input_str.len();
    return format!("${}\r\n{}\r\n", len, input_str);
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
}