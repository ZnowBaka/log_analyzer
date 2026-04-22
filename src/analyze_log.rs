use dialoguer::Input;
use std::fs;

struct LogMetrics {
    log_lines: usize,
    log_info: usize,
    log_warnings: usize,
    log_errors: usize,
    log_unvalid: usize,
}

pub fn analyze_file() {
    println!("please enter file path");

    let file_path: String = Input::new().interact_text().unwrap();

    match fs::read_to_string(&file_path) {
        Ok(content) => {
            let metrics = analyze_metrics(&content);
            println!("lines: {}", &metrics.log_lines);
            println!("info: {}", &metrics.log_info);
            println!("warnings: {}", &metrics.log_warnings);
            println!("errors: {}", &metrics.log_errors);
        }
        Err(error) => {
            println!("could not read file {}", error);
        }
    }
}

fn analyze_metrics(content: &str) -> LogMetrics {
    let mut metrics = LogMetrics {
        log_lines: 0,
        log_info: 0,
        log_warnings: 0,
        log_errors: 0,
        log_unvalid: 0,
    };

    for line in content.lines() {
        metrics.log_lines += 1;

        if line.contains(" INFO ") {
            metrics.log_info += 1;
        } else if line.contains(" WARNING ") {
            metrics.log_warnings += 1;
        } else if line.contains(" ERROR ") {
            metrics.log_errors += 1;
        } else {
            metrics.log_unvalid += 1;
        }
    }
    metrics
}
