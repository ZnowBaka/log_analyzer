use dialoguer::Select;

mod analyze_log;
mod generate_log;
use analyze_log::analyze_file;
use generate_log::generate_file;
fn main() {
    let menu_selections = vec!["Generate log file", "Select log file", "Quit"];
    let selection = Select::new()
        .with_prompt("Choose an option")
        .items(&menu_selections)
        .interact();

    match selection {
        Ok(0) => {
            generate_file();
        }
        Ok(1) => {
            analyze_file();
        }
        Ok(_) => {
            println!("Invalid selection");
        }
        Err(e) => {
            println!("Error: {}", e);
        }
    }
}
