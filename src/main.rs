use rust_file_search::search_files; // Import the search_files function from your library
use std::env; // Import environment module for command-line arguments

fn main() {
    // Get the command-line arguments as a vector of strings
    let args: Vec<String> = env::args().collect();
    // Check if the user provided exactly two arguments (besides the program name)
    if args.len() != 3 {
        // Print usage message and exit with error code if arguments are missing
        eprintln!("Usage: {} <directory> <query>", args[0]);
        std::process::exit(1);
    }
    // Assign the first argument as the directory to search
    let dir = &args[1];
    // Assign the second argument as the search query
    let query = &args[2];
    // Call your search function with the directory and query
    let results = search_files(dir, query);
    // Loop through each result and print the file path to the terminal
    for file in results {
        println!("{}", file);
    }
}
