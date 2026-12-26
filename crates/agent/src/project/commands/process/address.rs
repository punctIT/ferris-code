const HERE: [&str; 5] = ["localhost:", "127.0.0.1:", "0.0.0.0:", "[::1]:", "[::]:"];

pub fn is_named_in(line: &str) -> bool {
    HERE.iter().any(|here| {
        let mut after = line.split(here).skip(1);
        after.any(|port| port.starts_with(|c: char| c.is_ascii_digit()))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_server_that_is_ready_names_its_address() {
        for line in [
            "  Local:   http://localhost:5173/",
            "Uvicorn running on http://127.0.0.1:8000 (Press CTRL+C to quit)",
            "Serving HTTP on 0.0.0.0:8080",
            "listening on localhost: and on localhost:3000",
        ] {
            assert!(is_named_in(line), "{line}");
        }
        for line in ["", "Starting the development server...", "localhost: none"] {
            assert!(!is_named_in(line), "{line}");
        }
    }
}
