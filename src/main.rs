use std::{
    io::{BufRead, BufReader, BufWriter, Write},
    net::{Shutdown, TcpListener, TcpStream},
    str::FromStr,
};

enum Command {
    Set(String, String),
    Get(String),
    Delete(String),
}

#[derive(Debug, PartialEq, Eq)]
struct ParseCommandError {
    message: String,
}

#[derive(Debug, PartialEq, Eq)]
struct ProcessCommandError {
    message: String,
}

impl FromStr for Command {
    type Err = ParseCommandError;

    fn from_str(string: &str) -> Result<Self, Self::Err> {
        let string_parts: Vec<String> = string
            .to_owned()
            .trim()
            .split_whitespace()
            .map(|str| str.to_owned())
            .collect();

        let command_name = string_parts.get(0);
        match command_name {
            Some(command_name) => match command_name.to_lowercase().as_str() {
                "get" => {
                    if string_parts.len() != 2 {
                        return Err(ParseCommandError {
                            message: String::from("Insufficient arguments length"),
                        });
                    }

                    return Ok(Command::Get(string_parts.get(1).unwrap().to_owned()));
                }
                "set" => {
                    if string_parts.len() != 3 {
                        return Err(ParseCommandError {
                            message: String::from("Insufficient arguments length"),
                        });
                    }

                    return Ok(Command::Set(
                        string_parts.get(1).unwrap().to_owned(),
                        string_parts.get(2).unwrap().to_owned(),
                    ));
                }
                "del" => {
                    if string_parts.len() != 1 {
                        return Err(ParseCommandError {
                            message: String::from("Insufficient arguments length"),
                        });
                    }

                    return Ok(Command::Delete(string_parts.get(1).unwrap().to_owned()));
                }
                _ => {
                    return Err(ParseCommandError {
                        message: format!("Unknown command: {}", command_name),
                    });
                }
            },
            None => {
                return Err(ParseCommandError {
                    message: String::from("No command found"),
                });
            }
        }
    }
}

fn main() {
    let listener_res = TcpListener::bind("127.0.0.1:8080");

    match listener_res {
        Ok(listener) => {
            println!("Server is listening on: 127.0.0.1:8080");

            for stream_res in listener.incoming() {
                match stream_res {
                    Ok(stream) => {
                        handle_tcp_stream(stream);
                    }
                    Err(err) => {
                        eprintln!("Listener incoming connection error: {}", err);
                        continue;
                    }
                }
            }
        }
        Err(err) => {
            eprintln!("TCP listener error: {}", err);
            std::process::exit(1);
        }
    }
}

fn handle_tcp_stream(stream: TcpStream) {
    let mut reader = BufReader::new(&stream);
    let mut writer = BufWriter::new(&stream);

    let mut request_line: String = String::new();
    while let Ok(bytes_read) = reader.read_line(&mut request_line)
        && bytes_read != 0
    {
        println!("Request: {}", request_line);

        let parsed_command = Command::from_str(request_line.as_str());

        match parsed_command {
            Ok(command) => {}
            Err(parse_err) => {
                let write_res = writer.write_all(build_error(&parse_err.message).as_bytes());

                if let Err(write_err) = write_res {
                    eprintln!("Write message error: {}", write_err);
                }

                let _ = stream.shutdown(Shutdown::Both);
            }
        }

        request_line.clear();
    }
}

fn build_error(error_message: &str) -> String {
    return format!("-{}\r\n", error_message);
}

fn build_response(response: Option<&str>) -> String {
    match response {
        Some(response_str) => {
            return format!("${}\r\n{}\r\n", response_str.as_bytes().len(), response_str);
        }
        None => return "+OK\r\n".to_string(),
    }
}

fn process_command(command: Command) -> Result<String, ProcessCommandError> {
    match command {
        Command::Get(key) => {}
    }
}
